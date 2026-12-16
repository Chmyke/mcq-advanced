//! The correction, once the answer key is open: the result first (mark, a word on it, themes,
//! where to start), then one question at a time, the mistakes first, as the earlier tool did.
//! What to show is decided by plain functions, so tests check it without a screen.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use mcq_crypto::PackageHeader;
use mcq_engine::{Session, format_duration};
use mcq_grade::{GradeResult, MIN_DIAGNOSTIC_QUESTIONS, Mastery, Status};
use mcq_model::{Block, Paper};

use crate::icon::{Glyph, Icon, IconButton};
use crate::markdown;
use crate::render::{self, Content};
use crate::texts::Texts;

/// True when handing in opens the correction at once: practice papers carry an open key, while
/// an exam waits for the end code its teacher gives once every copy is in, even when it opened
/// without a code.
pub fn correction_on_hand_in(header: &PackageHeader) -> bool {
    header.practice
}

/// What the bar of the correction offers, under the mark.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResultActions {
    /// A sealed copy exists and can be saved (again).
    pub has_copy: bool,
    /// The copy already went out as a file: the button says "again" only then.
    pub copy_saved: bool,
    /// The paper came from a link that others can open.
    pub can_share: bool,
    /// What the last share did, read out to the student.
    pub shared: Option<&'static str>,
    /// A practice paper: it can be taken again.
    pub practice: bool,
    /// What the last save did ("File downloaded: ..."), read out to the student.
    pub saved: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultAction {
    SaveCopy,
    Share,
    /// Practice only: the answers go, the paper starts again.
    Retry,
}

/// The bar of the correction: save the copy again, take a practice paper again, share the paper.
/// Nothing when none applies. Saving is secondary here: the copy was saved after handing in.
pub fn result_actions(
    actions: &ResultActions,
    t: &'static Texts,
    on: EventHandler<ResultAction>,
) -> Element {
    if !actions.has_copy && !actions.can_share && !actions.practice {
        return rsx! {};
    }
    let status = actions
        .saved
        .clone()
        .or_else(|| actions.shared.map(str::to_string))
        .unwrap_or_default();
    rsx! {
        div { class: "result-actions card", role: "group", "aria-label": "{t.result_actions}",
            div { class: "result-buttons",
                if actions.practice {
                    IconButton { class: "primary", icon: Icon::Undo, label: t.retry, tip: t.retry, shown: true,
                        onclick: move |_| on.call(ResultAction::Retry) }
                }
                if actions.has_copy {
                    IconButton { icon: Icon::Download, label: if actions.copy_saved { t.save_again } else { t.save_copy },
                        tip: if actions.copy_saved { t.save_again } else { t.save_copy }, shown: true,
                        onclick: move |_| on.call(ResultAction::SaveCopy) }
                }
                if actions.can_share {
                    IconButton { icon: Icon::Share, label: t.share_short, tip: t.share_paper, shown: true,
                        onclick: move |_| on.call(ResultAction::Share) }
                }
            }
            if actions.practice { p { class: "muted", "{t.retry_hint}" } }
            p { class: "muted", role: "status", "{status}" }
        }
    }
}

/// Which questions the review walks through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    /// Anything short of full credit, blanks included.
    #[default]
    Mistakes,
    All,
    Right,
}

/// Where the student is in the review. "Understood" marks last for the visit only.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReviewState {
    pub filter: Filter,
    /// Position in the filtered list.
    pub position: usize,
    /// Session indices the student marked as understood.
    pub understood: BTreeSet<usize>,
    /// The printable revision sheet is open instead of the correction.
    pub sheet: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewAction {
    Filter(Filter),
    /// A question of the session, by index: opens it, under "All" if the filter hides it.
    Go(usize),
    Previous,
    Next,
    /// Marks the question understood and moves on; pressed again, unmarks it.
    Understood,
    OpenSheet,
    CloseSheet,
    /// The caller prints the open sheet.
    PrintSheet,
    /// The caller downloads the sheet as a page.
    DownloadSheet,
}

fn status(result: &GradeResult, question_id: &str) -> Status {
    result
        .outcomes
        .iter()
        .find(|o| o.question_id == question_id)
        .map_or(Status::Unanswered, |o| o.status)
}

/// The session indices a filter keeps, in the student's order.
pub fn indices(session: &Session, result: &GradeResult, filter: Filter) -> Vec<usize> {
    session
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            let right = status(result, &item.question_id) == Status::Correct;
            match filter {
                Filter::Mistakes => !right,
                Filter::All => true,
                Filter::Right => right,
            }
        })
        .map(|(i, _)| i)
        .collect()
}

impl ReviewState {
    /// Where a correction opens: on the mistakes, or on every question when there is none, so
    /// a perfect copy never lands on an empty list.
    pub fn opening(session: &Session, result: &GradeResult) -> Self {
        let filter = if indices(session, result, Filter::Mistakes).is_empty() {
            Filter::All
        } else {
            Filter::Mistakes
        };
        ReviewState {
            filter,
            ..ReviewState::default()
        }
    }

    /// The session index on screen, if the filter keeps any question.
    pub fn current(&self, session: &Session, result: &GradeResult) -> Option<usize> {
        let list = indices(session, result, self.filter);
        list.get(self.position.min(list.len().saturating_sub(1)))
            .copied()
    }

    /// Applies a navigation action; downloads are the caller's.
    pub fn apply(&mut self, action: ReviewAction, session: &Session, result: &GradeResult) {
        let len = indices(session, result, self.filter).len();
        match action {
            ReviewAction::Filter(filter) => {
                self.filter = filter;
                self.position = 0;
            }
            ReviewAction::Go(index) => {
                let list = indices(session, result, self.filter);
                match list.iter().position(|&i| i == index) {
                    Some(position) => self.position = position,
                    None => {
                        self.filter = Filter::All;
                        self.position = index;
                    }
                }
            }
            ReviewAction::Previous => self.position = self.position.saturating_sub(1),
            ReviewAction::Next => self.position = (self.position + 1).min(len.saturating_sub(1)),
            ReviewAction::Understood => {
                if let Some(index) = self.current(session, result)
                    && !self.understood.remove(&index)
                {
                    self.understood.insert(index);
                    self.position = (self.position + 1).min(len.saturating_sub(1));
                }
            }
            ReviewAction::OpenSheet => self.sheet = true,
            ReviewAction::CloseSheet => self.sheet = false,
            ReviewAction::PrintSheet | ReviewAction::DownloadSheet => {}
        }
    }
}

/// A word on the mark, from the earlier tool: 16, 13, 10 and 6 out of 20 are the steps.
pub fn appreciation(mark: f32, t: &Texts) -> &'static str {
    let step = match mark {
        m if m >= 16.0 => 0,
        m if m >= 13.0 => 1,
        m if m >= 10.0 => 2,
        m if m >= 6.0 => 3,
        _ => 4,
    };
    t.appreciations[step]
}

/// A theme to review: title, success rate from 0 to 1, where to revise.
#[derive(Debug, Clone, PartialEq)]
pub struct WeakTheme {
    pub title: String,
    pub rate: f32,
    pub course_ref: String,
}

/// At most this many themes in "to review".
pub const WEAK_THEMES: usize = 5;

/// The themes to review first, among those with enough questions to say so, weakest first: the
/// to-relearn ones when there are any, otherwise only the weakest fragile one (ties included).
/// WHY not every fragile theme: at 60 % everywhere, "review first" would name the whole paper.
pub fn weak_themes(full: &Paper, result: &GradeResult) -> Vec<WeakTheme> {
    let assessed: Vec<_> = result
        .themes
        .iter()
        .filter(|th| {
            th.total >= MIN_DIAGNOSTIC_QUESTIONS
                && matches!(th.mastery(), Mastery::Fragile | Mastery::ToRelearn)
        })
        .collect();
    let relearn = assessed.iter().any(|th| th.mastery() == Mastery::ToRelearn);
    let lowest = assessed
        .iter()
        .map(|th| th.rate())
        .min_by(f32::total_cmp)
        .unwrap_or(0.0);
    let mut weak: Vec<WeakTheme> = assessed
        .into_iter()
        .filter(|th| {
            if relearn {
                th.mastery() == Mastery::ToRelearn
            } else {
                th.rate() <= lowest
            }
        })
        .map(|th| {
            let theme = full.theme(&th.theme_id);
            WeakTheme {
                title: theme.map_or_else(|| th.theme_id.clone(), |x| x.title.clone()),
                rate: th.rate(),
                course_ref: theme.map(|x| x.course_ref.clone()).unwrap_or_default(),
            }
        })
        .collect();
    weak.sort_by(|a, b| a.rate.total_cmp(&b.rate));
    weak.truncate(WEAK_THEMES);
    weak
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pace {
    /// Under a third of the expected time.
    Quick,
    /// Over twice the expected time.
    Long,
}

/// How the time spent compares with the time the author expected.
pub fn pace(spent: u32, expected: u32) -> Option<Pace> {
    if spent == 0 || expected == 0 {
        None
    } else if spent * 3 < expected {
        Some(Pace::Quick)
    } else if spent > expected * 2 {
        Some(Pace::Long)
    } else {
        None
    }
}

/// The mark out of 20, to the tenth as the teacher reads it: the word on it follows the same
/// figure, so 15.96 reads 16.0 and "Solid".
pub fn mark_on_20(result: &GradeResult) -> f32 {
    (result.mark(20.0) * 10.0).round() / 10.0
}

/// A mark to the tenth, with the language's decimal separator: 12.7, or 12,7 in French; a whole
/// mark without its zero: 20, not 20.0.
pub fn mark_text(mark: f32, t: &Texts) -> String {
    let text = format!("{:.1}", (mark * 10.0).round() / 10.0);
    text.strip_suffix(".0")
        .unwrap_or(&text)
        .replace('.', t.decimal)
}

/// The points a question brought, in question points: its credit, or what a wrong answer or a
/// blank took off. `None` for a question the key no longer has, which never counts.
pub fn question_points(full: &Paper, result: &GradeResult, question_id: &str) -> Option<f32> {
    let outcome = result
        .outcomes
        .iter()
        .find(|o| o.question_id == question_id)?;
    Some(match outcome.status {
        Status::Correct | Status::Partial => outcome.credit,
        Status::Wrong => outcome.credit - full.penalty,
        Status::Unanswered => -full.unanswered_penalty,
    })
}

/// "0,5 / 1 point": what a question brought out of its point.
pub fn points_line(value: f32, t: &Texts) -> String {
    crate::texts::fill(
        t.points_line,
        &[
            ("got", render::points(value, t)),
            ("max", "1".to_string()),
            ("unit", t.point_one.to_string()),
        ],
    )
}

/// The teacher's number of each question of the session when the order was shuffled, so the
/// class speaks of the same "question 7"; `None` when every question sits at its paper place.
pub fn paper_numbers(full: &Paper, session: &Session) -> Option<Vec<Option<usize>>> {
    let numbers: Vec<Option<usize>> = session
        .items
        .iter()
        .map(|item| {
            full.questions
                .iter()
                .position(|q| q.id == item.question_id)
                .map(|p| p + 1)
        })
        .collect();
    let shuffled = numbers.iter().enumerate().any(|(k, n)| *n != Some(k + 1));
    shuffled.then_some(numbers)
}

/// "Question 7": the teacher's number, the one the class and the revision sheet speak of,
/// even when the student met it third. Its place on screen is the student's own order.
pub fn question_title(full: &Paper, session: &Session, index: usize, t: &Texts) -> String {
    let number = paper_numbers(full, session)
        .and_then(|n| n.get(index).copied().flatten())
        .unwrap_or(index + 1);
    format!("{} {number}", t.question)
}

/// What an option of the correction says about the student's box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Ticked, and right.
    Hit,
    /// Right, not ticked.
    Missed,
    /// Ticked, and wrong.
    Wrong,
    /// Wrong, not ticked.
    Other,
}

impl Verdict {
    pub fn of(correct: bool, picked: bool) -> Self {
        match (correct, picked) {
            (true, true) => Verdict::Hit,
            (true, false) => Verdict::Missed,
            (false, true) => Verdict::Wrong,
            (false, false) => Verdict::Other,
        }
    }

    fn class(self) -> &'static str {
        match self {
            Verdict::Hit => "hit",
            Verdict::Missed => "missed",
            Verdict::Wrong => "wrong",
            Verdict::Other => "other",
        }
    }

    /// The words that say it, so colour is never the only sign.
    fn tag(self, t: &Texts) -> &'static str {
        match self {
            Verdict::Hit => t.tag_hit,
            Verdict::Missed => t.tag_missed,
            Verdict::Wrong => t.tag_wrong,
            Verdict::Other => "",
        }
    }
}

/// The mark of a verdict: a check in a full green disc, a check in a dashed green ring, a cross
/// in a red disc; an empty place for a wrong option left alone.
fn verdict_mark(verdict: Verdict) -> Element {
    let class = format!("verdict-mark {}", verdict.class());
    match verdict {
        Verdict::Hit | Verdict::Missed => {
            rsx! { span { class: "{class}", "aria-hidden": "true", Glyph { icon: Icon::Check } } }
        }
        Verdict::Wrong => {
            rsx! { span { class: "{class}", "aria-hidden": "true", Glyph { icon: Icon::Close } } }
        }
        Verdict::Other => rsx! { span { class: "{class}", "aria-hidden": "true" } },
    }
}

/// The legend of the marks, once, above the questions.
pub fn legend(t: &'static Texts) -> Element {
    let items = [Verdict::Hit, Verdict::Missed, Verdict::Wrong];
    rsx! {
        p { class: "legend muted",
            span { class: "legend-title", "{t.legend_title}" }
            for verdict in items {
                span { key: "{verdict.class()}", class: "legend-item",
                    {verdict_mark(verdict)}
                    "{verdict.tag(t)}"
                }
            }
        }
    }
}

fn status_text(status: Status, t: &Texts) -> (&'static str, &'static str) {
    match status {
        Status::Correct => (t.correct, "ok"),
        Status::Partial => (t.partial, "part"),
        Status::Wrong => (t.wrong, "ko"),
        Status::Unanswered => (t.unanswered, "blank"),
    }
}

/// One question of the correction: what was asked, its points, then each option once: the
/// student's box, its verdict in a mark and in words, and its explanation (those of the options
/// left alone fold away); the rule and where to revise.
pub fn question_review(
    full: &Paper,
    session: &Session,
    result: &GradeResult,
    index: usize,
    t: &'static Texts,
    content: Content<'_>,
) -> Option<Element> {
    let item = session.items.get(index)?;
    let question = full.question(&item.question_id)?;
    let (mut status_label, mut class) = status_text(status(result, &item.question_id), t);
    // Right boxes only, too few of them: nothing was wrong, something was missing.
    let ticked_only_right = item
        .selected
        .iter()
        .all(|id| question.option(id).is_some_and(|o| o.is_correct));
    if status_label == t.wrong && ticked_only_right && question.is_incomplete(item.selected.len()) {
        (status_label, class) = (t.incomplete, "part");
    }
    let title = question_title(full, session, index, t);
    let points = question_points(full, result, &item.question_id).map(|p| points_line(p, t));
    let multiple = question.is_multiple();
    let boxes = (multiple && !item.selected.is_empty()).then(|| {
        let right = item
            .selected
            .iter()
            .filter(|id| question.option(id).is_some_and(|o| o.is_correct))
            .count();
        crate::texts::fill(
            t.boxes_line,
            &[
                ("right", right.to_string()),
                ("expected", question.correct_count().to_string()),
                ("wrong", (item.selected.len() - right).to_string()),
            ],
        )
    });
    let theme = full
        .theme(&question.theme_id)
        .map(|th| th.title.clone())
        .unwrap_or_default();
    // The same share the exam's gauge showed; the author's estimate when there was no limit.
    // WHY plain: a time highlighted in yellow read as a reproach; the teacher has the signal.
    let limit = session.limit_seconds(full);
    let expected = if limit > 0 {
        limit / u32::try_from(session.items.len().max(1)).unwrap_or(u32::MAX)
    } else {
        question.effective_seconds()
    };
    let time_line = crate::texts::fill(
        t.time_line,
        &[
            ("spent", format_duration(item.seconds_spent)),
            ("expected", format_duration(expected)),
        ],
    );
    let f = content.formulas;
    let options: Vec<(String, String, Verdict, String)> = item
        .option_order
        .iter()
        .filter_map(|id| {
            let o = question.option(id)?;
            Some((
                id.clone(),
                markdown::inline(&o.text, f),
                Verdict::of(o.is_correct, item.selected.contains(id)),
                markdown::block(&o.explanation, f),
            ))
        })
        .collect();
    let box_shape = if multiple { "square" } else { "round" };
    let rule = (!question.rule.trim().is_empty()).then(|| markdown::block(&question.rule, f));
    let course = question.course_ref.clone();
    Some(rsx! {
        article { key: "{index}", class: "review-item {class}",
            h2 { "{title}" span { class: "status-badge {class}", "{status_label}" } }
            if let Some(points) = points { p { class: "points {class}", strong { "{points}" } } }
            if let Some(boxes) = boxes { p { class: "boxes muted", "{boxes}" } }
            p { class: "context muted",
                if !theme.is_empty() { "{theme} · " }
                span { class: "time", "{time_line}" }
            }
            {render::body(question, content)}
            ul { class: "review-options",
                for (id, text, verdict, why) in options {
                    li { key: "{id}", class: "verdict-{verdict.class()}",
                        span {
                            class: if matches!(verdict, Verdict::Hit | Verdict::Wrong) { "box {box_shape} ticked" } else { "box {box_shape}" },
                            "aria-hidden": "true",
                        }
                        {verdict_mark(verdict)}
                        div { class: "option-main",
                            span { class: "option-text", dangerous_inner_html: "{text}" }
                            if verdict != Verdict::Other { em { class: "tag", " ({verdict.tag(t)})" } }
                            if !why.trim().is_empty() {
                                if verdict == Verdict::Other {
                                    details { class: "explanation",
                                        summary { "{t.explanation}" }
                                        div { dangerous_inner_html: "{why}" }
                                    }
                                } else {
                                    div { class: "explanation", dangerous_inner_html: "{why}" }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(rule) = rule {
                div { class: "rule",
                    p { class: "rule-title", Glyph { icon: Icon::Info } strong { "{t.rule}" } }
                    div { class: "prose", dangerous_inner_html: "{rule}" }
                }
            }
            if !course.is_empty() {
                p { class: "course muted", Glyph { icon: Icon::Book } strong { "{t.review}" } " {course}" }
            }
        }
    })
}

/// The result and the guided correction.
pub fn review_screen(
    full: &Paper,
    session: &Session,
    result: &GradeResult,
    state: &ReviewState,
    t: &'static Texts,
    content: Content<'_>,
    on: EventHandler<ReviewAction>,
) -> Element {
    review_screen_with(full, session, result, state, t, content, on, rsx! {})
}

/// The result and the guided correction, with `actions` (save, take again, share) under the
/// mark; the printable revision sheet instead while it is open.
#[allow(clippy::too_many_arguments)] // WHY: `review_screen` plus the row of actions.
pub fn review_screen_with(
    full: &Paper,
    session: &Session,
    result: &GradeResult,
    state: &ReviewState,
    t: &'static Texts,
    content: Content<'_>,
    on: EventHandler<ReviewAction>,
    actions: Element,
) -> Element {
    if state.sheet {
        let sheet = revision_html(full, session, result, t, content.formulas);
        return rsx! {
            div { class: "sheet-actions card",
                IconButton { class: "primary", icon: Icon::Print, label: t.sheet_print, shown: true,
                    onclick: move |_| on.call(ReviewAction::PrintSheet) }
                IconButton { icon: Icon::Download, label: t.sheet_download, shown: true,
                    onclick: move |_| on.call(ReviewAction::DownloadSheet) }
                IconButton { icon: Icon::ArrowLeft, label: t.sheet_back, shown: true,
                    onclick: move |_| on.call(ReviewAction::CloseSheet) }
            }
            div { class: "sheet card", lang: (!full.lang.is_empty()).then(|| full.lang.clone()),
                dangerous_inner_html: "{sheet}" }
        };
    }
    let mark = mark_text(mark_on_20(result), t);
    let word = appreciation(mark_on_20(result), t);
    let minutes = format_duration(session.elapsed_seconds);
    let overtime = (result.overtime_seconds > 0).then(|| {
        // To the second, as the teacher reads it on the copy.
        crate::texts::fill(
            t.overtime_note,
            &[("d", format_duration(result.overtime_seconds))],
        )
    });
    let total = crate::texts::fill(
        t.total_line,
        &[
            ("sum", render::points(result.net_score, t)),
            ("n", result.total.to_string()),
            ("mark", mark.clone()),
        ],
    );
    let floored = result.net_score < 0.0;
    let themes: Vec<(String, u32, &'static str, &'static str)> = result
        .themes
        .iter()
        .filter(|th| th.total > 0)
        .map(|th| {
            let title = full
                .theme(&th.theme_id)
                .map_or_else(|| th.theme_id.clone(), |x| x.title.clone());
            let (label, class) = match th.mastery() {
                Mastery::Acquired => (t.acquired, "acquired"),
                Mastery::Fragile => (t.fragile, "fragile"),
                Mastery::ToRelearn | Mastery::NotAssessed => (t.to_relearn, "relearn"),
            };
            (title, (th.rate() * 100.0).round() as u32, label, class)
        })
        .collect();
    let weak = weak_themes(full, result);
    let single_theme = themes.len() <= 1;
    let current = state.current(session, result);
    let list = indices(session, result, state.filter);
    let position = current
        .and_then(|c| list.iter().position(|&i| i == c))
        .unwrap_or(0);
    let count = list.len();
    let mistakes = indices(session, result, Filter::Mistakes);
    let understood_line = (!mistakes.is_empty()).then(|| {
        let n = mistakes
            .iter()
            .filter(|i| state.understood.contains(i))
            .count();
        crate::texts::fill(
            t.understood_count,
            &[("n", n.to_string()), ("total", mistakes.len().to_string())],
        )
    });
    let segments: Vec<(usize, &'static str, bool, bool, String)> = session
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let (word, class) = status_text(status(result, &item.question_id), t);
            let understood = state.understood.contains(&i);
            let mut name = format!("{} {}, {word}", t.question, i + 1);
            if understood {
                name = format!("{name}, {}", t.understood_on);
            }
            (i, class, Some(i) == current, understood, name)
        })
        .collect();
    let question = current.and_then(|i| question_review(full, session, result, i, t, content));
    let understood = current.is_some_and(|i| state.understood.contains(&i));
    let mistake_on_screen = current.is_some_and(|i| mistakes.contains(&i));
    let filters = [
        (Filter::Mistakes, t.filter_mistakes),
        (Filter::All, t.filter_all),
        (Filter::Right, t.filter_right),
    ];
    rsx! {
        section { class: "review", lang: (!full.lang.is_empty()).then(|| full.lang.clone()),
            h1 { class: "sr-only", "{full.title}" }
            div { class: "card score",
                p { class: "big score-mark", "{mark} / 20" }
                p { class: "appreciation", "{word}" }
                p { class: "counts",
                    span { class: "ok", "{result.correct} {t.correct}" } " · "
                    if result.partial > 0 { span { class: "part", "{result.partial} {t.partial}" } " · " }
                    span { class: "ko", "{result.wrong} {t.wrong}" } " · "
                    span { "{result.unanswered} {t.unanswered}" } " · "
                    span { "{minutes}" }
                    if let Some(over) = overtime { " ({over})" }
                }
                p { class: "total muted",
                    "{total}"
                    if floored { " {t.total_floored}" }
                }
                // With one theme, its bar would repeat the mark in other words, and its own
                // thresholds could seem to contradict the word on the mark.
                if !single_theme {
                    h2 { "{t.mastery}" }
                    ul { class: "theme-bars",
                        for (k, (title, rate, label, class)) in themes.into_iter().enumerate() {
                            li { key: "{k}",
                                span { class: "theme-name", "{title}" }
                                span { class: "bar", span { class: "fill {class}", style: "width: {rate}%" } }
                                span { class: "theme-rate", "{rate} % ({label})" }
                            }
                        }
                    }
                }
                // With one theme, the bar above already says it.
                if !weak.is_empty() && !single_theme {
                    h2 { "{t.to_review_title}" }
                    ol { class: "weak-themes",
                        for (k, th) in weak.into_iter().enumerate() {
                            li { key: "{k}", strong { "{th.title}" }
                                if !th.course_ref.is_empty() { " → {th.course_ref}" }
                            }
                        }
                    }
                }
                div { class: "actions",
                    IconButton { icon: Icon::Sheet, label: t.sheet_open, shown: true,
                        onclick: move |_| on.call(ReviewAction::OpenSheet) }
                }
            }
            {actions}
            div { class: "review-guide",
                {legend(t)}
                div { class: "segmented", role: "group", "aria-label": "{t.show}",
                    for (filter, label) in filters {
                        button { key: "{label}", "aria-pressed": "{state.filter == filter}",
                            onclick: move |_| on.call(ReviewAction::Filter(filter)), "{label}" }
                    }
                }
                nav { class: "segments", "aria-label": "{t.overview}",
                    for (i, class, here, understood, name) in segments {
                        button { key: "{i}", class: if here { "segment {class} current" } else { "segment {class}" },
                            "aria-current": if here { "step" } else { "false" },
                            title: "{name}",
                            "aria-label": "{name}",
                            onclick: move |_| on.call(ReviewAction::Go(i)),
                            if understood { span { class: "segment-understood", "aria-hidden": "true", Glyph { icon: Icon::Check } } }
                        }
                    }
                }
                if let Some(line) = understood_line { p { class: "muted understood-count", "{line}" } }
                if mistakes.is_empty() { p { class: "ok-note", "{t.no_mistakes}" } }
                if let Some(question) = question {
                    p { class: "muted position", "{position + 1} / {count}" }
                    {question}
                    div { class: "nav",
                        IconButton { disabled: position == 0, icon: Icon::ArrowLeft, label: t.previous, tip: t.previous_tip, shown: true,
                            onclick: move |_| on.call(ReviewAction::Previous) }
                        if mistake_on_screen {
                            IconButton { class: if understood { "understood on" } else { "understood" }, aria_pressed: "{understood}",
                                icon: Icon::Check, label: if understood { t.understood_on } else { t.understood }, shown: true,
                                onclick: move |_| on.call(ReviewAction::Understood) }
                        }
                        IconButton { class: "primary next", disabled: position + 1 >= count, icon: Icon::ArrowRight, label: t.next, tip: t.next_tip, shown: true,
                            onclick: move |_| on.call(ReviewAction::Next) }
                    }
                    p { class: "muted keyboard-hint", "{t.review_keys}" }
                } else {
                    p { class: "ok-note", "{t.filter_empty}" }
                }
            }
        }
    }
}

/// Text from a paper or a student, safe inside HTML.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The student's revision sheet, as the HTML of a page to read and print: where they stand,
/// each mistake with every option's verdict and why, the rule (formulas rendered as in the
/// correction), where to start. The same markup shows in the player and in the downloaded page.
pub fn revision_html(
    full: &Paper,
    session: &Session,
    result: &GradeResult,
    t: &Texts,
    formulas: &mcq_math::Formulas,
) -> String {
    let mut out = String::new();
    let mark = mark_text(mark_on_20(result), t);
    out.push_str(&format!(
        "<p class=\"sheet-kind\">{}</p>\n<h1>{}</h1>\n<p class=\"sheet-who\">{} · {mark} / 20 · {}</p>\n",
        escape(t.sheet_title),
        escape(&full.title),
        escape(&session.student_name),
        escape(appreciation(mark_on_20(result), t))
    ));
    out.push_str(&format!(
        "<h2>{}</h2>\n<table><thead><tr><th>{}</th><th>{}</th><th>{}</th></tr></thead><tbody>\n",
        escape(t.sheet_where),
        escape(t.sheet_theme),
        escape(t.sheet_success),
        escape(t.sheet_state)
    ));
    for th in result.themes.iter().filter(|th| th.total > 0) {
        let title = full
            .theme(&th.theme_id)
            .map_or_else(|| th.theme_id.clone(), |x| x.title.clone());
        let state = match th.mastery() {
            Mastery::Acquired => t.acquired,
            Mastery::Fragile => t.fragile,
            Mastery::ToRelearn | Mastery::NotAssessed => t.to_relearn,
        };
        out.push_str(&format!(
            "<tr><td>{}</td><td>{} %</td><td>{}</td></tr>\n",
            escape(&title),
            (th.rate() * 100.0).round(),
            escape(state)
        ));
    }
    out.push_str("</tbody></table>\n");
    let mistakes = indices(session, result, Filter::Mistakes);
    out.push_str(&format!(
        "<h2>{} ({})</h2>\n",
        escape(t.sheet_mistakes),
        mistakes.len()
    ));
    if mistakes.is_empty() {
        out.push_str(&format!("<p>{}</p>\n", escape(t.sheet_none)));
    }
    for i in mistakes {
        let item = &session.items[i];
        let Some(q) = full.question(&item.question_id) else {
            continue;
        };
        out.push_str("<section class=\"sheet-question\">\n");
        let points = question_points(full, result, &item.question_id)
            .map(|p| format!(" · {}", points_line(p, t)))
            .unwrap_or_default();
        out.push_str(&format!(
            "<h3>{}{}</h3>\n",
            escape(&question_title(full, session, i, t)),
            escape(&points)
        ));
        for block in &q.body {
            match block {
                Block::Text(text) => out.push_str(&markdown::block(text, formulas)),
                Block::Code(code) => out.push_str(&format!(
                    "<pre><code>{}</code></pre>\n",
                    escape(&code.source)
                )),
                Block::Media(media) => {
                    out.push_str(&format!("<p><em>({})</em></p>\n", escape(&media.alt)))
                }
            }
        }
        out.push_str("<ul class=\"sheet-options\">\n");
        for id in &item.option_order {
            let Some(o) = q.option(id) else { continue };
            let verdict = Verdict::of(o.is_correct, item.selected.contains(id));
            let sign = match verdict {
                Verdict::Hit | Verdict::Missed => "✓",
                Verdict::Wrong => "✗",
                Verdict::Other => "·",
            };
            out.push_str(&format!(
                "<li class=\"{}\"><span class=\"sign\">{sign}</span> {}",
                verdict.class(),
                markdown::inline(&o.text, formulas)
            ));
            let tag = verdict.tag(t);
            if !tag.is_empty() {
                out.push_str(&format!(" <em>({})</em>", escape(tag)));
            }
            if verdict != Verdict::Other && !o.explanation.trim().is_empty() {
                out.push_str(&format!(
                    "<div class=\"why\">{}</div>",
                    markdown::block(&o.explanation, formulas)
                ));
            }
            out.push_str("</li>\n");
        }
        out.push_str("</ul>\n");
        if !q.rule.trim().is_empty() {
            out.push_str(&format!(
                "<div class=\"sheet-rule\"><strong>{}</strong> {}</div>\n",
                escape(t.rule),
                markdown::block(&q.rule, formulas)
            ));
        }
        if !q.course_ref.is_empty() {
            out.push_str(&format!(
                "<p><em>{} {}</em></p>\n",
                escape(t.review),
                escape(&q.course_ref)
            ));
        }
        out.push_str("</section>\n");
    }
    let weak = weak_themes(full, result);
    if !weak.is_empty() {
        out.push_str(&format!("<h2>{}</h2>\n<ol>\n", escape(t.sheet_start)));
        for th in &weak {
            out.push_str(&format!("<li>{}", escape(&th.title)));
            if !th.course_ref.is_empty() {
                out.push_str(&format!(" ({})", escape(&th.course_ref)));
            }
            out.push_str("</li>\n");
        }
        out.push_str("</ol>\n");
    }
    out
}

/// The look of the downloaded sheet: plain, light, printable.
const SHEET_STYLE: &str = "body{font-family:system-ui,sans-serif;line-height:1.5;max-width:46rem;margin:1.5rem auto;padding:0 1rem;color:#1d1d1b}\
table{border-collapse:collapse}td,th{border:1px solid #bbb;padding:.2rem .6rem;text-align:left}\
.sheet-question{break-inside:avoid;border-top:1px solid #ccc;padding-top:.5rem}\
.sheet-options{list-style:none;padding:0}.sheet-options li{margin:.3rem 0}.sign{display:inline-block;width:1.2em;font-weight:700}\
.hit .sign,.missed .sign{color:#2b6b14}.wrong .sign{color:#a32d2d}.why{color:#5f5e5a;margin-left:1.2em}\
.sheet-rule{background:#e6effb;border-radius:6px;padding:.3rem .6rem}math{font-size:1.1em;math-style:normal}\
pre{background:#f4f4f2;padding:.5rem;overflow-x:auto}";

/// The sheet as a page of its own, to keep or print outside the player.
pub fn revision_page(
    full: &Paper,
    session: &Session,
    result: &GradeResult,
    t: &Texts,
    formulas: &mcq_math::Formulas,
) -> String {
    let lang = if full.lang.is_empty() {
        "en"
    } else {
        full.lang.as_str()
    };
    format!(
        "<!doctype html>\n<html lang=\"{}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{} · {}</title><style>{SHEET_STYLE}</style></head>\n<body>\n{}</body></html>\n",
        escape(lang),
        escape(t.sheet_title),
        escape(&full.title),
        revision_html(full, session, result, t, formulas)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texts::Lang;
    use mcq_engine::SessionItem;
    use mcq_grade::{Outcome, ThemeResult};

    fn session(n: usize) -> Session {
        Session {
            items: (0..n)
                .map(|i| SessionItem {
                    question_id: format!("q{i}"),
                    ..SessionItem::default()
                })
                .collect(),
            ..Session::default()
        }
    }

    fn result(statuses: &[Status]) -> GradeResult {
        GradeResult {
            outcomes: statuses
                .iter()
                .enumerate()
                .map(|(i, s)| Outcome {
                    question_id: format!("q{i}"),
                    status: *s,
                    credit: f32::from(u8::from(*s == Status::Correct)),
                    seconds_spent: 0,
                })
                .collect(),
            ..GradeResult::default()
        }
    }

    #[test]
    fn mistakes_come_first_and_filters_walk_their_questions() {
        use Status::*;
        let s = session(5);
        let r = result(&[Correct, Wrong, Unanswered, Correct, Partial]);
        assert_eq!(indices(&s, &r, Filter::Mistakes), vec![1, 2, 4]);
        assert_eq!(indices(&s, &r, Filter::Right), vec![0, 3]);
        let mut state = ReviewState::default();
        assert_eq!(state.current(&s, &r), Some(1));
        state.apply(ReviewAction::Understood, &s, &r);
        assert_eq!(state.current(&s, &r), Some(2));
        assert!(state.understood.contains(&1));
        state.apply(ReviewAction::Next, &s, &r);
        state.apply(ReviewAction::Next, &s, &r);
        assert_eq!(state.current(&s, &r), Some(4), "stops at the last");
        // A right answer clicked on the strip opens under "All".
        state.apply(ReviewAction::Go(3), &s, &r);
        assert_eq!(
            (state.filter, state.current(&s, &r)),
            (Filter::All, Some(3))
        );
        state.apply(ReviewAction::Filter(Filter::Right), &s, &r);
        assert_eq!(state.current(&s, &r), Some(0));
        let none = result(&[Correct; 5]);
        let state = ReviewState::default();
        assert_eq!(state.current(&s, &none), None, "no mistake to show");
    }

    #[test]
    fn words_and_paces() {
        let t = Lang::Fr.texts();
        assert_eq!(appreciation(16.0, t), "Solide");
        assert_eq!(appreciation(12.9, t), "Des bases à consolider");
        assert_eq!(appreciation(5.9, t), "À reprendre depuis le début");
        assert_eq!(pace(5, 30), Some(Pace::Quick));
        assert_eq!(pace(10, 30), None);
        assert_eq!(pace(61, 30), Some(Pace::Long));
        assert_eq!(pace(0, 30), None, "never visited");
    }

    #[test]
    fn weak_themes_need_three_questions_and_come_weakest_first() {
        let mut paper = Paper::new();
        for (id, course) in [("a", "Ch. 1"), ("b", ""), ("c", "Ch. 3")] {
            paper.themes.push(mcq_model::Theme {
                id: id.into(),
                title: id.to_uppercase(),
                course_ref: course.into(),
                ..mcq_model::Theme::default()
            });
        }
        let theme = |id: &str, total, credit| ThemeResult {
            theme_id: id.into(),
            total,
            credit,
            ..ThemeResult::default()
        };
        let r = GradeResult {
            themes: vec![theme("a", 4, 2.0), theme("b", 2, 0.0), theme("c", 3, 0.0)],
            ..GradeResult::default()
        };
        let weak = weak_themes(&paper, &r);
        let titles: Vec<&str> = weak.iter().map(|w| w.title.as_str()).collect();
        assert_eq!(
            titles,
            vec!["C"],
            "a to-relearn theme hides the fragile ones"
        );
        assert_eq!(weak[0].course_ref, "Ch. 3");

        let r = GradeResult {
            themes: vec![theme("a", 4, 1.0), theme("c", 3, 0.0), theme("b", 4, 1.0)],
            ..GradeResult::default()
        };
        let titles: Vec<String> = weak_themes(&paper, &r)
            .into_iter()
            .map(|w| w.title)
            .collect();
        assert_eq!(titles, vec!["C", "A", "B"], "every to-relearn theme");
    }

    #[test]
    fn without_a_theme_to_relearn_only_the_weakest_fragile_ones_come_first() {
        let mut paper = Paper::new();
        for (id, course) in [("a", "Ch. 1"), ("b", "Ch. 2"), ("c", "Ch. 3")] {
            paper.themes.push(mcq_model::Theme {
                id: id.into(),
                title: id.to_uppercase(),
                course_ref: course.into(),
                ..mcq_model::Theme::default()
            });
        }
        let theme = |id: &str, total, credit| ThemeResult {
            theme_id: id.into(),
            total,
            credit,
            ..ThemeResult::default()
        };
        // 67 %, 60 %, 67 %: all fragile, only the weakest is named.
        let r = GradeResult {
            themes: vec![theme("a", 3, 2.0), theme("b", 5, 3.0), theme("c", 3, 2.0)],
            ..GradeResult::default()
        };
        let weak = weak_themes(&paper, &r);
        assert_eq!(weak.len(), 1);
        assert_eq!(weak[0].title, "B");
        assert_eq!(weak[0].course_ref, "Ch. 2");
        // A tie keeps both.
        let r = GradeResult {
            themes: vec![theme("a", 3, 2.0), theme("b", 4, 3.0), theme("c", 3, 2.0)],
            ..GradeResult::default()
        };
        let titles: Vec<String> = weak_themes(&paper, &r)
            .into_iter()
            .map(|w| w.title)
            .collect();
        assert_eq!(titles, vec!["A", "C"]);
    }
}
