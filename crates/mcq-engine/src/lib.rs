//! ROLE:    runs one student's exam: per-student order, ticking, navigation, time, autosave, submission.
//! OWNER:   the player owns one `Session`; the paper is passed in, never stored, so the session
//!          stays small enough to autosave after every click.
//! INVARIANTS: deterministic: the same paper id and name always give the same order;
//!             a submitted session never changes; time never blocks anything.

mod order;
mod save;
mod time;

pub use save::{decode_session, encode_session};
pub use time::{
    LAST_MINUTE_SECONDS, PACE_ALERT_BUDGETS, PACE_REARM_BUDGETS, PaceGauge, TimeStatus,
    WARNING_SECONDS, format_duration,
};

use mcq_model::{Answer, LogEntry, LogKind, Paper, Submission, TimeExtension};

/// One question as this student sees it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SessionItem {
    pub question_id: String,
    /// Option ids in display order.
    pub option_order: Vec<String>,
    pub selected: Vec<String>,
    /// Marked "to review" by the student.
    pub flagged: bool,
    /// Reported as unclear or flawed, for the teacher; independent of `flagged`.
    pub reported: bool,
    pub seconds_spent: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Session {
    pub paper_id: [u8; 16],
    pub student_name: String,
    pub items: Vec<SessionItem>,
    pub current: usize,
    pub elapsed_seconds: u32,
    pub submitted: bool,
    pub focus_losses: u32,
    pub seconds_away: u32,
    /// Every answer change and focus event, for the teacher's anomaly report.
    pub log: Vec<LogEntry>,
    /// The pace alert fired and has not been re-armed yet.
    pub pace_alerted: bool,
    /// Extra time the student declared before starting.
    pub extension: TimeExtension,
}

impl Session {
    /// A fresh session: questions and options ordered for this student.
    pub fn new(paper: &Paper, paper_id: [u8; 16], student_name: &str) -> Self {
        let student_name = normalize_name(student_name);
        let mut rng = order::Rng::seeded(&paper_id, &student_name);
        let items = order::questions(paper, &mut rng)
            .into_iter()
            .map(|question| {
                let mut option_order: Vec<String> =
                    question.options.iter().map(|o| o.id.clone()).collect();
                // True then false, always: a reversed pair only trips the student up.
                if paper.shuffle_options && !question.is_true_false() {
                    rng.shuffle(&mut option_order);
                }
                SessionItem {
                    question_id: question.id.clone(),
                    option_order,
                    ..SessionItem::default()
                }
            })
            .collect();
        Self {
            paper_id,
            student_name,
            items,
            ..Self::default()
        }
    }

    /// Declares extra time. Only before the exam starts, so the declaration is not a way out of
    /// a late finish; returns false once the clock has run or the copy is handed in.
    pub fn set_extension(&mut self, extension: TimeExtension) -> bool {
        if self.submitted || self.elapsed_seconds > 0 {
            return false;
        }
        self.extension = extension;
        true
    }

    /// This student's time limit in seconds, extension included; 0 means no limit.
    pub fn limit_seconds(&self, paper: &Paper) -> u32 {
        self.extension
            .apply(paper.duration_minutes.saturating_mul(60))
    }

    pub fn current_item(&self) -> Option<&SessionItem> {
        self.items.get(self.current)
    }

    /// Ticks or unticks an option of the current question. A single-answer question keeps one
    /// option at most; a multiple-answer one adds or removes. Returns false when nothing changed.
    pub fn toggle(&mut self, paper: &Paper, option_id: &str) -> bool {
        if self.submitted {
            return false;
        }
        let at = self.elapsed_seconds;
        let Some(item) = self.items.get_mut(self.current) else {
            return false;
        };
        if !item.option_order.iter().any(|o| o == option_id) {
            return false;
        }
        let multiple = paper
            .question(&item.question_id)
            .is_some_and(|q| q.is_multiple());
        let question_id = item.question_id.clone();
        if let Some(index) = item.selected.iter().position(|o| o == option_id) {
            item.selected.remove(index);
            self.log
                .push(LogEntry::new(at, LogKind::Untick, &question_id, option_id));
        } else {
            if !multiple {
                for previous in item.selected.drain(..) {
                    self.log
                        .push(LogEntry::new(at, LogKind::Untick, &question_id, &previous));
                }
            }
            item.selected.push(option_id.to_string());
            self.log
                .push(LogEntry::new(at, LogKind::Tick, &question_id, option_id));
        }
        true
    }

    pub fn go_to(&mut self, index: usize) {
        if index < self.items.len() {
            self.current = index;
        }
    }

    pub fn next(&mut self) {
        self.go_to(self.current + 1);
    }

    pub fn previous(&mut self) {
        self.current = self.current.saturating_sub(1);
    }

    pub fn toggle_flag(&mut self) {
        if self.submitted {
            return;
        }
        if let Some(item) = self.items.get_mut(self.current) {
            item.flagged = !item.flagged;
        }
    }

    /// Reports the current question as unclear or flawed, or withdraws the report. Never moves
    /// to another question and never touches the answer or the "to review" flag.
    pub fn toggle_report(&mut self) {
        if self.submitted {
            return;
        }
        if let Some(item) = self.items.get_mut(self.current) {
            item.reported = !item.reported;
        }
    }

    /// Goes to the next flagged question after the current one, wrapping around.
    pub fn next_flagged(&mut self) -> bool {
        let n = self.items.len();
        let found = (1..=n)
            .map(|step| (self.current + step) % n.max(1))
            .find(|&i| self.items.get(i).is_some_and(|item| item.flagged));
        if let Some(index) = found {
            self.current = index;
        }
        found.is_some()
    }

    /// Advances the clock; the seconds count for the question on screen.
    pub fn tick(&mut self, seconds: u32) {
        if self.submitted {
            return;
        }
        self.elapsed_seconds = self.elapsed_seconds.saturating_add(seconds);
        if let Some(item) = self.items.get_mut(self.current) {
            item.seconds_spent = item.seconds_spent.saturating_add(seconds);
        }
    }

    /// The exam window lost focus (another tab, another program).
    pub fn focus_lost(&mut self) {
        if self.submitted {
            return;
        }
        self.focus_losses += 1;
        self.log.push(LogEntry::new(
            self.elapsed_seconds,
            LogKind::FocusLost,
            "",
            "",
        ));
    }

    /// The window is back after `seconds_away`.
    pub fn focus_back(&mut self, seconds_away: u32) {
        if self.submitted {
            return;
        }
        self.seconds_away = self.seconds_away.saturating_add(seconds_away);
        self.log.push(LogEntry::new(
            self.elapsed_seconds,
            LogKind::FocusBack,
            "",
            "",
        ));
    }

    /// The page was closed for `seconds` while the exam ran, then the copy was reopened. The
    /// clock is the room's: those seconds count, and the teacher sees them as a window exit.
    pub fn reopened_after(&mut self, seconds: u32) {
        if self.submitted || self.elapsed_seconds == 0 || seconds == 0 {
            return;
        }
        // A window hidden before it closed already logged its exit.
        let exit_open = self
            .log
            .iter()
            .rev()
            .find(|e| matches!(e.kind, LogKind::FocusLost | LogKind::FocusBack))
            .is_some_and(|e| e.kind == LogKind::FocusLost);
        if !exit_open {
            self.focus_lost();
        }
        self.elapsed_seconds = self.elapsed_seconds.saturating_add(seconds);
        self.focus_back(seconds);
    }

    pub fn answered_count(&self) -> usize {
        self.items.iter().filter(|i| !i.selected.is_empty()).count()
    }

    pub fn flagged_count(&self) -> usize {
        self.items.iter().filter(|i| i.flagged).count()
    }

    pub fn reported_count(&self) -> usize {
        self.items.iter().filter(|i| i.reported).count()
    }

    /// How the boxes ticked on the question at `index` compare with the count the paper
    /// announces; `None` when the paper hides the count, the question has one answer, nothing is
    /// ticked or the count is met.
    /// WHY only an announced count: the student already reads it, so comparing with it reveals
    /// nothing; a hidden count stays hidden.
    pub fn tick_gap(&self, paper: &Paper, index: usize) -> Option<TickGap> {
        if !paper.show_answer_count {
            return None;
        }
        let item = self.items.get(index)?;
        let question = paper.question(&item.question_id)?;
        let wanted = question.answers_to_tick();
        let ticked = item.selected.len();
        if !question.is_multiple() || ticked == 0 || ticked == wanted {
            return None;
        }
        Some(if ticked < wanted {
            TickGap::Fewer
        } else {
            TickGap::More
        })
    }

    /// The positions, from 0, of the questions whose ticks miss the announced count that way.
    pub fn tick_gaps(&self, paper: &Paper, gap: TickGap) -> Vec<usize> {
        (0..self.items.len())
            .filter(|&i| self.tick_gap(paper, i) == Some(gap))
            .collect()
    }

    /// A new copy started on a device where `earlier`, an unfinished copy of the same paper
    /// under a close name, already ran: its time counts for this one, written on the copy as
    /// time away from the window, and its declared extra time carries over. Retyping one's name
    /// another way never gives the time back unseen.
    pub fn take_time_from(&mut self, earlier: &Session) {
        if self.submitted
            || earlier.submitted
            || earlier.paper_id != self.paper_id
            || earlier.elapsed_seconds == 0
        {
            return;
        }
        let seconds = earlier.elapsed_seconds;
        self.extension = earlier.extension;
        self.focus_lost();
        self.elapsed_seconds = self.elapsed_seconds.saturating_add(seconds);
        self.focus_back(seconds);
    }

    /// Ends the exam; later calls return the same copy.
    pub fn submit(&mut self) -> Submission {
        if !self.submitted {
            self.submitted = true;
            self.log
                .push(LogEntry::new(self.elapsed_seconds, LogKind::Submit, "", ""));
        }
        self.draft()
    }

    /// The copy as it stands, the exam going on: what the teacher keeps of a student who never
    /// hands in. Its log has no `Submit`.
    pub fn draft(&self) -> Submission {
        Submission {
            paper_id: self.paper_id,
            student_name: self.student_name.clone(),
            answers: self
                .items
                .iter()
                .map(|item| Answer {
                    question_id: item.question_id.clone(),
                    selected: item.selected.clone(),
                    seconds_spent: item.seconds_spent,
                    reported: item.reported,
                })
                .collect(),
            elapsed_seconds: self.elapsed_seconds,
            focus_losses: self.focus_losses,
            seconds_away: self.seconds_away,
            log: self.log.clone(),
            extension: self.extension,
        }
    }

    /// Time left, pace and overtime; also arms or re-arms the pace alert.
    pub fn time_status(&mut self, paper: &Paper) -> TimeStatus {
        let status = TimeStatus::compute(paper, self, self.pace_alerted);
        self.pace_alerted = status.pace_alerted;
        status
    }
}

/// Ticks that miss the count a multiple-answer question announces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickGap {
    Fewer,
    More,
}

/// True when two names typed for one paper are likely one student: the same name whatever the
/// case, accents and spaces, one letter apart (missing, extra, changed, or two swapped), or the
/// same words in another order ("Bernard Hugo").
pub fn similar_names(a: &str, b: &str) -> bool {
    let (a, b) = (name_key(a), name_key(b));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let words = |key: &str| {
        let mut list: Vec<String> = key.split(' ').map(str::to_string).collect();
        list.sort();
        list
    };
    if words(&a) == words(&b) {
        return true;
    }
    let squeeze = |key: &str| key.chars().filter(|c| *c != ' ').collect::<Vec<char>>();
    at_most_one_edit(&squeeze(&a), &squeeze(&b))
}

/// One insertion, deletion, substitution or swap of neighbours at most.
fn at_most_one_edit(a: &[char], b: &[char]) -> bool {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if long.len() - short.len() > 1 {
        return false;
    }
    let first = short
        .iter()
        .zip(long)
        .position(|(x, y)| x != y)
        .unwrap_or(short.len());
    if short.len() == long.len() {
        if first == short.len() {
            return true;
        }
        let swapped = first + 1 < short.len()
            && short[first] == long[first + 1]
            && short[first + 1] == long[first]
            && short[first + 2..] == long[first + 2..];
        swapped || short[first + 1..] == long[first + 1..]
    } else {
        short[first..] == long[first + 1..]
    }
}

/// Collapses spaces and trims, so "  Alex   Example " and "Alex Example" are the same student.
pub fn normalize_name(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What finds a student's copy again, whatever the case, the accents and the spaces typed:
/// "ines  morel" and "Inès Morel" give the same key. The copy still shows the name as typed.
/// WHY: a phone keyboard drops or adds accents and capitals; a missed key silently started a
/// blank copy.
pub fn name_key(name: &str) -> String {
    let mut key = String::new();
    for c in normalize_name(name).chars() {
        match c {
            'æ' | 'Æ' => key.push_str("AE"),
            'œ' | 'Œ' => key.push_str("OE"),
            // The typographic apostrophe of phone keyboards, as the straight one.
            '\u{2019}' | '\u{2018}' | '`' | '\u{b4}' => key.push('\''),
            _ => key.extend(plain_letter(c).unwrap_or(c).to_uppercase()),
        }
    }
    key
}

/// The plain letter under a Latin accented one, as names are written in class: `é` gives `e`,
/// `Ç` gives `C`. Other characters give nothing.
pub fn plain_letter(c: char) -> Option<char> {
    const TABLE: [(&str, char); 26] = [
        ("àáâãäåāăą", 'a'),
        ("ÀÁÂÃÄÅĀĂĄ", 'A'),
        ("çćč", 'c'),
        ("ÇĆČ", 'C'),
        ("ďđ", 'd'),
        ("ĎĐ", 'D'),
        ("èéêëēěęė", 'e'),
        ("ÈÉÊËĒĚĘĖ", 'E'),
        ("ğ", 'g'),
        ("Ğ", 'G'),
        ("ìíîïīı", 'i'),
        ("ÌÍÎÏĪİ", 'I'),
        ("łľĺ", 'l'),
        ("ŁĽĹ", 'L'),
        ("ñńň", 'n'),
        ("ÑŃŇ", 'N'),
        ("òóôõöøōő", 'o'),
        ("ÒÓÔÕÖØŌŐ", 'O'),
        ("řŕ", 'r'),
        ("ŘŔ", 'R'),
        ("śšş", 's'),
        ("ŚŠŞ", 'S'),
        ("ùúûüūůű", 'u'),
        ("ÙÚÛÜŪŮŰ", 'U'),
        ("ýÿ", 'y'),
        ("ÝŸ", 'Y'),
    ];
    match c {
        'ť' => Some('t'),
        'Ť' => Some('T'),
        'ź' | 'ż' | 'ž' => Some('z'),
        'Ź' | 'Ż' | 'Ž' => Some('Z'),
        _ => TABLE
            .iter()
            .find(|(accented, _)| accented.contains(c))
            .map(|(_, plain)| *plain),
    }
}
