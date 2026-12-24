//! ROLE:    what a class's copies say: every student's grade, how each question and each
//!          distractor behaved, which themes to reteach, the reliability of the paper, and the
//!          copies worth a look, as findings a teacher can act on.
//! OWNER:   pure functions; the caller provides the answer key and the opened copies.
//! INVARIANTS: no I/O, no clock, no randomness; the same copies give the same report; indices
//!             need `MIN_COPIES_FOR_ITEMS` copies, and below `SMALL_COHORT` they are trends.
//!
//! Thresholds follow the earlier tool, used in class; KR-20, the point-biserial, identical copies
//! and focus losses are additions.

pub mod csv;
pub mod decision;
pub mod lesson;
pub mod sheet;
pub mod stats;
pub mod synth;
pub mod text;
pub mod timeline;

use mcq_grade::{GradeResult, Mastery, Status};
use mcq_model::{Answer, LogKind, Paper, Submission, TimeExtension};

pub use decision::{Adjustment, Decision};
pub use stats::{Bin, Summary};

/// Share of students in the upper and lower groups (Kelley's 27 %), rounded down.
pub const GROUP_FRACTION: f64 = 0.27;
/// Below this many copies, indices are trends to confirm, never verdicts.
pub const SMALL_COHORT: usize = 30;
/// Below this many copies, discrimination, reliability and dead distractors are not computed.
pub const MIN_COPIES_FOR_ITEMS: usize = 8;
/// A question succeeded by at least this share of the class teaches nothing new about it.
pub const TOO_EASY: f64 = 0.95;
/// A question succeeded by this share or less is to be read again.
pub const TOO_HARD: f64 = 0.15;
/// Discrimination under this value separates strong and weak students poorly.
pub const WEAK_DISCRIMINATION: f64 = 0.1;
/// A distractor that separates strong from weak students by at least this much, and better than
/// the key, is probably the right answer: the key is in doubt.
pub const RIVAL_DISCRIMINATION: f64 = 0.2;
/// A key is doubted on the word of this many of the best students at least: in a small class, one
/// or two of them slipping proves nothing, and a false alarm costs the teacher's trust.
pub const DOUBT_STUDENTS: usize = 3;
/// A wrong option ticked by at least this share of the class reveals a shared confusion, as does
/// a right option of a multiple-answer question that this share of the class left unticked...
pub const TRAP_RATE: f64 = 0.25;
/// ...when chance would explain it less often than this: were the wrong answers spread evenly
/// over the distractors (a hard question spreads its mistakes, one misleading idea gathers
/// them), or, on a true or false question, were the class tossing a coin. Below `SMALL_COHORT`
/// copies, a confusion chance cannot yet rule out is still shown, as one to confirm.
pub const TRAP_CHANCE: f64 = 0.01;
/// Marks are counted in bars of this many points out of 20.
pub const HISTOGRAM_WIDTH: f64 = 2.0;
/// A theme whose mean rate is under this value is to be taught again...
pub const RETEACH_RATE: f64 = 0.5;
/// ...as is a theme that at least this share of the class has to relearn.
pub const RETEACH_SHARE: f64 = 0.4;
/// Below this many questions a theme rate says little.
pub const MIN_THEME_QUESTIONS: usize = 3;
/// Leaving the exam window this many times is reported...
pub const FOCUS_LOSSES: u32 = 3;
/// ...as is a single exit once the time away reaches this share of the copy's time: four exits
/// and ten minutes away out of sixteen say more than five exits of a few seconds.
pub const AWAY_SHARE: f64 = 0.1;
/// Two copies sharing at least this many identical wrong answers are reported.
pub const SHARED_WRONG: usize = 4;
/// A copy handed in under this share of the estimated time...
pub const FAST_SHARE: f64 = 0.1;
/// ...with at least this success rate is reported.
pub const FAST_SUCCESS: f32 = 0.7;
/// A copy handed in under this share of the estimated time is reported, whatever its success,
/// unless it is already `Fast`.
pub const HURRIED_SHARE: f64 = 0.25;

/// A copy opened by the teacher, with the id that tells it apart from the others.
#[derive(Debug, Clone, PartialEq)]
pub struct Copy {
    pub submission: Submission,
    pub copy_id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StudentResult {
    pub name: String,
    pub copy_id: String,
    pub grade: GradeResult,
    /// Over 20.
    pub mark: f32,
    pub elapsed_seconds: u32,
    pub focus_losses: u32,
    pub seconds_away: u32,
    /// Declared by the student, for the teacher to check.
    pub extension: TimeExtension,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OptionStats {
    pub id: String,
    pub is_correct: bool,
    /// Students who ticked it.
    pub picked: u32,
    /// Share of the answers (blanks aside) that ticked it, as the earlier tool's spreadsheets
    /// gave it.
    pub rate: f64,
    /// Share of the copies that met the question (blanks included) that ticked it: the one
    /// denominator of the screens, the same as the question's success.
    pub class_rate: f64,
    /// Share of the upper and lower groups who ticked it.
    pub upper_rate: f64,
    pub lower_rate: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QuestionStats {
    pub id: String,
    pub theme_id: String,
    /// Copies in which the question appears.
    pub asked: u32,
    pub blank: u32,
    /// Copies with the full credit, and with some credit but not all.
    pub right: u32,
    pub partial: u32,
    /// Mean credit, from 0 to 1: the share of the class who got it.
    pub facility: f64,
    /// Students in the upper group, and as many in the lower.
    pub group: usize,
    /// Upper group facility minus lower group facility, from -1 to 1.
    pub discrimination: Option<f64>,
    /// Correlation between the question and the rest of the paper.
    pub point_biserial: Option<f64>,
    /// Over the copies that spent time on it.
    pub mean_seconds: f64,
    /// Copies that reported the question as unclear or flawed.
    pub reported: u32,
    /// The names on those copies, in name order.
    pub reporters: Vec<String>,
    pub options: Vec<OptionStats>,
}

impl QuestionStats {
    /// Share of the copies that left it blank.
    pub fn blank_rate(&self) -> f64 {
        share(self.blank, self.asked as usize)
    }

    /// Share of the copies with some credit but not all.
    pub fn partial_rate(&self) -> f64 {
        share(self.partial, self.asked as usize)
    }

    /// Copies that ticked something and earned nothing.
    pub fn wrong(&self) -> u32 {
        self.asked
            .saturating_sub(self.right + self.partial + self.blank)
    }

    /// Right, partly right, wrong and blank, in whole percents of the copies that met the
    /// question, adding up to exactly 100 (largest remainders): the table and the question's
    /// page say the same figures. All zero without a copy.
    pub fn outcome_percents(&self) -> [u32; 4] {
        whole_percents([self.right, self.partial, self.wrong(), self.blank])
    }

    /// The wrong option ticked by the most copies, if any was.
    pub fn top_wrong(&self) -> Option<&OptionStats> {
        self.options
            .iter()
            .filter(|o| !o.is_correct && o.picked > 0)
            .max_by(|a, b| a.picked.cmp(&b.picked).then(b.id.cmp(&a.id)))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThemeStats {
    pub id: String,
    pub title: String,
    pub course_ref: String,
    /// Questions of the paper in the theme.
    pub questions: usize,
    /// Mean of the students' rates on the theme, from 0 to 1.
    pub mean_rate: f64,
    pub acquired: u32,
    pub fragile: u32,
    pub to_relearn: u32,
}

impl ThemeStats {
    pub fn assessed(&self) -> u32 {
        self.acquired + self.fragile + self.to_relearn
    }

    /// Enough questions for its rate to mean something.
    pub fn is_diagnostic(&self) -> bool {
        self.questions >= MIN_THEME_QUESTIONS
    }

    /// Fragile students are left out on purpose: counting them flags every theme of a class
    /// around 12/20.
    pub fn needs_reteaching(&self) -> bool {
        let n = self.assessed();
        self.is_diagnostic()
            && n > 0
            && (self.mean_rate < RETEACH_RATE
                || f64::from(self.to_relearn) / f64::from(n) >= RETEACH_SHARE)
    }
}

/// Something a teacher can act on, about a question or a theme.
#[derive(Debug, Clone, PartialEq)]
pub enum Finding {
    /// Students reported the question as unclear or flawed. Their own words, so it comes first
    /// among the questions to review, whatever the statistics say, and from a single copy.
    Reported {
        question: String,
        students: u32,
    },
    /// The class did not get the theme. `doubtful` lists its questions whose key is in doubt or
    /// that students reported: check them first, the notion may be fine.
    Reteach {
        theme: String,
        mean_rate: f64,
        doubtful: Vec<String>,
    },
    /// One distractor gathers many answers, most of the wrong ones: a precise confusion to
    /// address in class. `rate` is the share of the class that ticked it. `confirmed` is false
    /// for a small class where chance cannot yet be ruled out: a confusion to confirm.
    Trap {
        question: String,
        option: String,
        rate: f64,
        confirmed: bool,
    },
    /// A right option of a multiple-answer question that many left unticked, far more than the
    /// other right options: a forgotten case, as precise a confusion as a wrong option. `rate` is
    /// the share of the class that answered the question without it.
    Forgotten {
        question: String,
        option: String,
        rate: f64,
    },
    /// The key may be wrong or the question ambiguous: weak students succeed more than strong
    /// ones, or a distractor attracts the strong students (`rival`), as a right answer would.
    KeyDoubt {
        question: String,
        rival: Option<String>,
        discrimination: f64,
    },
    /// Few got it. `blank` is the share of the copies that left it empty, told apart from the
    /// ones that answered and missed it: an empty answer is not a wrong idea.
    TooHard {
        question: String,
        facility: f64,
        blank: f64,
    },
    /// Distractors nobody picked: they do not work as distractors.
    DeadDistractors {
        question: String,
        count: usize,
    },
    TooEasy {
        question: String,
        facility: f64,
    },
    /// Strong and weak students succeed alike: the question measures little.
    WeakDiscrimination {
        question: String,
        discrimination: f64,
    },
}

/// Something about a copy worth a question; never a verdict.
#[derive(Debug, Clone, PartialEq)]
pub enum Anomaly {
    /// The copy answers another package: left out of the analysis.
    OtherPaper { name: String, copy_id: String },
    /// Several copies under one name: all kept.
    SameName { name: String, count: u32 },
    /// The copy answers questions the answer key does not have.
    UnknownQuestions { name: String, count: usize },
    /// Two copies with the same answers, wrong ones included.
    Identical {
        first: String,
        second: String,
        shared_wrong: usize,
    },
    /// Left the exam window `FOCUS_LOSSES` times or more, or for `AWAY_SHARE` of the copy's
    /// time or more.
    LeftWindow {
        name: String,
        times: u32,
        seconds_away: u32,
    },
    /// Past the student's own limit, extension included.
    Overtime { name: String, seconds: u32 },
    /// Extra time declared by the student: not a fault, a point to check against the
    /// teacher's own list of arrangements.
    ExtraTime {
        name: String,
        extension: TimeExtension,
    },
    /// Very good and very quick.
    Fast { name: String, elapsed_seconds: u32 },
    /// Handed in far sooner than the paper takes, whatever the result: answered in a hurry.
    /// `estimated_seconds` is the paper's estimated time, margin included.
    Hurried {
        name: String,
        elapsed_seconds: u32,
        estimated_seconds: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Report {
    /// In name order.
    pub students: Vec<StudentResult>,
    /// In paper order.
    pub questions: Vec<QuestionStats>,
    /// In paper order.
    pub themes: Vec<ThemeStats>,
    /// Themes to reteach (weakest first), shared confusions (most chosen first), then questions
    /// to review (most urgent first).
    pub findings: Vec<Finding>,
    /// What to explain again, the most missed first; doubtful keys before.
    pub lesson: Vec<lesson::Point>,
    pub anomalies: Vec<Anomaly>,
    /// KR-20 (alpha with partial credit), from 0 to 1 for a usable paper.
    pub reliability: Option<f64>,
    pub mean_mark: Option<f64>,
    pub median_mark: Option<f64>,
    pub mean_seconds: Option<f64>,
    /// Fewer than `SMALL_COHORT` copies: indices are trends to confirm.
    pub small_cohort: bool,
    /// At least `MIN_COPIES_FOR_ITEMS` copies: item indices were computed.
    pub items_computed: bool,
    /// The teacher's decisions that took effect, in the order given.
    pub adjustments: Vec<Adjustment>,
}

impl Report {
    /// Count, mean, median, spread, lowest and highest of the marks out of 20.
    pub fn marks(&self) -> Option<Summary> {
        stats::summary(&self.mark_values())
    }

    /// The marks in bars of `HISTOGRAM_WIDTH` points from 0 to 20.
    pub fn histogram(&self) -> Vec<Bin> {
        stats::histogram(&self.mark_values(), HISTOGRAM_WIDTH, 20.0)
    }

    fn mark_values(&self) -> Vec<f64> {
        self.students.iter().map(|s| f64::from(s.mark)).collect()
    }

    /// Copies left out because they answer another package.
    pub fn left_out(&self) -> usize {
        self.anomalies
            .iter()
            .filter(|a| matches!(a, Anomaly::OtherPaper { .. }))
            .count()
    }

    /// Questions that count in the marks.
    pub fn graded_questions(&self) -> usize {
        self.questions
            .iter()
            .filter(|q| !decision::is_neutralized(&self.adjustments, &q.id))
            .count()
    }

    pub fn decision(&self, question: &str) -> Option<&Decision> {
        self.adjustments
            .iter()
            .find(|a| a.question == question)
            .map(|a| &a.decision)
    }
}

/// Analyses the copies of one package against its answer key.
pub fn analyse(paper: &Paper, paper_id: [u8; 16], copies: &[Copy]) -> Report {
    analyse_with(paper, paper_id, copies, &[])
}

/// Analyses the copies once the teacher's decisions are applied to the answer key: a neutralized
/// question still has its statistics but counts in no mark, no total and no finding.
pub fn analyse_with(
    paper: &Paper,
    paper_id: [u8; 16],
    copies: &[Copy],
    adjustments: &[Adjustment],
) -> Report {
    let (key, adjustments) = decision::apply(paper, adjustments);
    let paper = &key;
    let graded: Vec<bool> = paper
        .questions
        .iter()
        .map(|q| !decision::is_neutralized(&adjustments, &q.id))
        .collect();
    let mut report = Report {
        adjustments,
        ..Report::default()
    };
    let mut kept: Vec<&Copy> = Vec::new();
    for copy in copies {
        if copy.submission.paper_id == paper_id {
            kept.push(copy);
        } else {
            report.anomalies.push(Anomaly::OtherPaper {
                name: copy.submission.student_name.clone(),
                copy_id: copy.copy_id.clone(),
            });
        }
    }
    kept.sort_by(|a, b| {
        a.submission
            .student_name
            .to_lowercase()
            .cmp(&b.submission.student_name.to_lowercase())
            .then_with(|| a.copy_id.cmp(&b.copy_id))
    });

    // The ticks each copy is graded on, once options accepted as well are taken into account.
    let ticks = |a: &Answer| -> Vec<String> {
        paper.question(&a.question_id).map_or_else(
            || a.selected.clone(),
            |q| decision::graded_ticks(q, &report.adjustments, &a.selected),
        )
    };
    report.students = kept
        .iter()
        .map(|copy| {
            let s = &copy.submission;
            let answers: Vec<Answer> = s
                .answers
                .iter()
                .filter(|a| !decision::is_neutralized(&report.adjustments, &a.question_id))
                .map(|a| Answer {
                    selected: ticks(a),
                    ..a.clone()
                })
                .collect();
            let grade = mcq_grade::grade(paper, &answers, s.elapsed_seconds, s.extension);
            StudentResult {
                name: s.student_name.clone(),
                copy_id: copy.copy_id.clone(),
                mark: grade.mark(20.0),
                grade,
                elapsed_seconds: s.elapsed_seconds,
                focus_losses: s.focus_losses,
                seconds_away: s.seconds_away,
                extension: s.extension,
            }
        })
        .collect();
    report.small_cohort = report.students.len() < SMALL_COHORT;
    report.items_computed = report.students.len() >= MIN_COPIES_FOR_ITEMS;
    let marks: Vec<f64> = report.students.iter().map(|s| f64::from(s.mark)).collect();
    report.mean_mark = stats::mean(&marks);
    report.median_mark = stats::median(&marks);
    let elapsed: Vec<f64> = report
        .students
        .iter()
        .map(|s| f64::from(s.elapsed_seconds))
        .collect();
    report.mean_seconds = stats::mean(&elapsed);

    // Item scores: credit per student and question, 0 when the question was not asked. A
    // neutralized question has its column, out of the totals and the reliability.
    let credits: Vec<Vec<f64>> = kept
        .iter()
        .map(|copy| {
            paper
                .questions
                .iter()
                .map(|q| {
                    copy.submission
                        .answers
                        .iter()
                        .find(|a| a.question_id == q.id)
                        .map_or(0.0, |a| {
                            f64::from(mcq_grade::score(q, &ticks(a), paper.scoring).1)
                        })
                })
                .collect()
        })
        .collect();
    let graded_only = |row: &Vec<f64>| -> Vec<f64> {
        row.iter()
            .zip(&graded)
            .filter(|(_, g)| **g)
            .map(|(c, _)| *c)
            .collect()
    };
    let totals: Vec<f64> = credits
        .iter()
        .map(|row| graded_only(row).iter().sum())
        .collect();
    let (lower, upper) = stats::extreme_groups(&totals, GROUP_FRACTION);
    if report.items_computed {
        report.reliability = stats::kr20(&credits.iter().map(graded_only).collect::<Vec<_>>());
    }
    for (q, question) in paper.questions.iter().enumerate() {
        report.questions.push(question_stats(
            question,
            (q, graded[q]),
            &kept,
            &credits,
            &totals,
            (&lower, &upper),
            report.items_computed,
        ));
    }

    for theme in &paper.themes {
        let mut stats = ThemeStats {
            id: theme.id.clone(),
            title: theme.title.clone(),
            course_ref: theme.course_ref.clone(),
            questions: paper
                .questions
                .iter()
                .zip(&graded)
                .filter(|(q, g)| **g && q.theme_id == theme.id)
                .count(),
            mean_rate: 0.0,
            acquired: 0,
            fragile: 0,
            to_relearn: 0,
        };
        let mut rates = Vec::new();
        for student in &report.students {
            let Some(result) = student.grade.themes.iter().find(|t| t.theme_id == theme.id) else {
                continue;
            };
            match result.mastery() {
                Mastery::Acquired => stats.acquired += 1,
                Mastery::Fragile => stats.fragile += 1,
                Mastery::ToRelearn => stats.to_relearn += 1,
                Mastery::NotAssessed => continue,
            }
            rates.push(f64::from(result.rate()));
        }
        stats.mean_rate = stats::mean(&rates).unwrap_or(0.0);
        report.themes.push(stats);
    }

    report.findings = findings(&report);
    report.lesson = lesson::lesson(paper, &kept, &credits, &graded, &report.findings);
    report.anomalies.extend(anomalies(paper, &kept, &report));
    report
}

/// A student's mark before and after a decision, out of 20.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkChange {
    pub name: String,
    pub before: f32,
    pub after: f32,
}

/// The marks a decision changed, as they read to a tenth: copies matched by id, the largest
/// change first, then by name.
pub fn mark_changes(before: &Report, after: &Report) -> Vec<MarkChange> {
    let tenth = |mark: f32| (mark * 10.0).round();
    let mut changes: Vec<MarkChange> = after
        .students
        .iter()
        .filter_map(|now| {
            let was = before.students.iter().find(|s| s.copy_id == now.copy_id)?;
            (tenth(was.mark) != tenth(now.mark)).then(|| MarkChange {
                name: now.name.clone(),
                before: was.mark,
                after: now.mark,
            })
        })
        .collect();
    changes.sort_by(|a, b| {
        (b.after - b.before)
            .abs()
            .total_cmp(&(a.after - a.before).abs())
            .then_with(|| a.name.cmp(&b.name))
    });
    changes
}

/// Counts as whole percents of their sum that add up to exactly 100: each gets its floor, then
/// the largest remainders get one more (ties to the first). All zero for an empty sum.
pub fn whole_percents<const N: usize>(counts: [u32; N]) -> [u32; N] {
    let total: u64 = counts.iter().map(|&c| u64::from(c)).sum();
    let mut out = [0_u32; N];
    if total == 0 {
        return out;
    }
    let mut remainders = [(0_u64, 0_usize); N];
    let mut given = 0_u64;
    for (k, &count) in counts.iter().enumerate() {
        let scaled = u64::from(count) * 100;
        out[k] = u32::try_from(scaled / total).unwrap_or(100);
        given += scaled / total;
        remainders[k] = (scaled % total, k);
    }
    remainders.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for &(_, k) in remainders
        .iter()
        .take(usize::try_from(100 - given).unwrap_or(0))
    {
        out[k] += 1;
    }
    out
}

fn share(count: u32, of: usize) -> f64 {
    if of == 0 {
        0.0
    } else {
        f64::from(count) / of as f64
    }
}

fn question_stats(
    question: &mcq_model::Question,
    (q, graded): (usize, bool),
    kept: &[&Copy],
    credits: &[Vec<f64>],
    totals: &[f64],
    (lower, upper): (&[usize], &[usize]),
    items: bool,
) -> QuestionStats {
    let n = question.options.len();
    let (mut asked, mut blank, mut reported) = (0_u32, 0_u32, 0_u32);
    let (mut right, mut partial) = (0_u32, 0_u32);
    let mut reporters = Vec::new();
    let mut seconds = Vec::new();
    let (mut picked, mut upper_picked, mut lower_picked) = (vec![0; n], vec![0; n], vec![0; n]);
    for (k, copy) in kept.iter().enumerate() {
        let Some(answer) = copy
            .submission
            .answers
            .iter()
            .find(|a| a.question_id == question.id)
        else {
            continue;
        };
        asked += 1;
        if answer.reported {
            reported += 1;
            reporters.push(copy.submission.student_name.clone());
        }
        let credit = credits[k][q];
        if credit >= 1.0 {
            right += 1;
        } else if credit > 0.0 {
            partial += 1;
        }
        if answer.seconds_spent > 0 {
            seconds.push(f64::from(answer.seconds_spent));
        }
        if answer.selected.is_empty() {
            blank += 1;
        }
        for (o, option) in question.options.iter().enumerate() {
            if answer.selected.contains(&option.id) {
                picked[o] += 1;
                upper_picked[o] += u32::from(upper.contains(&k));
                lower_picked[o] += u32::from(lower.contains(&k));
            }
        }
    }
    let column: Vec<f64> = credits.iter().map(|row| row[q]).collect();
    let group_facility = |group: &[usize]| {
        if group.is_empty() {
            0.0
        } else {
            group.iter().map(|&i| column[i]).sum::<f64>() / group.len() as f64
        }
    };
    // The rest of the paper: a graded question is part of the total, a neutralized one is not.
    let rest: Vec<f64> = totals
        .iter()
        .zip(&column)
        .map(|(t, c)| if graded { t - c } else { *t })
        .collect();
    let answered = (asked - blank) as usize;
    QuestionStats {
        id: question.id.clone(),
        theme_id: question.theme_id.clone(),
        asked,
        blank,
        right,
        partial,
        facility: if asked == 0 {
            0.0
        } else {
            column.iter().sum::<f64>() / f64::from(asked)
        },
        group: upper.len(),
        discrimination: items.then(|| group_facility(upper) - group_facility(lower)),
        point_biserial: if items {
            stats::correlation(&column, &rest)
        } else {
            None
        },
        mean_seconds: stats::mean(&seconds).unwrap_or(0.0),
        reported,
        reporters,
        options: question
            .options
            .iter()
            .enumerate()
            .map(|(o, option)| OptionStats {
                id: option.id.clone(),
                is_correct: option.is_correct,
                picked: picked[o],
                rate: share(picked[o], answered),
                class_rate: share(picked[o], asked as usize),
                upper_rate: share(upper_picked[o], upper.len()),
                lower_rate: share(lower_picked[o], lower.len()),
            })
            .collect(),
    }
}

fn findings(report: &Report) -> Vec<Finding> {
    let mut traps: Vec<Finding> = Vec::new();
    let mut review: Vec<(u8, Finding)> = Vec::new();
    // A neutralized question is settled: nothing more to say about it.
    for q in report
        .questions
        .iter()
        .filter(|q| q.asked > 0 && !decision::is_neutralized(&report.adjustments, &q.id))
    {
        if q.reported > 0 {
            review.push((
                7,
                Finding::Reported {
                    question: q.id.clone(),
                    students: q.reported,
                },
            ));
        }
        let mut doubt = false;
        if let Some(d) = q.discrimination {
            let students = |share: f64| (share * q.group as f64).round() as usize;
            // A good distractor tempts weak students more than strong ones; one that does the
            // reverse, better than the key, is probably the right answer.
            let rival = q
                .options
                .iter()
                .filter(|o| !o.is_correct)
                .map(|o| (o, o.upper_rate - o.lower_rate))
                .filter(|(_, od)| *od >= RIVAL_DISCRIMINATION && *od > d)
                // The best students do choose it: most of them, not merely more than the others.
                .filter(|(o, _)| o.upper_rate > 0.5 && students(o.upper_rate) >= DOUBT_STUDENTS)
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(o, _)| o);
            let reversed = d < 0.0 && students(-d) >= DOUBT_STUDENTS;
            if reversed || rival.is_some() {
                doubt = true;
                review.push((
                    6,
                    Finding::KeyDoubt {
                        question: q.id.clone(),
                        rival: rival.map(|o| o.id.clone()),
                        discrimination: d,
                    },
                ));
            }
        }
        // A doubtful key makes everything else about the question meaningless.
        if doubt {
            continue;
        }
        if let Some(trap) = trap(q, report.small_cohort) {
            traps.push(trap);
        }
        if let Some(forgotten) = forgotten(q) {
            traps.push(forgotten);
        }
        if q.facility <= TOO_HARD {
            review.push((
                5,
                Finding::TooHard {
                    question: q.id.clone(),
                    facility: q.facility,
                    blank: f64::from(q.blank) / f64::from(q.asked),
                },
            ));
        }
        let dead = q
            .options
            .iter()
            .filter(|o| !o.is_correct && o.picked == 0)
            .count();
        if report.items_computed && dead > 0 {
            review.push((
                4,
                Finding::DeadDistractors {
                    question: q.id.clone(),
                    count: dead,
                },
            ));
        }
        if q.facility >= TOO_EASY {
            review.push((
                3,
                Finding::TooEasy {
                    question: q.id.clone(),
                    facility: q.facility,
                },
            ));
        } else if let Some(d) = q
            .discrimination
            .filter(|d| (0.0..WEAK_DISCRIMINATION).contains(d))
        {
            review.push((
                2,
                Finding::WeakDiscrimination {
                    question: q.id.clone(),
                    discrimination: d,
                },
            ));
        }
    }
    // Confirmed confusions first, then the most chosen.
    let weight = |f: &Finding| match f {
        Finding::Trap {
            rate, confirmed, ..
        } => (*confirmed, *rate),
        Finding::Forgotten { rate, .. } => (true, *rate),
        _ => (false, 0.0),
    };
    traps.sort_by(|a, b| {
        let ((ca, ra), (cb, rb)) = (weight(a), weight(b));
        cb.cmp(&ca).then(rb.total_cmp(&ra))
    });
    // Stable: same priority keeps paper order; the most reported questions come first.
    review.sort_by_key(|(priority, f)| {
        let students = match f {
            Finding::Reported { students, .. } => *students,
            _ => 0,
        };
        std::cmp::Reverse((*priority, students))
    });

    let mut reteach: Vec<&ThemeStats> = report
        .themes
        .iter()
        .filter(|t| t.needs_reteaching())
        .collect();
    reteach.sort_by(|a, b| a.mean_rate.total_cmp(&b.mean_rate));
    let mut all: Vec<Finding> = reteach
        .into_iter()
        .map(|t| Finding::Reteach {
            theme: t.id.clone(),
            mean_rate: t.mean_rate,
            doubtful: report
                .questions
                .iter()
                .filter(|q| q.theme_id == t.id)
                .filter(|q| {
                    review.iter().any(|(_, f)| {
                        matches!(f, Finding::KeyDoubt { question, .. }
                            | Finding::Reported { question, .. } if *question == q.id)
                    })
                })
                .map(|q| q.id.clone())
                .collect(),
        })
        .collect();
    all.extend(traps);
    all.extend(review.into_iter().map(|(_, f)| f));
    all
}

/// The wrong option of a question that gathers the class's mistakes, if one does.
///
/// With several distractors, the option must hold at least `TRAP_RATE` of the class and more
/// than its even share of the wrong answers; chance rules it out when that many wrong answers on
/// one option would happen less than `TRAP_CHANCE` of the time were they spread evenly. On a true
/// or false question, the wrong option must beat the right one: a class that believes the false
/// statement, which chance rules out against a coin toss. A small class shows a confusion chance
/// cannot rule out yet, as one to confirm; a larger one only shows the confirmed ones.
fn trap(q: &QuestionStats, small_cohort: bool) -> Option<Finding> {
    let distractors = q.options.iter().filter(|o| !o.is_correct).count();
    let wrong_picks: u32 = q
        .options
        .iter()
        .filter(|o| !o.is_correct)
        .map(|o| o.picked)
        .sum();
    let right_picks: u32 = q
        .options
        .iter()
        .filter(|o| o.is_correct)
        .map(|o| o.picked)
        .sum();
    let answered = q.asked - q.blank;
    let two_options = q.options.len() == 2 && distractors == 1;
    q.options
        .iter()
        .filter(|o| !o.is_correct && o.class_rate >= TRAP_RATE)
        .filter_map(|o| {
            let confirmed = if distractors >= 2 {
                if o.picked as usize * distractors <= wrong_picks as usize {
                    return None;
                }
                stats::binomial_tail(wrong_picks, o.picked, 1.0 / distractors as f64) < TRAP_CHANCE
            } else if two_options {
                if o.picked <= right_picks {
                    return None;
                }
                stats::binomial_tail(answered, o.picked, 0.5) < TRAP_CHANCE
            } else {
                return None;
            };
            (confirmed || small_cohort).then_some((o, confirmed))
        })
        .max_by(|a, b| a.0.class_rate.total_cmp(&b.0.class_rate))
        .map(|(o, confirmed)| Finding::Trap {
            question: q.id.clone(),
            option: o.id.clone(),
            rate: o.class_rate,
            confirmed,
        })
}

/// The right option of a multiple-answer question that the class forgets, if one stands out:
/// left unticked by at least `TRAP_RATE` of the class that answered, and by more copies than
/// the other right options on average (a question whose right options are all missed alike is
/// hard, not misleading on one case).
fn forgotten(q: &QuestionStats) -> Option<Finding> {
    let right: Vec<&OptionStats> = q.options.iter().filter(|o| o.is_correct).collect();
    if right.len() < 2 || q.asked == 0 {
        return None;
    }
    let answered = q.asked - q.blank;
    let missed = |o: &OptionStats| answered.saturating_sub(o.picked);
    right
        .iter()
        .filter(|o| share(missed(o), q.asked as usize) >= TRAP_RATE)
        .filter(|o| {
            let others: Vec<f64> = right
                .iter()
                .filter(|x| x.id != o.id)
                .map(|x| f64::from(missed(x)))
                .collect();
            f64::from(missed(o)) > stats::mean(&others).unwrap_or(0.0)
        })
        .max_by_key(|o| missed(o))
        .map(|o| Finding::Forgotten {
            question: q.id.clone(),
            option: o.id.clone(),
            rate: share(missed(o), q.asked as usize),
        })
}

fn anomalies(paper: &Paper, kept: &[&Copy], report: &Report) -> Vec<Anomaly> {
    let mut out = Vec::new();
    let key = name_key;
    let mut reported: Vec<String> = Vec::new();
    for copy in kept {
        let name = key(&copy.submission.student_name);
        let count = kept
            .iter()
            .filter(|c| key(&c.submission.student_name) == name)
            .count() as u32;
        if count > 1 && !reported.contains(&name) {
            reported.push(name);
            out.push(Anomaly::SameName {
                name: copy.submission.student_name.clone(),
                count,
            });
        }
    }

    for copy in kept {
        let unknown = copy
            .submission
            .answers
            .iter()
            .filter(|a| paper.question(&a.question_id).is_none())
            .count();
        if unknown > 0 {
            out.push(Anomaly::UnknownQuestions {
                name: copy.submission.student_name.clone(),
                count: unknown,
            });
        }
    }

    for (i, a) in kept.iter().enumerate() {
        for b in &kept[i + 1..] {
            if let Some(shared_wrong) = identical(paper, &a.submission, &b.submission) {
                out.push(Anomaly::Identical {
                    first: a.submission.student_name.clone(),
                    second: b.submission.student_name.clone(),
                    shared_wrong,
                });
            }
        }
    }

    let limit = paper.duration_minutes * 60;
    let estimated = paper.estimated_seconds_with_margin();
    let budget = f64::from(estimated);
    for (copy, student) in kept.iter().zip(&report.students) {
        let s = &copy.submission;
        let left = s
            .log
            .iter()
            .filter(|e| e.kind == LogKind::FocusLost)
            .count() as u32;
        let times = s.focus_losses.max(left);
        let seconds_away = s
            .seconds_away
            .max(timeline::timeline(paper, s).away_seconds);
        let long_away = s.elapsed_seconds > 0
            && f64::from(seconds_away) >= f64::from(s.elapsed_seconds) * AWAY_SHARE;
        if times >= FOCUS_LOSSES || (times > 0 && long_away) {
            out.push(Anomaly::LeftWindow {
                name: s.student_name.clone(),
                times,
                seconds_away,
            });
        }
        if s.extension != TimeExtension::None {
            out.push(Anomaly::ExtraTime {
                name: s.student_name.clone(),
                extension: s.extension,
            });
        }
        let limit = s.extension.apply(limit);
        if limit > 0 && s.elapsed_seconds > limit {
            out.push(Anomaly::Overtime {
                name: s.student_name.clone(),
                seconds: s.elapsed_seconds - limit,
            });
        }
        if f64::from(s.elapsed_seconds) < budget * FAST_SHARE
            && student.grade.success_rate() >= FAST_SUCCESS
        {
            out.push(Anomaly::Fast {
                name: s.student_name.clone(),
                elapsed_seconds: s.elapsed_seconds,
            });
        } else if f64::from(s.elapsed_seconds) < budget * HURRIED_SHARE {
            out.push(Anomaly::Hurried {
                name: s.student_name.clone(),
                elapsed_seconds: s.elapsed_seconds,
                estimated_seconds: estimated,
            });
        }
    }
    out
}

/// One student under several spellings of spaces and case.
fn name_key(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// True when both are one student's attempt, sent twice or caught at two moments: the same paper,
/// the same name, and one log going on from the other. Two students of one name differ from
/// their first answers on; a copy with nothing in its log only goes with one that says the same.
pub fn same_attempt(a: &Submission, b: &Submission) -> bool {
    let writing = |s: &Submission| {
        let end = s.log.iter().position(|e| e.kind == LogKind::Submit);
        end.unwrap_or(s.log.len())
    };
    let shared = writing(a).min(writing(b));
    a.paper_id == b.paper_id
        && name_key(&a.student_name) == name_key(&b.student_name)
        && a.log[..shared] == b.log[..shared]
        && (shared > 0 || a.answers == b.answers)
}

/// The number of identical wrong answers when two copies answer every question alike.
fn identical(paper: &Paper, a: &Submission, b: &Submission) -> Option<usize> {
    let mut shared_wrong = 0;
    for question in &paper.questions {
        let pick = |s: &Submission| {
            let mut selected = s
                .answers
                .iter()
                .find(|x| x.question_id == question.id)
                .map(|x| x.selected.clone())
                .unwrap_or_default();
            selected.sort();
            selected
        };
        let (x, y) = (pick(a), pick(b));
        if x != y {
            return None;
        }
        if !x.is_empty() && mcq_grade::score(question, &x, paper.scoring).0 != Status::Correct {
            shared_wrong += 1;
        }
    }
    (shared_wrong >= SHARED_WRONG).then_some(shared_wrong)
}
