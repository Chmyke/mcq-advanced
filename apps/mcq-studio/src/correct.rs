//! The Correct space: the package and the copies go in, the class's diagnosis comes out, in the
//! order a teacher acts on it: a doubtful key to settle, what to explain again tomorrow, the
//! marks, the copies to look at, then the themes and every question folded; one page per question
//! to settle its key, revision sheets to print and spreadsheets to export.

use std::rc::Rc;

use dioxus::prelude::*;
use mcq_analysis::lesson::{self, Cause, LESSON_POINTS, Point};
use mcq_analysis::sheet::RevisionSheet;
use mcq_analysis::text::readable;
use mcq_analysis::timeline::{Change, Event, Step, Timeline};
use mcq_analysis::{
    Adjustment, Anomaly, Decision, Finding, MIN_THEME_QUESTIONS, RETEACH_RATE, RETEACH_SHARE,
    Report, csv, decision,
};
use mcq_crypto::Identity;
use mcq_grade::{ACQUIRED_RATE, FRAGILE_RATE, Mastery, Status};
use mcq_math::Formulas;
use mcq_model::{Block, Paper, Question, TimeExtension};
use mcq_player::icon::{Glyph, Icon, IconButton, IconMenu};
use mcq_player::texts::Lang as PaperLang;
use mcq_player::{b64, markdown, render};

use crate::correction::{Correction, Effect, KeptPaper, Refusal};
use crate::identity::IdentityCard;
use crate::platform;
use crate::preview;
use crate::publish::Done;
use crate::state::{Space, Studio};
use crate::texts::{CorrectTexts, Lang, Texts, fill, texts};

fn pct(value: f64) -> String {
    format!("{:.0}", value * 100.0)
}

fn decimal(value: f64, digits: usize, lang: Lang) -> String {
    let text = format!("{value:.digits$}");
    if lang == Lang::Fr {
        text.replace('.', ",")
    } else {
        text
    }
}

/// A duration in words: `45 s` under a minute, `4 min 05 s` past it, never `04:05`, which reads
/// as a time of day.
fn minutes(seconds: u32) -> String {
    mcq_engine::format_duration(seconds)
}

/// The start of a question's statement as readable text, formulas written as by hand.
fn statement_start(paper: &Paper, id: &str, max_chars: usize) -> String {
    let text = paper
        .question(id)
        .map(|q| readable(&q.statement_text()))
        .unwrap_or_default();
    if text.chars().count() <= max_chars {
        text
    } else {
        let cut: String = text.chars().take(max_chars).collect();
        format!("{}…", cut.trim_end())
    }
}

/// A question as the teacher knows it: its number in the paper and the start of its statement,
/// never its technical id.
fn question_name(paper: &Paper, id: &str, lang: Lang) -> String {
    let Some(n) = paper.questions.iter().position(|q| q.id == id) else {
        return id.to_string();
    };
    let start = statement_start(paper, id, 45);
    match (start.is_empty(), lang) {
        (true, _) => format!("Q{}", n + 1),
        (false, Lang::Fr) => format!("Q{} « {start} »", n + 1),
        (false, Lang::En) => format!("Q{} “{start}”", n + 1),
    }
}

fn option_text(paper: &Paper, question: &str, option: &str) -> String {
    paper
        .question(question)
        .and_then(|q| q.option(option))
        .map(|o| o.text.clone())
        .unwrap_or_else(|| option.to_string())
}

/// The formulas of every option of the paper, for the sentences that quote them.
fn option_formulas(paper: &Paper) -> Formulas {
    let texts: Vec<&str> = paper
        .questions
        .iter()
        .flat_map(|q| q.options.iter().map(|o| o.text.as_str()))
        .collect();
    preview::formulas(&texts)
}

/// A question's statement as the student saw it, its media aside.
fn statement_view(question: &Question, formulas: &Formulas) -> Element {
    let tokens = preview::tokens(question);
    let mut code_index = 0;
    let blocks: Vec<Element> = question
        .body
        .iter()
        .filter_map(|block| match block {
            Block::Text(text) => {
                let html = markdown::block(text, formulas);
                Some(rsx! { div { class: "prose", dangerous_inner_html: "{html}" } })
            }
            Block::Code(code) => {
                let tok = tokens.get(code_index);
                code_index += 1;
                Some(render::code_block(code, tok))
            }
            Block::Media(_) => None,
        })
        .collect();
    rsx! { for (k, element) in blocks.into_iter().enumerate() { div { key: "{k}", {element} } } }
}

/// An option as the student saw it: inline Markdown, code and formulas, as safe HTML.
fn quoted(paper: &Paper, formulas: &Formulas, question: &str, option: &str) -> String {
    markdown::inline(&option_text(paper, question, option), formulas)
}

/// A piece of a report sentence: words as text, or a quoted option already rendered.
#[derive(Debug, Clone, PartialEq)]
enum Piece {
    Text(String),
    Html(String),
}

/// A report sentence that quotes options.
type Sentence = Vec<Piece>;

/// `fill` for sentences: `values` go in as text, `quotes` as rendered HTML.
fn fill_quoted(template: &str, values: &[(&str, String)], quotes: &[(&str, String)]) -> Sentence {
    let mut pieces = vec![Piece::Text(template.to_string())];
    for (name, html) in quotes {
        let mark = format!("{{{name}}}");
        pieces = pieces
            .into_iter()
            .flat_map(|piece| match piece {
                Piece::Text(text) => {
                    let mut out = Vec::new();
                    for (k, part) in text.split(&mark).enumerate() {
                        if k > 0 {
                            out.push(Piece::Html(html.clone()));
                        }
                        out.push(Piece::Text(part.to_string()));
                    }
                    out
                }
                html => vec![html],
            })
            .collect();
    }
    pieces
        .into_iter()
        .filter_map(|piece| match piece {
            Piece::Text(text) if text.is_empty() => None,
            Piece::Text(text) => Some(Piece::Text(fill(&text, values))),
            html => Some(html),
        })
        .collect()
}

fn sentence_view(sentence: Sentence) -> Element {
    rsx! {
        for (k, piece) in sentence.into_iter().enumerate() {
            match piece {
                Piece::Text(text) => rsx! { "{text}" },
                Piece::Html(html) => rsx! { span { key: "{k}", class: "quoted", dangerous_inner_html: "{html}" } },
            }
        }
    }
}

fn theme_title(paper: &Paper, id: &str) -> String {
    paper
        .theme(id)
        .map_or_else(|| id.to_string(), |t| t.title.clone())
}

/// The colour of a rate by the mastery thresholds: acquired, fragile, to relearn.
fn rate_class(rate: f64) -> &'static str {
    if rate >= f64::from(ACQUIRED_RATE) {
        "ok"
    } else if rate >= f64::from(FRAGILE_RATE) {
        "part"
    } else {
        "ko"
    }
}

/// D in words, from reversed to good, with its colour.
fn d_level(d: f64) -> (usize, &'static str) {
    if d < 0.0 {
        (0, "ko")
    } else if d < mcq_analysis::WEAK_DISCRIMINATION {
        (1, "part")
    } else if d < 0.3 {
        (2, "")
    } else {
        (3, "ok")
    }
}

/// A mark's colour: under 8 and under 10 stand out, 14 and more reads as good.
pub fn mark_class(mark: f32) -> &'static str {
    if mark < 8.0 {
        "ko"
    } else if mark < 10.0 {
        "part"
    } else if mark >= 14.0 {
        "ok"
    } else {
        ""
    }
}

/// How a table is sorted: a column, ascending or descending.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sort {
    pub column: usize,
    pub descending: bool,
}

impl Sort {
    /// A click on a column: by it, ascending; on the same column again, the other way.
    pub fn toggle(self, column: usize) -> Self {
        if self.column == column {
            Self {
                column,
                descending: !self.descending,
            }
        } else {
            Self {
                column,
                descending: false,
            }
        }
    }
}

/// What the report view shows besides the report: how its tables are sorted, and what each
/// decision changed.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ViewState {
    pub marks: Sort,
    pub questions: Sort,
    /// What each decision changed: the class mean before it, and the marks it moved.
    pub before: Vec<Effect>,
}

/// One student's line in the marks table.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkRow {
    pub name: String,
    pub copy_id: String,
    pub mark: f32,
    pub correct: u32,
    pub partial: u32,
    pub wrong: u32,
    pub blank: u32,
    pub seconds: u32,
    /// The student's own limit, extra time included; 0 without one.
    pub limit: u32,
    /// Extra time declared: an arrangement to know of, not a fault.
    pub extension: TimeExtension,
    /// Why the copy is listed among those to look at closely; empty when it is not.
    pub concerns: Vec<Anomaly>,
}

/// Extra time declared is information about a copy, not something wrong with it.
pub fn is_concern(anomaly: &Anomaly) -> bool {
    !matches!(anomaly, Anomaly::ExtraTime { .. })
}

fn names_in(anomaly: &Anomaly) -> Vec<&str> {
    match anomaly {
        Anomaly::OtherPaper { .. } => Vec::new(),
        Anomaly::Identical { first, second, .. } => vec![first, second],
        Anomaly::SameName { name, .. }
        | Anomaly::UnknownQuestions { name, .. }
        | Anomaly::LeftWindow { name, .. }
        | Anomaly::Overtime { name, .. }
        | Anomaly::ExtraTime { name, .. }
        | Anomaly::Fast { name, .. }
        | Anomaly::Hurried { name, .. } => vec![name],
    }
}

/// The marks table, in name order.
pub fn mark_rows(report: &Report) -> Vec<MarkRow> {
    report
        .students
        .iter()
        .map(|s| MarkRow {
            name: s.name.clone(),
            copy_id: s.copy_id.clone(),
            mark: s.mark,
            correct: s.grade.correct,
            partial: s.grade.partial,
            wrong: s.grade.wrong,
            blank: s.grade.unanswered,
            seconds: s.elapsed_seconds,
            limit: s.grade.time_limit_seconds,
            extension: s.extension,
            concerns: report
                .anomalies
                .iter()
                .filter(|a| is_concern(a) && names_in(a).contains(&s.name.as_str()))
                .cloned()
                .collect(),
        })
        .collect()
}

/// Sorts the marks by a column of the table (name, mark, correct, partly, wrong, blank, time);
/// equal values stay in name order.
pub fn sort_marks(rows: &mut [MarkRow], sort: Sort) {
    rows.sort_by(|a, b| {
        let order = match sort.column {
            1 => a.mark.total_cmp(&b.mark),
            2 => a.correct.cmp(&b.correct),
            3 => a.partial.cmp(&b.partial),
            4 => a.wrong.cmp(&b.wrong),
            5 => a.blank.cmp(&b.blank),
            6 => a.seconds.cmp(&b.seconds),
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        };
        let order = if sort.descending {
            order.reverse()
        } else {
            order
        };
        order.then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

/// One question's line in the questions table; every share is out of all the copies.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestionRow {
    /// 1-based, in the paper's order.
    pub number: usize,
    pub id: String,
    pub statement: String,
    /// Right, partly right, wrong and blank, in whole percents adding up to 100: the figures
    /// of the question's page.
    pub shares: [u32; 4],
    /// The wrong option ticked most, with its share.
    pub top_wrong: Option<(String, f64)>,
    pub discrimination: Option<f64>,
    pub reported: u32,
    pub neutralized: bool,
}

/// The questions table, in the paper's order.
pub fn question_rows(report: &Report, paper: &Paper) -> Vec<QuestionRow> {
    report
        .questions
        .iter()
        .enumerate()
        .filter(|(_, q)| q.asked > 0)
        .map(|(k, q)| QuestionRow {
            number: k + 1,
            id: q.id.clone(),
            statement: statement_start(paper, &q.id, 70),
            shares: q.outcome_percents(),
            top_wrong: q.top_wrong().map(|o| (o.id.clone(), o.class_rate)),
            discrimination: q.discrimination,
            reported: q.reported,
            neutralized: report.decision(&q.id) == Some(&Decision::Neutralize),
        })
        .collect()
}

/// Sorts the questions by a column (number, statement, right, partly, wrong, blank, wrong answer
/// chosen most, D, reports); a D not computed goes last; equal values stay in paper order.
pub fn sort_questions(rows: &mut [QuestionRow], sort: Sort) {
    rows.sort_by(|a, b| {
        let order = match sort.column {
            1 => a.statement.to_lowercase().cmp(&b.statement.to_lowercase()),
            k @ 2..=5 => a.shares[k - 2].cmp(&b.shares[k - 2]),
            6 => {
                let share = |r: &QuestionRow| r.top_wrong.as_ref().map_or(0.0, |(_, s)| *s);
                share(a).total_cmp(&share(b))
            }
            7 => match (a.discrimination, b.discrimination) {
                (Some(x), Some(y)) => x.total_cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            },
            8 => a.reported.cmp(&b.reported),
            _ => a.number.cmp(&b.number),
        };
        let missing_d =
            sort.column == 7 && (a.discrimination.is_none() || b.discrimination.is_none());
        let order = if sort.descending && !missing_d {
            order.reverse()
        } else {
            order
        };
        order.then(a.number.cmp(&b.number))
    });
}

/// The findings as sentences, by section; each about a question carries its id, for its page.
struct Lines {
    /// Each theme to reteach, with the doubtful keys to check first.
    reteach: Vec<(String, Option<String>)>,
    traps: Vec<(Sentence, String)>,
    /// A line that gives D comes with what D means.
    review: Vec<(Sentence, String, Option<&'static str>)>,
}

/// The names of the candidates who reported a question, as a list.
fn reporters(report: &Report, question: &str) -> String {
    report
        .questions
        .iter()
        .find(|q| q.id == question)
        .map(|q| q.reporters.join(", "))
        .unwrap_or_default()
}

/// One sentence per finding of a kind, in the report's order.
fn finding_lines(report: &Report, paper: &Paper, c: &'static CorrectTexts, lang: Lang) -> Lines {
    let d = |v: f64| decimal(v, 2, lang);
    let qname = |id: &str| question_name(paper, id, lang);
    let formulas = option_formulas(paper);
    let text = |line: String| vec![Piece::Text(line)];
    let copies = report.students.len().to_string();
    let (mut reteach, mut traps, mut review) = (Vec::new(), Vec::new(), Vec::new());
    for finding in &report.findings {
        match finding {
            Finding::Reteach {
                theme,
                mean_rate,
                doubtful,
            } => {
                let stats = report.themes.iter().find(|t| t.id == *theme);
                let mut line = fill(
                    c.reteach,
                    &[
                        ("theme", theme_title(paper, theme)),
                        ("rate", pct(*mean_rate)),
                        ("relearn", stats.map_or(0, |t| t.to_relearn).to_string()),
                        ("total", stats.map_or(0, |t| t.assessed()).to_string()),
                    ],
                );
                if let Some(course) = stats
                    .map(|t| t.course_ref.clone())
                    .filter(|r| !r.is_empty())
                {
                    line = format!("{line} → {course}");
                }
                let doubt = (!doubtful.is_empty()).then(|| {
                    fill(
                        c.reteach_doubtful,
                        &[
                            ("n", doubtful.len().to_string()),
                            (
                                "ids",
                                doubtful
                                    .iter()
                                    .map(|id| qname(id))
                                    .collect::<Vec<_>>()
                                    .join(", "),
                            ),
                        ],
                    )
                });
                reteach.push((line, doubt));
            }
            Finding::Trap {
                question,
                option,
                rate,
                confirmed,
            } => {
                let mut line = fill_quoted(
                    c.trap,
                    &[("rate", pct(*rate)), ("question", qname(question))],
                    &[("option", quoted(paper, &formulas, question, option))],
                );
                if !confirmed {
                    line.push(Piece::Text(format!(
                        " · {}",
                        fill(c.trap_unconfirmed, &[("n", copies.clone())])
                    )));
                }
                traps.push((line, question.clone()));
            }
            Finding::Forgotten {
                question,
                option,
                rate,
            } => traps.push((
                fill_quoted(
                    c.forgotten,
                    &[("rate", pct(*rate)), ("question", qname(question))],
                    &[("option", quoted(paper, &formulas, question, option))],
                ),
                question.clone(),
            )),
            Finding::KeyDoubt {
                question,
                rival,
                discrimination,
            } => review.push((
                match rival {
                    Some(rival) => fill_quoted(
                        c.key_doubt_rival,
                        &[("question", qname(question)), ("d", d(*discrimination))],
                        &[("rival", quoted(paper, &formulas, question, rival))],
                    ),
                    None => text(fill(
                        c.key_doubt,
                        &[("question", qname(question)), ("d", d(*discrimination))],
                    )),
                },
                question.clone(),
                rival.is_none().then_some(c.glossary[0]),
            )),
            Finding::Reported { question, students } => review.push((
                text(fill(
                    c.reported,
                    &[
                        ("question", qname(question)),
                        ("n", students.to_string()),
                        ("names", reporters(report, question)),
                    ],
                )),
                question.clone(),
                None,
            )),
            Finding::TooHard {
                question,
                facility,
                blank,
            } => review.push((
                text(too_hard_line(c, qname(question), *facility, *blank)),
                question.clone(),
                None,
            )),
            Finding::DeadDistractors { question, count } => review.push((
                text(fill(
                    c.dead,
                    &[("question", qname(question)), ("n", count.to_string())],
                )),
                question.clone(),
                None,
            )),
            Finding::TooEasy { question, .. } => {
                review.push((
                    text(fill(c.too_easy, &[("question", qname(question))])),
                    question.clone(),
                    None,
                ));
            }
            Finding::WeakDiscrimination {
                question,
                discrimination,
            } => review.push((
                text(fill(
                    c.weak,
                    &[("question", qname(question)), ("d", d(*discrimination))],
                )),
                question.clone(),
                Some(c.glossary[0]),
            )),
        }
    }
    Lines {
        reteach,
        traps,
        review,
    }
}

/// A question few got: the copies that answered and missed it apart from the ones left empty.
fn too_hard_line(c: &CorrectTexts, question: String, facility: f64, blank: f64) -> String {
    let missed = pct((1.0 - facility - blank).max(0.0));
    let blank = pct(blank);
    let template = match (missed == "0", blank == "0") {
        (_, true) => c.too_hard,
        (true, false) => c.too_hard_all_blank,
        (false, false) => c.too_hard_blank,
    };
    fill(
        template,
        &[("question", question), ("pct", missed), ("blank", blank)],
    )
}

/// Why `name`'s copy is to look at closely, in a few words: the marks table shows it under the
/// name, the whole sentence of the list below on hover.
pub fn flag_reason(anomaly: &Anomaly, name: &str, c: &CorrectTexts) -> String {
    match anomaly {
        Anomaly::SameName { count, .. } => fill(c.flag_same_name, &[("n", count.to_string())]),
        Anomaly::UnknownQuestions { count, .. } => {
            fill(c.flag_unknown_questions, &[("n", count.to_string())])
        }
        Anomaly::Identical { first, second, .. } => {
            let other = if first == name { second } else { first };
            fill(c.flag_identical, &[("name", other.clone())])
        }
        Anomaly::LeftWindow { times, .. } => fill(c.flag_left_window, &[("n", times.to_string())]),
        Anomaly::Overtime { seconds, .. } => {
            fill(c.flag_overtime, &[("minutes", minutes(*seconds))])
        }
        Anomaly::Fast {
            elapsed_seconds, ..
        }
        | Anomaly::Hurried {
            elapsed_seconds, ..
        } => {
            let template = if matches!(anomaly, Anomaly::Fast { .. }) {
                c.flag_fast
            } else {
                c.flag_hurried
            };
            fill(template, &[("minutes", minutes(*elapsed_seconds))])
        }
        Anomaly::OtherPaper { .. } | Anomaly::ExtraTime { .. } => String::new(),
    }
}

/// Under a flagged name: a warning, why in a few words, and every whole sentence on hover.
fn flag_cell(row: &MarkRow, c: &'static CorrectTexts) -> Element {
    if row.concerns.is_empty() {
        return rsx! {};
    }
    let short: Vec<String> = row
        .concerns
        .iter()
        .map(|a| flag_reason(a, &row.name, c))
        .collect();
    let short = short.join(" \u{b7} ");
    let whole: Vec<String> = row.concerns.iter().map(|a| anomaly_line(a, c)).collect();
    let whole = whole.join("\n");
    rsx! {
        span { class: "flag-reason", title: "{whole}",
            Glyph { icon: Icon::Warning }
            span { class: "sr-only", "{c.flagged}: " }
            " {short}"
        }
    }
}

fn anomaly_line(anomaly: &Anomaly, c: &CorrectTexts) -> String {
    match anomaly {
        Anomaly::OtherPaper { name, .. } => fill(c.other_paper, &[("name", name.clone())]),
        Anomaly::SameName { name, count } => fill(
            c.same_name,
            &[("name", name.clone()), ("n", count.to_string())],
        ),
        Anomaly::UnknownQuestions { name, count } => fill(
            c.unknown_questions,
            &[("name", name.clone()), ("n", count.to_string())],
        ),
        Anomaly::Identical {
            first,
            second,
            shared_wrong,
        } => fill(
            c.identical,
            &[
                ("first", first.clone()),
                ("second", second.clone()),
                ("n", shared_wrong.to_string()),
            ],
        ),
        Anomaly::LeftWindow {
            name,
            times,
            seconds_away,
        } => fill(
            c.left_window,
            &[
                ("name", name.clone()),
                ("n", times.to_string()),
                ("minutes", minutes(*seconds_away)),
            ],
        ),
        Anomaly::ExtraTime {
            name,
            extension: TimeExtension::Untimed,
        } => fill(c.untimed, &[("name", name.clone())]),
        Anomaly::ExtraTime { name, extension } => fill(
            c.extra_time,
            &[
                ("name", name.clone()),
                ("extension", extension.label().to_string()),
            ],
        ),
        Anomaly::Overtime { name, seconds } => fill(
            c.overtime,
            &[("name", name.clone()), ("minutes", minutes(*seconds))],
        ),
        Anomaly::Fast {
            name,
            elapsed_seconds,
        } => fill(
            c.fast,
            &[
                ("name", name.clone()),
                ("minutes", minutes(*elapsed_seconds)),
            ],
        ),
        Anomaly::Hurried {
            name,
            elapsed_seconds,
            estimated_seconds,
        } => fill(
            c.hurried,
            &[
                ("name", name.clone()),
                ("minutes", minutes(*elapsed_seconds)),
                ("planned", minutes(*estimated_seconds)),
            ],
        ),
    }
}

/// The reliability of the marks in words, what to do with them, and the value; the index's
/// name is left to the tooltip.
pub fn reliability_line(value: f64, c: &CorrectTexts, lang: Lang) -> String {
    let level = match value {
        v if v < 0.5 => 0,
        v if v < 0.7 => 1,
        v if v < 0.8 => 2,
        _ => 3,
    };
    fill(
        c.reliability,
        &[
            ("value", decimal(value, 2, lang)),
            ("level", c.reliability_levels[level].to_string()),
            ("advice", c.reliability_advice[level].to_string()),
        ],
    )
}

/// The thresholds of acquired, fragile and to relearn, and the rule of a theme to reteach, as
/// the code applies them.
pub fn themes_legend(c: &CorrectTexts) -> String {
    let whole = |v: f64| format!("{:.0}", v * 100.0);
    fill(
        c.themes_legend,
        &[
            ("acquired", whole(f64::from(ACQUIRED_RATE))),
            ("fragile", whole(f64::from(FRAGILE_RATE))),
            (
                "below",
                format!("{:.0}", f64::from(ACQUIRED_RATE) * 100.0 - 1.0),
            ),
            ("rate", whole(RETEACH_RATE)),
            ("share", whole(RETEACH_SHARE)),
            ("min", MIN_THEME_QUESTIONS.to_string()),
        ],
    )
}

/// The decisions in force, one sentence each with the question they are about and what it
/// changed to the class mean.
fn decision_lines(
    report: &Report,
    paper: &Paper,
    before: &[Effect],
    c: &CorrectTexts,
    lang: Lang,
) -> Vec<(String, Sentence)> {
    let formulas = option_formulas(paper);
    let graded = report.graded_questions();
    let quote_all = |question: &str, options: &[String]| {
        options
            .iter()
            .map(|o| quoted(paper, &formulas, question, o))
            .collect::<Vec<_>>()
            .join(c.quote_join)
    };
    report
        .adjustments
        .iter()
        .map(|a| {
            let name = question_name(paper, &a.question, lang);
            let mut line = match &a.decision {
                Decision::Neutralize => vec![Piece::Text(fill(
                    c.decided_neutral,
                    &[("question", name), ("n", graded.to_string())],
                ))],
                Decision::Rekey(options) => fill_quoted(
                    c.decided_rekey,
                    &[("question", name)],
                    &[("options", quote_all(&a.question, options))],
                ),
                Decision::AcceptAlso(options) => fill_quoted(
                    c.decided_accept,
                    &[("question", name)],
                    &[("options", quote_all(&a.question, options))],
                ),
            };
            if let (Some(effect), Some(now)) = (
                before.iter().find(|e| e.question == a.question),
                report.mean_mark,
            ) {
                line.push(Piece::Text(format!(
                    " · {}",
                    effect_text(effect, now, c, lang)
                )));
            }
            (a.question.clone(), line)
        })
        .collect()
}

/// What a decision did, in words: the class mean ("unchanged" when it did not move), then
/// the marks it changed, the largest first: "2 marks change: Leo 8.9 → 7.5, Priya 14.4 → 13.8".
pub fn effect_text(effect: &Effect, now: f64, c: &CorrectTexts, lang: Lang) -> String {
    let (was, after) = (decimal(effect.mean, 1, lang), decimal(now, 1, lang));
    let mean = if was == after {
        fill(c.effect_same, &[("after", after)])
    } else {
        fill(c.effect, &[("before", was), ("after", after)])
    };
    if effect.changes.is_empty() {
        return format!("{mean} · {}", c.effect_no_mark);
    }
    const SHOWN: usize = 3;
    let mut names: Vec<String> = effect
        .changes
        .iter()
        .take(SHOWN)
        .map(|m| {
            format!(
                "{} {} → {}",
                m.name,
                decimal(f64::from(m.before), 1, lang),
                decimal(f64::from(m.after), 1, lang)
            )
        })
        .collect();
    if effect.changes.len() > SHOWN {
        names.push("…".to_string());
    }
    let marks = fill(
        c.effect_marks,
        &[
            ("n", effect.changes.len().to_string()),
            ("list", names.join(", ")),
        ],
    );
    format!("{mean} · {marks}")
}

/// What the report view hands back.
#[derive(Debug, Clone, PartialEq)]
pub enum ReportAction {
    Sheet(String),
    Timeline(String),
    /// The page of a question: its answers and the decision on its key.
    Question(String),
    /// The question in the editor.
    Edit(String),
    Decide(Adjustment),
    Undo(String),
    SortMarks(usize),
    SortQuestions(usize),
    PrintSheets,
}

/// The decisions in force, each with its effect and a way back.
fn decisions_view(
    report: &Report,
    paper: &Paper,
    before: &[Effect],
    titled: bool,
    c: &'static CorrectTexts,
    lang: Lang,
    on_action: EventHandler<ReportAction>,
) -> Element {
    let decisions = decision_lines(report, paper, before, c, lang);
    rsx! {
        if !decisions.is_empty() {
            div { class: "decisions", role: "status",
                if titled { h3 { "{c.decisions_title}" } }
                ul {
                    for (question, line) in decisions {
                        li { key: "{question}", class: "decision", {sentence_view(line)} " "
                            IconButton { icon: Icon::Undo, label: c.undo, tip: c.tip_undo, shown: true, onclick: { let q = question.clone(); move |_| on_action.call(ReportAction::Undo(q.clone())) } }
                        }
                    }
                }
            }
        }
    }
}

/// A sortable column header: a button that says what it sorts and which way.
fn sort_header(
    label: &'static str,
    column: usize,
    sort: Sort,
    numeric: bool,
    c: &CorrectTexts,
    on_sort: EventHandler<usize>,
) -> Element {
    let state = match (sort.column == column, sort.descending) {
        (false, _) => "none",
        (true, false) => "ascending",
        (true, true) => "descending",
    };
    let arrow = match state {
        "ascending" => " ▲",
        "descending" => " ▼",
        _ => "",
    };
    let tip = fill(c.sort_by, &[("column", label.to_string())]);
    rsx! {
        th { key: "{column}", scope: "col", class: if numeric { "num" } else { "" }, "aria-sort": "{state}",
            button { class: "sort", title: "{tip}",
                onclick: move |_| on_sort.call(column),
                "{label}{arrow}"
            }
        }
    }
}

/// What a point's students did, in one sentence.
fn cause_line(point: &Point, paper: &Paper, formulas: &Formulas, c: &CorrectTexts) -> Sentence {
    let quote = |option: &String| [("option", quoted(paper, formulas, &point.question, option))];
    let counts = |n: usize| [("n", n.to_string()), ("total", point.asked.to_string())];
    let mut line = match &point.cause {
        Cause::Believed { option, students } => {
            fill_quoted(c.lesson_believed, &counts(students.len()), &quote(option))
        }
        Cause::Forgot { option, students } => {
            fill_quoted(c.lesson_forgot, &counts(students.len()), &quote(option))
        }
        Cause::Scattered => vec![Piece::Text(fill(
            c.lesson_scattered,
            &counts(point.missed.len()),
        ))],
    };
    if point.blank > 0 {
        line.push(Piece::Text(format!(
            " · {}",
            fill(c.lesson_blank, &[("n", point.blank.to_string())])
        )));
    }
    line
}

/// One question to explain again: what the class believed, the right answer, what to say, who.
fn point_view(
    rank: usize,
    point: &Point,
    paper: &Paper,
    c: &'static CorrectTexts,
    lang: Lang,
    on_action: EventHandler<ReportAction>,
) -> Element {
    let Some(question) = paper.question(&point.question) else {
        return rsx! {};
    };
    let formulas = preview::formulas(&preview::correction_texts(question));
    let cause = cause_line(point, paper, &formulas, c);
    let right: Vec<String> = question
        .options
        .iter()
        .filter(|o| o.is_correct)
        .map(|o| markdown::inline(&o.text, &formulas))
        .collect();
    let right = fill_quoted(
        c.lesson_right[usize::from(right.len() > 1)],
        &[],
        &[("options", right.join(c.quote_join))],
    );
    let say = lesson::to_say(question, &point.cause).map(|text| markdown::inline(text, &formulas));
    let course = lesson::revise(paper, question).to_string();
    let who = point.students();
    let names_title = fill(c.lesson_names, &[("n", who.len().to_string())]);
    let names = who.join(", ");
    // The bar shows what the sentence says; beyond it, those who missed it another way.
    let part = |n: usize| pct(n as f64 / point.asked.max(1) as f64);
    let (alike, missed) = (point.students().len(), point.missed.len());
    let (share, all) = (part(alike), part(missed));
    let missed_line = (missed > alike).then(|| {
        fill(
            c.lesson_missed,
            &[
                ("n", missed.to_string()),
                ("total", point.asked.to_string()),
            ],
        )
    });
    let name = question_name(paper, &point.question, lang);
    let id = point.question.clone();
    rsx! {
        article { class: "card lesson-point", id: "lesson-{rank}", "aria-label": "{name}",
            span { class: "lesson-rank", "aria-hidden": "true", "{rank}" }
            div { class: "lesson-body",
                p { class: "lesson-cause", {sentence_view(cause)} }
                div { class: "lesson-share", "aria-hidden": "true", style: "--share: {share}%; --all: {all}%" }
                if let Some(line) = missed_line { p { class: "muted small-text", "{line}" } }
                div { class: "lesson-statement", {statement_view(question, &formulas)} }
                p { class: "lesson-right", Glyph { icon: Icon::Check } " " {sentence_view(right)} }
                if let Some(say) = say { p { strong { "{c.lesson_say}" } " " span { dangerous_inner_html: "{say}" } } }
                if !course.is_empty() { p { class: "muted small-text", "{c.lesson_course} {course}" } }
                div { class: "lesson-foot",
                    details { summary { "{names_title}" } p { "{names}" } }
                    IconButton { class: "link", icon: Icon::Chart, label: c.open_question, tip: c.tip_open_question, shown: true, onclick: move |_| on_action.call(ReportAction::Question(id.clone())) }
                }
            }
        }
    }
}

/// A key the best students contradict, settled here in one click.
fn doubt_view(
    point: &Point,
    paper: &Paper,
    c: &'static CorrectTexts,
    lang: Lang,
    on_action: EventHandler<ReportAction>,
) -> Element {
    let (Some(question), Some(rival)) = (paper.question(&point.question), &point.rival) else {
        return rsx! {};
    };
    let formulas = preview::formulas(&preview::student_texts(question));
    let key: Vec<String> = question
        .options
        .iter()
        .filter(|o| o.is_correct)
        .map(|o| markdown::inline(&o.text, &formulas))
        .collect();
    let quote = quoted(paper, &formulas, &question.id, rival);
    let line = fill_quoted(
        c.doubt_line,
        &[],
        &[("key", key.join(c.quote_join)), ("rival", quote.clone())],
    );
    let fix = fill_quoted(c.doubt_fix, &[], &[("rival", quote)]);
    let otherwise = fill(c.doubt_else, &[("n", point.missed.len().to_string())]);
    let single = question.correct_count() == 1;
    let rekey = Adjustment::rekey(&question.id, &[rival.as_str()]);
    let also = Adjustment::accept_also(&question.id, &[rival.as_str()]);
    let name = question_name(paper, &question.id, lang);
    let id = question.id.clone();
    rsx! {
        article { class: "card lesson-doubt", "aria-label": "{name}",
            h2 { Glyph { icon: Icon::Warning } " {c.doubt_title}" }
            div { class: "lesson-statement", {statement_view(question, &formulas)} }
            p { {sentence_view(line)} }
            div { class: "actions",
                if single {
                    button { class: "primary", onclick: move |_| on_action.call(ReportAction::Decide(rekey.clone())), span { {sentence_view(fix)} } }
                }
                button { onclick: move |_| on_action.call(ReportAction::Decide(also.clone())), "{c.doubt_accept}" }
                IconButton { class: "link", icon: Icon::Chart, label: c.open_question, tip: c.tip_open_question, shown: true, onclick: move |_| on_action.call(ReportAction::Question(id.clone())) }
            }
            p { class: "muted small-text", "{otherwise}" }
        }
    }
}

/// The marks counted in bands of 2 points, as bars; the figures read aloud as one sentence.
fn histogram_view(report: &Report, c: &CorrectTexts) -> Element {
    let bins = report.histogram();
    let top = bins.iter().map(|b| b.count).max().unwrap_or(0).max(1);
    let say = |b: &mcq_analysis::Bin| {
        fill(
            c.histogram_bar,
            &[
                ("from", format!("{:.0}", b.from)),
                ("to", format!("{:.0}", b.to)),
                ("n", b.count.to_string()),
            ],
        )
    };
    let label = bins.iter().map(say).collect::<Vec<_>>().join(" ; ");
    let bars: Vec<(String, usize, String, &'static str)> = bins
        .iter()
        .map(|b| {
            let middle = (b.from + b.to) / 2.0;
            // WHY: a share of the tallest bar, from 0 to 100.
            let height = format!("{:.0}", b.count as f64 / top as f64 * 100.0);
            (
                format!("{:.0}", b.from),
                b.count,
                height,
                mark_class(middle as f32),
            )
        })
        .collect();
    rsx! {
        figure { class: "histogram",
            figcaption { class: "muted small-text", "{c.histogram_title}" }
            div { class: "bars", role: "img", "aria-label": "{label}",
                for (k, (from, count, height, class)) in bars.into_iter().enumerate() {
                    div { key: "{k}", class: "bin",
                        span { class: "count", if count > 0 { "{count}" } }
                        span { class: "fill {class}", style: "--height: {height}%" }
                        span { class: "from", "{from}" }
                    }
                }
            }
        }
    }
}

/// The whole diagnosis, as text lines a test can read and a teacher can act on.
pub fn report_view(
    report: &Report,
    paper: &Paper,
    view: &ViewState,
    t: &'static Texts,
    lang: Lang,
    on_action: EventHandler<ReportAction>,
) -> Element {
    let c = t.correction;
    let marks = report.marks();
    let summary = marks.map(|m| {
        fill(
            c.summary,
            &[
                ("n", m.count.to_string()),
                ("mean", decimal(m.mean, 1, lang)),
                ("median", decimal(m.median, 1, lang)),
            ],
        )
    });
    // WHY: a mean of seconds, rounded and clamped before the cast.
    let mean_time = minutes(
        report
            .mean_seconds
            .unwrap_or(0.0)
            .round()
            .clamp(0.0, f64::from(u32::MAX)) as u32,
    );
    let spread = marks.map(|m| match m.std_dev {
        Some(sd) => fill(
            c.spread,
            &[
                ("sd", decimal(sd, 1, lang)),
                ("min", decimal(m.min, 1, lang)),
                ("max", decimal(m.max, 1, lang)),
                ("minutes", mean_time.clone()),
            ],
        ),
        None => fill(c.spread_single, &[("minutes", mean_time.clone())]),
    });
    let reliability = report.reliability.map(|r| reliability_line(r, c, lang));
    let Lines {
        reteach,
        traps,
        review,
    } = finding_lines(report, paper, c, lang);
    type ThemeRow = (String, String, String, f64, u32, u32, u32);
    let themes: Vec<ThemeRow> = report
        .themes
        .iter()
        .filter(|th| th.questions > 0)
        .map(|th| {
            (
                th.title.clone(),
                th.questions.to_string(),
                if th.is_diagnostic() {
                    String::new()
                } else {
                    fill(c.theme_indicative, &[("n", th.questions.to_string())])
                },
                th.mean_rate,
                th.acquired,
                th.fragile,
                th.to_relearn,
            )
        })
        .collect();
    let legend = themes_legend(c);
    let anomalies: Vec<String> = report
        .anomalies
        .iter()
        .filter(|a| is_concern(a))
        .map(|a| anomaly_line(a, c))
        .collect();
    // Extra time declared: told apart, as information, with the time it gave.
    let arrangements: Vec<String> = report
        .anomalies
        .iter()
        .filter(|a| !is_concern(a))
        .map(|a| anomaly_line(a, c))
        .collect();
    let mut rows = mark_rows(report);
    sort_marks(&mut rows, view.marks);
    let mut questions = question_rows(report, paper);
    sort_questions(&mut questions, view.questions);
    let formulas = option_formulas(paper);
    let small = report
        .small_cohort
        .then(|| fill(c.small_cohort, &[("n", report.students.len().to_string())]));
    // The first points in full, the others in one line each, with the confusions of questions
    // the class otherwise did well on.
    let (doubts, points): (Vec<&Point>, Vec<&Point>) =
        report.lesson.iter().partition(|p| p.rival.is_some());
    let (shown, rest) = points.split_at(points.len().min(LESSON_POINTS));
    // Read in one glance, before anything else: the theme, the question, how many share the mistake.
    let brief: Vec<(String, String)> = shown
        .iter()
        .map(|p| {
            let theme = paper
                .question(&p.question)
                .and_then(|q| paper.themes.iter().find(|t| t.id == q.theme_id))
                .map(|t| format!("{} : ", t.title))
                .unwrap_or_default();
            let start = statement_start(paper, &p.question, 60);
            let counts = [
                ("n", p.students().len().to_string()),
                ("total", p.asked.to_string()),
            ];
            // The count the list is sorted by.
            let line = match p.cause {
                Cause::Scattered => c.lesson_missed,
                _ => c.lesson_alike,
            };
            (format!("{theme}{start}"), fill(line, &counts))
        })
        .collect();
    let others: Vec<(Sentence, String)> = rest
        .iter()
        .map(|p| {
            let mut line = vec![Piece::Text(format!(
                "{} · ",
                question_name(paper, &p.question, lang)
            ))];
            line.extend(cause_line(p, paper, &formulas, c));
            (line, p.question.clone())
        })
        .chain(
            traps
                .into_iter()
                .filter(|(_, q)| !report.lesson.iter().any(|p| p.question == *q)),
        )
        .collect();
    let more = fill(c.lesson_more, &[("n", rest.len().to_string())]);
    let acquired = lesson::acquired(report)
        .iter()
        .map(|th| format!("{} ({} %)", th.title, pct(th.mean_rate)))
        .collect::<Vec<_>>()
        .join(", ");
    let held = (!acquired.is_empty()).then(|| fill(c.lesson_acquired, &[("themes", acquired)]));
    // Something to check in a question besides the key doubts already on top.
    let to_check = report.findings.iter().any(|f| {
        matches!(
            f,
            Finding::Reported { .. } | Finding::KeyDoubt { rival: None, .. }
        )
    });
    // Each question's cells, ready to show: the wrong answer chosen most rendered, D in words.
    type QuestionCells = (
        QuestionRow,
        Option<(String, String)>,
        String,
        String,
        &'static str,
    );
    let question_cells: Vec<QuestionCells> = questions
        .into_iter()
        .map(|row| {
            let wrong = row
                .top_wrong
                .as_ref()
                .map(|(o, s)| (quoted(paper, &formulas, &row.id, o), pct(*s)));
            let (value, words, class) = match row.discrimination {
                Some(d) => {
                    let (k, class) = d_level(d);
                    (decimal(d, 2, lang), c.d_words[k].to_string(), class)
                }
                None => (String::new(), c.d_none.to_string(), "muted"),
            };
            (row, wrong, value, words, class)
        })
        .collect();
    let sort_questions_by =
        EventHandler::new(move |column| on_action.call(ReportAction::SortQuestions(column)));
    let sort_marks_by =
        EventHandler::new(move |column| on_action.call(ReportAction::SortMarks(column)));
    rsx! {
        {decisions_view(report, paper, &view.before, true, c, lang, on_action)}
        section { class: "card lesson-brief",
            h2 { "{c.lesson_title}" }
            if brief.is_empty() {
                p { class: "ok-note", Glyph { icon: Icon::Check } " {c.lesson_none}" }
            } else {
                ol {
                    for (k, (name, count)) in brief.into_iter().enumerate() {
                        li { key: "{k}",
                            button { class: "link", onclick: move |_| platform::scroll_into_view(&format!("lesson-{}", k + 1)), "{name}" }
                            " " span { class: "muted", "{count}" }
                        }
                    }
                }
            }
            if let Some(line) = held { p { class: "lesson-acquired", Glyph { icon: Icon::Check } " {line}" } }
        }
        for point in doubts { {doubt_view(point, paper, c, lang, on_action)} }
        section { class: "lesson",
            if !shown.is_empty() {
                h2 { "{c.lesson_details}" }
                p { class: "muted small-text", "{c.lesson_rule}" }
            }
            for (k, point) in shown.iter().enumerate() {
                {point_view(k + 1, point, paper, c, lang, on_action)}
            }
            if !others.is_empty() {
                details { class: "card finding-group",
                    summary { "{more}" }
                    ul {
                        for (k, (line, question)) in others.into_iter().enumerate() {
                            li { key: "{k}", {sentence_view(line)} " "
                                IconButton { class: "link", icon: Icon::Chart, label: c.open_question, tip: c.tip_open_question, shown: true, onclick: move |_| on_action.call(ReportAction::Question(question.clone())) }
                            }
                        }
                    }
                }
            }
        }
        section { class: "card report-head",
            h2 { "{c.marks_title}" }
            if let Some(summary) = summary { p { class: "big-line", "{summary}" } }
            if let Some(spread) = spread { p { "{spread}" } }
            {histogram_view(report, c)}
            if let Some(line) = reliability {
                p { class: "reliability", title: "{c.reliability_tip}", Glyph { icon: Icon::Info } " {line}" }
            }
            if let Some(small) = small { p { class: "muted", "{small}" } }
            if !report.items_computed { p { class: "notice warn", "{c.items_not_computed}" } }
            details { class: "glossary",
                summary { "{c.glossary_title}" }
                ul {
                    for (k, line) in c.glossary.iter().enumerate() { li { key: "{k}", "{line}" } }
                    li { "{legend}" }
                }
            }
            if !arrangements.is_empty() {
                div { class: "notice info arrangements",
                    p { Glyph { icon: Icon::Clock } " {c.arrangements_title}" }
                    ul { for (k, line) in arrangements.into_iter().enumerate() { li { key: "{k}", "{line}" } } }
                }
            }
            div { class: "actions",
                IconButton { icon: Icon::Print, label: c.print_all, shown: true, onclick: move |_| on_action.call(ReportAction::PrintSheets) }
            }
            div { class: "table-scroll",
                table { class: "marks",
                    thead { tr {
                        for (k, col) in c.columns.iter().take(7).enumerate() {
                            {sort_header(col, k, view.marks, k > 0, c, sort_marks_by)}
                        }
                        th { scope: "col", "{c.columns[7]}" }
                    } }
                    tbody {
                        for row in rows {
                            tr { key: "{row.copy_id}",
                                th { scope: "row",
                                    "{row.name}"
                                    {flag_cell(&row, c)}
                                    if row.extension != TimeExtension::None {
                                        " " span { class: "pill info", title: "{c.extra_time_pill}", Glyph { icon: Icon::Clock } " {row.extension.label()}" }
                                    }
                                }
                                td { class: "num mark {mark_class(row.mark)}", "{decimal(f64::from(row.mark), 1, lang)}" }
                                td { class: "num", "{row.correct}" }
                                td { class: "num", "{row.partial}" }
                                td { class: "num", "{row.wrong}" }
                                td { class: "num", "{row.blank}" }
                                td { class: "num",
                                    "{minutes(row.seconds)}"
                                    // The time against the student's own limit, extra time included.
                                    if row.extension != TimeExtension::None && row.limit > 0 {
                                        span { class: "muted small-text", " / {minutes(row.limit)}" }
                                    }
                                }
                                td { class: "row-actions",
                                    IconButton { icon: Icon::Sheet, label: c.open_sheet, tip: c.tip_open_sheet, shown: true, onclick: { let copy_id = row.copy_id.clone(); move |_| on_action.call(ReportAction::Sheet(copy_id.clone())) } }
                                    IconButton { icon: Icon::Clock, label: c.open_timeline, tip: c.tip_open_timeline, shown: true, onclick: { let copy_id = row.copy_id.clone(); move |_| on_action.call(ReportAction::Timeline(copy_id.clone())) } }
                                }
                            }
                        }
                    }
                }
            }
        }
        if !anomalies.is_empty() {
            section { class: "card finding-group",
                h2 { "{c.anomalies_title}" }
                p { class: "muted", "{c.anomalies_hint}" }
                ul { for (k, line) in anomalies.into_iter().enumerate() { li { key: "{k}", "{line}" } } }
            }
        }
        details { class: "card finding-group",
            summary { h2 { "{c.themes_title}" } }
            ul {
                for (k, (line, doubt)) in reteach.into_iter().enumerate() {
                    li { key: "{k}", "{line}"
                        if let Some(doubt) = doubt { p { class: "notice warn", "{doubt}" } }
                    }
                }
            }
            div { class: "table-scroll",
                table { class: "marks themes",
                    thead { tr {
                        for (k, col) in c.themes_columns.iter().enumerate() {
                            th { key: "{k}", scope: "col", class: if k > 0 { "num" } else { "" }, "{col}" }
                        }
                    } }
                    tbody {
                        for (k, (title, count, indicative, rate, acquired, fragile, relearn)) in themes.into_iter().enumerate() {
                            tr { key: "{k}",
                                th { scope: "row", "{title}" }
                                td { class: "num", "{count}" if !indicative.is_empty() { br {} span { class: "muted small-text", "{indicative}" } } }
                                td { class: "num",
                                    span { class: "meter {rate_class(rate)}", style: "--share: {pct(rate)}%" }
                                    " {pct(rate)} %"
                                }
                                td { class: "num", span { class: "pill ok", "{acquired}" } }
                                td { class: "num", span { class: "pill part", "{fragile}" } }
                                td { class: "num", span { class: "pill ko", "{relearn}" } }
                            }
                        }
                    }
                }
            }
            p { class: "muted small-text", "{legend}" }
        }
        details { class: "card finding-group", open: to_check,
            summary { h2 { "{c.questions_title}" } }
            if !review.is_empty() { h3 { "{c.review_title}" } }
            ul {
                for (k, (line, question, hint)) in review.into_iter().enumerate() {
                    li { key: "{k}", title: hint, {sentence_view(line)} " "
                        IconButton { class: "link", icon: Icon::Chart, label: c.open_question, tip: c.tip_open_question, shown: true, onclick: move |_| on_action.call(ReportAction::Question(question.clone())) }
                    }
                }
            }
            div { class: "table-scroll",
                table { class: "marks questions",
                    thead { tr {
                        for (k, col) in c.questions_columns.iter().enumerate() {
                            {sort_header(col, k, view.questions, !matches!(k, 1 | 6 | 7), c, sort_questions_by)}
                        }
                        th { scope: "col", span { class: "sr-only", "{c.open_question}" } }
                    } }
                    tbody {
                        for (row, wrong, value, words, class) in question_cells {
                            tr { key: "{row.id}", class: if row.neutralized { "neutralized" } else { "" },
                                td { class: "num", "Q{row.number}" }
                                th { scope: "row", "{row.statement}"
                                    if row.neutralized { " " span { class: "pill", "{c.neutralized_pill}" } }
                                }
                                td { class: "num", span { class: "meter {rate_class(f64::from(row.shares[0]) / 100.0)}", style: "--share: {row.shares[0]}%" } " {row.shares[0]} %" }
                                td { class: "num", "{row.shares[1]} %" }
                                td { class: "num", "{row.shares[2]} %" }
                                td { class: "num", "{row.shares[3]} %" }
                                td {
                                    if let Some((html, share)) = wrong {
                                        span { class: "quoted", dangerous_inner_html: "{html}" }
                                        " ({share} %)"
                                    }
                                }
                                td { class: "d {class}", if !value.is_empty() { "{value} " } span { class: "small-text", "{words}" } }
                                td { class: "num",
                                    if row.reported > 0 { span { class: "pill report", title: "{c.reported_pill}", Glyph { icon: Icon::Help } " {row.reported}" } }
                                }
                                td { class: "row-actions",
                                    IconButton { icon: Icon::Chart, label: c.open_question, tip: c.tip_open_question, shown: true, onclick: { let id = row.id.clone(); move |_| on_action.call(ReportAction::Question(id.clone())) } }
                                }
                            }
                        }
                    }
                }
            }
            p { class: "muted small-text", "{c.d_legend}" }
        }
    }
}

/// One question's page: its statement, how the class answered (every share out of all the
/// copies, the blanks on a line of their own), D in words, the candidates who reported it, and
/// the teacher's decision on its key, whatever the figures say. `in_editor`: the editor of this
/// browser holds the question, so the page can open it there.
#[allow(clippy::too_many_arguments)]
pub fn question_view(
    report: &Report,
    paper: &Paper,
    id: &str,
    before: &[Effect],
    in_editor: bool,
    t: &'static Texts,
    lang: Lang,
    on_action: EventHandler<ReportAction>,
) -> Element {
    let c = t.correction;
    let (Some(stats), Some(question)) = (
        report.questions.iter().find(|q| q.id == id),
        paper.question(id),
    ) else {
        return rsx! {};
    };
    let number = paper
        .questions
        .iter()
        .position(|q| q.id == id)
        .map_or(0, |i| i + 1);
    let texts = preview::student_texts(question);
    let formulas = preview::formulas(&texts);
    let body = statement_view(question, &formulas);
    // The key in force: a corrected key shows as the copies were marked.
    let (key, applied) = decision::apply(paper, &report.adjustments);
    let in_force = key.question(id).unwrap_or(question);
    let accepted = decision::accepted(&applied, id);
    let asked = stats.asked;
    type AnswerRow = (char, String, String, u32, bool, bool);
    let rows: Vec<AnswerRow> = in_force
        .options
        .iter()
        .zip(&stats.options)
        .enumerate()
        .map(|(k, (option, share))| {
            (
                char::from(b'A' + (k % 26) as u8),
                markdown::inline(&option.text, &formulas),
                pct(share.class_rate),
                share.picked,
                option.is_correct,
                accepted.contains(&option.id),
            )
        })
        .collect();
    let shares = stats.outcome_percents();
    let figures = fill(
        c.question_figures,
        &[
            ("right", shares[0].to_string()),
            ("partial", shares[1].to_string()),
            ("wrong", shares[2].to_string()),
            ("blank", shares[3].to_string()),
            ("n", asked.to_string()),
        ],
    );
    let d_line = stats.discrimination.map(|d| {
        let (k, class) = d_level(d);
        (
            fill(
                c.question_d,
                &[
                    ("d", decimal(d, 2, lang)),
                    ("words", c.d_words[k].to_string()),
                ],
            ),
            class,
        )
    });
    let reported = (stats.reported > 0).then(|| {
        fill(
            c.question_reported,
            &[
                ("n", stats.reported.to_string()),
                ("names", stats.reporters.join(", ")),
            ],
        )
    });
    // Every decision is open on every question: Neutralize; for each wrong option of the key as
    // published, accept it as well, and on a single-answer question make it the key.
    let single = question.correct_count() == 1;
    let choices: Vec<(String, Adjustment, Option<Adjustment>)> = question
        .options
        .iter()
        .filter(|o| !o.is_correct)
        .map(|o| {
            (
                markdown::inline(&o.text, &formulas),
                decision::also(&report.adjustments, id, &o.id),
                single.then(|| Adjustment::rekey(id, &[o.id.as_str()])),
            )
        })
        .filter(|(_, also, _)| report.decision(id) != Some(&also.decision))
        .collect();
    let decided: Vec<Effect> = before
        .iter()
        .filter(|e| e.question == id)
        .cloned()
        .collect();
    let mine = Report {
        adjustments: report
            .adjustments
            .iter()
            .filter(|a| a.question == id)
            .cloned()
            .collect(),
        ..report.clone()
    };
    let neutralized = report.decision(id) == Some(&Decision::Neutralize);
    let title = fill(c.question_title, &[("n", number.to_string())]);
    let blank_share = pct(stats.blank_rate());
    let blank_count = stats.blank;
    let distribution = fill(c.distribution, &[("n", asked.to_string())]);
    let edit_id = id.to_string();
    let neutral_id = id.to_string();
    rsx! {
        section { class: "card question-page",
            h1 { "{title}" }
            {body}
            p { "{figures}" }
            if let Some((line, class)) = d_line { p { class: "d {class}", title: "{c.glossary[0]}", "{line}" } }
            if let Some(line) = reported { p { class: "notice report", Glyph { icon: Icon::Help } " {line}" } }
            h2 { "{distribution}" }
            ul { class: "class-answers",
                for (k, (letter, text, share, picked, right, also)) in rows.into_iter().enumerate() {
                    li { key: "{k}",
                        span { class: "class-letter", "{letter}" }
                        span { class: "class-text quoted", dangerous_inner_html: "{text}" }
                        span { class: if right || also { "class-bar correct" } else { "class-bar" }, style: "--share: {share}%" }
                        span { class: "class-figure", "{share} % ({picked})" }
                        if right { span { class: "class-right", Glyph { icon: Icon::Check } " {c.right_answer}" } }
                        if also { span { class: "class-right", Glyph { icon: Icon::Check } " {c.also_accepted}" } }
                    }
                }
                li { class: "class-blank",
                    span { class: "class-letter" }
                    span { class: "class-text", "{c.blank_row}" }
                    span { class: "class-bar blank", style: "--share: {blank_share}%" }
                    span { class: "class-figure", "{blank_share} % ({blank_count})" }
                }
            }
            h2 { "{c.decide_title}" }
            {decisions_view(&mine, paper, &decided, false, c, lang, on_action)}
            p { class: "muted", "{c.decide_hint}" }
            div { class: "actions key-choices",
                if !neutralized {
                    button { class: "small", onclick: move |_| on_action.call(ReportAction::Decide(Adjustment::neutralize(&neutral_id))), "{c.neutralize}" }
                }
                for (k, (text, also, replace)) in choices.into_iter().enumerate() {
                    button { key: "a{k}", class: "small",
                        onclick: move |_| on_action.call(ReportAction::Decide(also.clone())),
                        {sentence_view(fill_quoted(c.accept_also, &[], &[("option", text.clone())]))}
                    }
                    if let Some(replace) = replace {
                        button { key: "r{k}", class: "small",
                            onclick: move |_| on_action.call(ReportAction::Decide(replace.clone())),
                            {sentence_view(fill_quoted(c.replace_key, &[], &[("option", text.clone())]))}
                        }
                    }
                }
            }
            // Corrected on another device, the paper is not in this editor: opening it would
            // show another paper, or a blank one.
            if in_editor {
                div { class: "actions",
                    IconButton { icon: Icon::Pen, label: c.open_in_editor, shown: true, onclick: move |_| on_action.call(ReportAction::Edit(edit_id.clone())) }
                }
            } else {
                p { class: "muted", "{c.not_in_editor}" }
            }
        }
    }
}

/// One copy's timeline: a summary, a strip along the exam's duration with its legend, then each
/// moment, coloured as it was graded.
pub fn timeline_view(
    name: &str,
    timeline: &Timeline,
    paper: &Paper,
    t: &'static Texts,
    lang: Lang,
) -> Element {
    let c = t.correction;
    // The teacher's numbering and the start of the statement, as in the analysis; never the
    // shuffled order the student saw.
    let qname = |id: &str| question_name(paper, id, lang);
    let summary = fill(
        c.timeline_summary,
        &[
            ("changes", timeline.changes().to_string()),
            ("rw", timeline.right_to_wrong.to_string()),
            ("wr", timeline.wrong_to_right.to_string()),
            ("ww", timeline.wrong_to_wrong.to_string()),
            ("away", timeline.away_count.to_string()),
            ("minutes", minutes(timeline.away_seconds)),
        ],
    );
    let formulas = option_formulas(paper);
    let text = |line: String| vec![Piece::Text(line)];
    let span = f64::from(timeline.elapsed_seconds.max(1));
    let at = |seconds: u32| (f64::from(seconds) / span * 100.0).min(100.0);
    // Marks on the strip: left %, width %, class.
    let mut marks: Vec<(String, String, &'static str)> = Vec::new();
    let mut rows: Vec<(String, Sentence, &'static str)> = Vec::new();
    for moment in &timeline.moments {
        let (line, class) = match &moment.event {
            Event::Answer {
                question_id,
                selected,
                status,
                step,
                change,
                ..
            } => {
                let options: Vec<String> = selected
                    .iter()
                    .map(|o| quoted(paper, &formulas, question_id, o))
                    .collect();
                let mut line = fill_quoted(
                    c.tl_answer,
                    &[("question", qname(question_id))],
                    &[("options", options.join(c.quote_join))],
                );
                let verdict = match status {
                    Status::Correct => c.tl_right,
                    Status::Partial => c.tl_partly,
                    Status::Wrong | Status::Unanswered => c.tl_wrong,
                };
                let mut tail = format!(" ({verdict})");
                // The colour says how the answer now stands: right, partly right or wrong.
                let class = match (change, status) {
                    (Some(_), Status::Correct) => "tl-change good",
                    (Some(_), Status::Partial) => "tl-change part",
                    (Some(_), _) => "tl-change bad",
                    (None, Status::Correct) => "tl-answer good",
                    (None, Status::Partial) => "tl-answer part",
                    (None, _) => "tl-answer bad",
                };
                match step {
                    Step::Added => tail.push_str(&format!(" · {}", c.tl_added)),
                    Step::Removed => tail.push_str(&format!(" · {}", c.tl_removed)),
                    Step::First | Step::Replaced => {}
                }
                if let (Step::Replaced, Some(change)) = (step, change) {
                    let k = match change {
                        Change::RightToWrong => 0,
                        Change::WrongToRight => 1,
                        Change::WrongToWrong => 2,
                    };
                    tail.push_str(&format!(" · {}", c.tl_changes[k]));
                }
                line.push(Piece::Text(tail));
                (line, class)
            }
            Event::Cleared { question_id, .. } => (
                text(fill(c.tl_cleared, &[("question", qname(question_id))])),
                "tl-answer",
            ),
            Event::Away { seconds: 0 } => (text(c.tl_away_open.to_string()), "tl-away"),
            Event::Away { seconds } => (
                text(fill(
                    c.tl_away,
                    &[("duration", mcq_engine::format_duration(*seconds))],
                )),
                "tl-away",
            ),
            Event::Submitted => (text(c.tl_submitted.to_string()), "tl-submit"),
        };
        let width = match moment.event {
            Event::Away { seconds: 0 } => 100.0 - at(moment.seconds),
            Event::Away { seconds } => at(seconds),
            _ => 0.0,
        };
        marks.push((
            format!("{:.2}", at(moment.seconds)),
            format!("{width:.2}"),
            class,
        ));
        rows.push((minutes(moment.seconds), line, class));
    }
    let heading = fill(
        c.timeline_name,
        &[
            ("name", name.to_string()),
            ("duration", minutes(timeline.elapsed_seconds)),
        ],
    );
    rsx! {
        section { class: "card printable timeline",
            h1 { "{c.timeline_title}" }
            p { strong { "{heading}" } }
            p { class: "muted", "{c.timeline_hint}" }
            p { "{summary}" }
            if rows.is_empty() { p { "{c.timeline_empty}" } } else {
                div { class: "timeline-strip", "aria-hidden": "true",
                    for (k, (left, width, class)) in marks.into_iter().enumerate() {
                        span { key: "{k}", class: "mark {class}", style: "left: {left}%; width: {width}%" }
                    }
                }
                p { class: "muted small-text timeline-legend", "{c.timeline_legend}" }
                ol { class: "timeline-list",
                    for (k, (time, line, class)) in rows.into_iter().enumerate() {
                        li { key: "{k}", class: "{class}", span { class: "time", "{time}" } " " {sentence_view(line)} }
                    }
                }
            }
        }
    }
}

/// A student's revision sheet, ready to print, in the language it is given.
pub fn sheet_view(sheet: &RevisionSheet, t: &'static Texts, lang: Lang) -> Element {
    let c = t.correction;
    let mark = decimal(f64::from(sheet.mark), 1, lang);
    let themes: Vec<(String, String, &'static str, &'static str, bool)> = sheet
        .themes
        .iter()
        .map(|th| {
            let (state, class) = match th.mastery {
                Mastery::Acquired => (c.mastery[0], "ok"),
                Mastery::Fragile => (c.mastery[1], "part"),
                Mastery::ToRelearn => (c.mastery[2], "ko"),
                Mastery::NotAssessed => ("", ""),
            };
            (
                th.title.clone(),
                pct(f64::from(th.rate)),
                state,
                class,
                th.too_few,
            )
        })
        .collect();
    let mistakes_title = fill(c.sheet_mistakes, &[("n", sheet.mistakes.len().to_string())]);
    let mistakes: Vec<Element> = sheet
        .mistakes
        .iter()
        .map(|m| {
            let q = &m.question;
            let formulas = preview::formulas(&preview::correction_texts(q));
            let body = statement_view(q, &formulas);
            // What was ticked, the wrong ones marked, then on a line of its own what was missed:
            // a forgotten answer is never read as one the student gave.
            let chosen: Vec<(String, &'static str, &'static str)> = m
                .chosen
                .iter()
                .filter_map(|id| q.option(id))
                .map(|o| {
                    // A key in doubt says nothing of right or wrong: the student asks in class.
                    let wrong = !m.key_in_doubt && !o.is_correct && !m.accepted.contains(&o.id);
                    (
                        markdown::inline(&o.text, &formulas),
                        if wrong { c.sheet_extra } else { "" },
                        if wrong {
                            "chosen-answer extra"
                        } else {
                            "chosen-answer"
                        },
                    )
                })
                .collect();
            let missed: Vec<String> = if !m.chosen.is_empty() && q.is_multiple() && !m.key_in_doubt {
                q.options
                    .iter()
                    .filter(|o| o.is_correct && !m.chosen.contains(&o.id))
                    .map(|o| markdown::inline(&o.text, &formulas))
                    .collect()
            } else {
                Vec::new()
            };
            let right: Vec<(String, String)> = q
                .options
                .iter()
                .filter(|o| o.is_correct)
                .map(|o| {
                    (
                        markdown::inline(&o.text, &formulas),
                        markdown::block(&o.explanation, &formulas),
                    )
                })
                .collect();
            let also: Vec<String> = m
                .accepted
                .iter()
                .filter_map(|id| q.option(id))
                .map(|o| markdown::inline(&o.text, &formulas))
                .collect();
            let rule = markdown::inline(&q.rule, &formulas);
            let has_rule = !q.rule.trim().is_empty();
            let review = m.revise.clone();
            let doubt = m.key_in_doubt;
            let number = m.number;
            rsx! {
                article { class: "mistake",
                    p { class: "mistake-number", strong { "Q{number}" } }
                    {body}
                    if chosen.is_empty() {
                        p { em { "{c.sheet_blank}" } }
                    } else {
                        p { strong { "{c.sheet_yours}" } " "
                            for (k, (html, mark, class)) in chosen.into_iter().enumerate() {
                                span { key: "{k}", class: "{class}",
                                    span { dangerous_inner_html: "{html}" }
                                    if !mark.is_empty() { " " em { "({mark})" } }
                                }
                            }
                        }
                    }
                    if !missed.is_empty() {
                        p { class: "missed-answers", strong { "{c.sheet_missing}" } " "
                            for (k, html) in missed.into_iter().enumerate() {
                                span { key: "{k}", class: "chosen-answer missing", span { dangerous_inner_html: "{html}" } }
                            }
                        }
                    }
                    if doubt { p { class: "notice warn", "{c.sheet_key_in_doubt}" } } else {
                    div { strong { "{c.sheet_right}" }
                        ul { for (k, (html, why)) in right.into_iter().enumerate() {
                            li { key: "{k}", span { dangerous_inner_html: "{html}" }
                                if !why.is_empty() { div { class: "explanation", dangerous_inner_html: "{why}" } }
                            }
                        } }
                    }
                    if !also.is_empty() {
                        p { strong { "{c.sheet_also}" } " "
                            for (k, html) in also.into_iter().enumerate() { span { key: "{k}", class: "chosen-answer", dangerous_inner_html: "{html}" } }
                        }
                    }
                    if has_rule { p { class: "rule", strong { "{c.sheet_remember}" } " " span { dangerous_inner_html: "{rule}" } } }
                    }
                    if !review.is_empty() { p { class: "muted", em { "{c.sheet_revise} {review}" } } }
                }
            }
        })
        .collect();
    rsx! {
        section { class: "card printable revision-sheet",
            h1 { "{c.sheet_title}" }
            p { strong { "{sheet.name}" } " · {sheet.paper_title} · {mark} / 20" }
            h2 { "{c.sheet_where}" }
            table { class: "marks",
                tbody {
                    for (k, (title, rate, state, class, too_few)) in themes.into_iter().enumerate() {
                        tr { key: "{k}",
                            th { scope: "row", "{title}" }
                            td { class: "num", "{rate} %" }
                            td { if !state.is_empty() { span { class: "pill {class}", "{state}" } } if too_few { " {c.sheet_too_few}" } }
                        }
                    }
                }
            }
            h2 { "{mistakes_title}" }
            if mistakes.is_empty() { p { "{c.sheet_none}" } }
            for (k, element) in mistakes.into_iter().enumerate() { div { key: "{k}", {element} } }
            if !sheet.start_with.is_empty() {
                h2 { "{c.sheet_start}" }
                ol { for (k, theme) in sheet.start_with.iter().enumerate() {
                    li { key: "{k}", "{theme.title}"
                        if !theme.course_ref.is_empty() { span { class: "muted", " → {theme.course_ref}" } }
                    }
                } }
            }
        }
    }
}

/// What Correct says while the key is locked and files wait for it: the correction in progress
/// kept here (its paper's title when known, its copies), or its paper alone; nothing when no
/// copy and no title tell what is waiting.
pub fn locked_line(title: Option<&str>, copies: usize, c: &CorrectTexts) -> Option<String> {
    let n = ("n", copies.to_string());
    match (title, copies) {
        (Some(title), 0) => Some(fill(c.locked_paper, &[("title", title.to_string())])),
        (Some(title), _) => Some(fill(
            c.locked_correction,
            &[("title", title.to_string()), n],
        )),
        (None, 0) => None,
        (None, _) => Some(fill(c.locked_correction_untitled, &[n])),
    }
}

fn refusal_text(refusal: Refusal, c: &CorrectTexts) -> &'static str {
    match refusal {
        Refusal::Unknown => c.refused_unknown,
        Refusal::NotYours => c.refused_not_yours,
        Refusal::AlreadyIn => c.refused_already_in,
        Refusal::Damaged => c.refused_damaged,
        Refusal::NoCopy => c.refused_no_copy,
    }
}

fn download_text(name: &str, text: &str) {
    platform::download(name, &b64::encode(text.as_bytes()));
}

/// The texts of a revision sheet: in the paper's language, which the student reads.
pub fn paper_texts(paper: &Paper) -> (&'static Texts, Lang) {
    let lang = PaperLang::from_tag(&paper.lang);
    (texts(lang), lang)
}

/// What the Correct space shows in place of the class's results.
#[derive(Debug, Clone, PartialEq)]
enum Page {
    Results,
    Sheet(String),
    Timeline(String),
    Question(String),
}

#[component]
pub fn CorrectSpace(
    correction: Signal<Correction>,
    identity: Signal<Option<Rc<Identity>>>,
    done: Signal<Option<Rc<Done>>>,
    studio: Signal<Studio>,
    lang: Lang,
    t: &'static Texts,
) -> Element {
    let c = t.correction;
    let mut page = use_signal(|| Page::Results);
    let mut marks_sort = use_signal(Sort::default);
    let mut questions_sort = use_signal(Sort::default);
    let mut message = use_signal(|| None::<String>);
    let mut print_all = use_signal(|| false);
    // The last paper published: from this session, otherwise kept by the browser.
    // Shared, not copied at every render: a package with media weighs megabytes.
    let mut kept = use_signal(|| None::<Rc<KeptPaper>>);

    // The session kept in the browser comes back first, then the last published paper unless
    // another one is already in.
    use_future(move || async move {
        if !correction.peek().restored && !correction.peek().sample {
            let saved = platform::kept_correction().await;
            let id = identity.peek().clone();
            let mut state = correction.write();
            if !state.sample && !state.restored {
                match saved {
                    Some(text) => state.restore(&text, id.as_deref()),
                    None => state.restored = true,
                }
            }
        }
        let session = done.peek().as_ref().map(|last| KeptPaper {
            file_name: last.file_name.clone(),
            title: last.sheet.title.clone(),
            package: last.published.package.clone(),
        });
        let latest = match session {
            Some(latest) => Some(latest),
            None => platform::kept_published()
                .await
                .and_then(|text| KeptPaper::decode(&text)),
        };
        if let Some(latest) = latest {
            let id = identity.peek().clone();
            correction.write().take_kept(&latest, id.as_deref());
            kept.set(Some(Rc::new(latest)));
        }
    });

    // Every change is kept in the browser, once the kept session is back; never the sample's.
    use_effect(move || {
        let state = correction.read();
        if state.restored && !state.sample {
            let text = state.session();
            spawn(async move {
                platform::keep_correction(text).await;
            });
        }
    });

    // Files that arrived before the identity open as soon as it is unlocked.
    use_effect(move || {
        if let Some(id) = identity()
            && correction.peek().pending() > 0
        {
            correction.write().open_pending(&id);
        }
    });

    let state = correction.read();
    let report = state.report();
    let paper = state.package.as_ref().map(|p| p.key.clone());
    let package_bytes = state.package.as_ref().map(|p| Rc::clone(&p.bytes));
    let package_file = state.package.as_ref().map(|p| p.file_name.clone());
    let refused: Vec<(String, &'static str)> = state
        .refused
        .iter()
        .map(|(name, why)| (name.clone(), refusal_text(*why, c)))
        .collect();
    let waiting = state.pending();
    let waiting_copies = state.pending_copies();
    let foreign = state.foreign();
    let copies = state.copies.len();
    let sample = state.sample;
    // Each version set aside, said against the one the analysis uses.
    let used = package_file.clone().unwrap_or_default();
    let others: Vec<([u8; 16], String)> = state
        .others
        .iter()
        .map(|p| {
            let line = fill(
                c.other_version,
                &[("file", p.file_name.clone()), ("used", used.clone())],
            );
            (p.paper_id, line)
        })
        .collect();
    // The title shows as soon as the kept paper is in, even while it waits for the identity.
    let kept_now = kept.read().clone();
    let title = paper.as_ref().map(|p| p.title.clone()).or_else(|| {
        kept_now
            .as_ref()
            .filter(|k| state.waits_for(k))
            .map(|k| k.title.clone())
    });
    let file = package_file
        .clone()
        .or_else(|| kept_now.as_ref().map(|k| k.file_name.clone()))
        .unwrap_or_default();
    // Before the key is unlocked, the correction kept here is said as kept, not as "0 copies".
    let locked = (!sample && identity.read().is_none() && waiting > 0)
        .then(|| locked_line(title.as_deref(), waiting_copies, c))
        .flatten();
    let package_line =
        title.map(|title| fill(c.package_ready, &[("title", title), ("file", file)]));
    // Another paper is in, or none: the last published one is a click away.
    let offer_kept = kept_now.filter(|k| !state.knows(k) && !state.package_pending());
    let counted = report.as_ref().map_or(0, |r| r.students.len());
    let left_out = report.as_ref().map_or(0, Report::left_out);
    let copies_line = if left_out > 0 {
        fill(
            c.copies_split,
            &[
                ("n", copies.to_string()),
                ("kept", counted.to_string()),
                ("out", left_out.to_string()),
            ],
        )
    } else {
        fill(c.copies_in, &[("n", copies.to_string())])
    };
    let files_open =
        counted == 0 || !refused.is_empty() || waiting > 0 || foreign > 0 || !others.is_empty();
    let files_line = [package_line.as_deref().unwrap_or_default(), &copies_line].join(" · ");
    let before: Vec<Effect> = state.effects();
    let current = page();
    let sheet = match (&report, &current) {
        (Some(report), Page::Sheet(copy_id)) => state.sheet(report, copy_id),
        _ => None,
    };
    let timeline = match (&report, &current) {
        (Some(report), Page::Timeline(copy_id)) => state.timeline(report, copy_id),
        _ => None,
    };
    let all_sheets = match (&report, print_all()) {
        (Some(report), true) => state.sheets(report),
        _ => Vec::new(),
    };
    let labels = if lang == Lang::Fr { &csv::FR } else { &csv::EN };
    drop(state);

    let mut add = move |name: String, bytes: Vec<u8>| {
        // New copies change the class: back to its analysis, not to one copy's page.
        page.set(Page::Results);
        let id = identity.read().clone();
        correction.write().add_file(&name, bytes, id.as_deref());
    };
    let mut downloaded = move |name: &str, text: String| {
        download_text(name, &text);
        message.set(Some(fill(c.downloaded, &[("name", name.to_string())])));
    };
    // A page in place of the results opens at its top, under the loading card.
    let mut open = move |next: Page| {
        page.set(next);
        spawn(async move {
            platform::next_frame().await;
            platform::scroll_into_view("correct-page");
        });
    };
    let on_action = EventHandler::new(move |action: ReportAction| match action {
        ReportAction::Sheet(copy_id) => open(Page::Sheet(copy_id)),
        ReportAction::Timeline(copy_id) => open(Page::Timeline(copy_id)),
        ReportAction::Question(id) => open(Page::Question(id)),
        ReportAction::Edit(id) => {
            let mut s = studio.write();
            if s.project.paper.question(&id).is_some() {
                s.select(&id);
            }
            s.space = Space::Write;
        }
        ReportAction::Decide(adjustment) => correction.write().decide(adjustment),
        ReportAction::Undo(question) => correction.write().undo(&question),
        ReportAction::SortMarks(column) => marks_sort.set(marks_sort().toggle(column)),
        ReportAction::SortQuestions(column) => questions_sort.set(questions_sort().toggle(column)),
        ReportAction::PrintSheets => {
            print_all.set(true);
            spawn(async move {
                platform::next_frame().await;
                platform::print_sheet("all-sheets");
                // The copy for the printer is taken: the hidden sheets need not stay rendered.
                platform::next_frame().await;
                print_all.set(false);
            });
        }
    });
    // The way back heads the page, in its flow, held under the tool bar while the page scrolls.
    let back = rsx! {
        span { id: "correct-page" }
        div { class: "actions back-bar",
            IconButton { class: "primary", icon: Icon::ArrowLeft, label: c.back, tip: c.tip_back, shown: true, onclick: move |_| page.set(Page::Results) }
        }
    };
    let sheet_texts = paper.as_ref().map_or((t, lang), paper_texts);
    let on_results = current == Page::Results;
    // Once the class is in, its analysis comes first: the files fold away under it, unless one of
    // them asks for something.
    let files = rsx! {
        details { class: "card files-card", open: files_open,
            summary { strong { "{c.files_title}" }
                if !files_open { span { class: "muted", " {files_line}" } }
            }
            p { "{c.intro}" }
            div { class: "actions",
                label { class: "file",
                    "{c.load_package}"
                    input { r#type: "file", accept: ".mcqpack", class: "sr-only",
                        onchange: move |e: FormEvent| async move {
                            for file in e.files() {
                                if let Ok(bytes) = file.read_bytes().await {
                                    add(file.name(), bytes.to_vec());
                                }
                            }
                        },
                    }
                }
                if let Some(last) = offer_kept {
                    button { onclick: move |_| add(last.file_name.clone(), last.package.clone()), "{c.use_published}" }
                }
                label { class: "file",
                    "{c.add_copies}"
                    input { r#type: "file", accept: ".mcqres,.zip,.txt", multiple: true, class: "sr-only",
                        onchange: move |e: FormEvent| async move {
                            for file in e.files() {
                                if let Ok(bytes) = file.read_bytes().await {
                                    add(file.name(), bytes.to_vec());
                                }
                            }
                        },
                    }
                }
            }
            p { class: "muted", "{c.drop_hint}" }
            if let Some(line) = locked.clone() {
                p { class: "notice locked-correction", Glyph { icon: Icon::Lock } " {line}" }
            } else if let Some(line) = package_line { p { strong { "{line}" } } }
            // The end code to give the candidates, found from the package (Publish batch).
            if let Some(package) = package_bytes { crate::sheets::PackageCodes { package, identity, t } }
            for (k, (paper_id, line)) in others.into_iter().enumerate() {
                div { key: "{k}", class: "notice warn",
                    p { Glyph { icon: Icon::Info } " {line}" }
                    p { class: "small-text", "{c.other_version_rule}" }
                    button { class: "small", onclick: move |_| correction.write().drop_other(paper_id), "{c.drop_other}" }
                }
            }
            if locked.is_none() {
                p { "{copies_line}" }
                if counted == 0 && copies > 0 && paper.is_some() {
                    p { class: "notice warn", "{fill(c.no_match, &[(\"n\", copies.to_string())])}" }
                }
                if waiting > 0 { p { class: "notice warn", "{fill(c.waiting, &[(\"n\", waiting.to_string())])}" } }
            }
            if foreign > 0 { p { class: "notice", Glyph { icon: Icon::Lock } " {fill(c.foreign_files, &[(\"n\", foreign.to_string())])}" } }
            if !refused.is_empty() {
                h3 { Glyph { icon: Icon::Warning } " {c.refused}" }
                ul { class: "refused", for (k, (name, why)) in refused.into_iter().enumerate() { li { key: "{k}", span { class: "mono", "{name}" } " ({why})" } } }
            }
            if !sample {
                p { class: "muted small-text", Glyph { icon: Icon::Lock } " {c.kept_note}" }
            }
            if copies > 0 || waiting > 0 {
                div { class: "actions danger-zone",
                    IconButton { class: "danger", icon: Icon::Trash, label: c.clear, shown: true,
                        onclick: move |_| async move {
                            let n = correction.peek().copies.len();
                            if platform::confirm(&fill(c.confirm_clear, &[("n", n.to_string())])).await {
                                correction.write().clear_copies();
                                page.set(Page::Results);
                            }
                        },
                    }
                }
            }
        }
    };

    rsx! {
        div { class: "correct-space",
            // Only when copies wait for a key: otherwise there is nothing to ask.
            if !sample && identity.read().is_none() && (waiting > 0 || foreign > 0) { IdentityCard { identity, needed: true, t } }
            if files_open {
                {files.clone()}
            } else if on_results {
                p { class: "muted files-line", "{files_line}" }
            }
            if let Some(sheet) = sheet {
                {back}
                div { class: "actions",
                    IconButton { icon: Icon::Print, label: c.print, tip: c.print_student_sheet, shown: true, onclick: move |_| platform::print() }
                }
                {sheet_view(&sheet, sheet_texts.0, sheet_texts.1)}
            } else if let (Some((name, timeline)), Some(paper)) = (timeline, paper.as_ref()) {
                {back}
                div { class: "actions",
                    IconButton { icon: Icon::Print, label: c.print, shown: true, onclick: move |_| platform::print() }
                }
                {timeline_view(&name, &timeline, paper, t, lang)}
            } else if let (Some(report), Some(paper), Page::Question(id)) = (report.as_ref(), paper.as_ref(), &current) {
                {back}
                {question_view(report, paper, id, &before, studio.read().project.paper.question(id).is_some(), t, lang, on_action)}
            } else if let (Some(report), Some(paper)) = (report, paper) {
                if !report.students.is_empty() {
                    {report_view(&report, &paper, &ViewState { marks: marks_sort(), questions: questions_sort(), before: before.clone() }, t, lang, on_action)}
                    div { class: "actions export-bar",
                        IconMenu { icon: Icon::Download, label: c.export, tip: c.tip_export, shown: true,
                            button { onclick: { let (r, p) = (report.clone(), paper.clone()); move |_| downloaded(labels.files[0], csv::notes(&p, &r, labels)) }, "{c.export_notes}" }
                            button { onclick: { let r = report.clone(); move |_| downloaded(labels.files[1], csv::themes(&r, labels)) }, "{c.export_themes}" }
                            button { onclick: { let (r, p) = (report.clone(), paper.clone()); move |_| downloaded(labels.files[2], csv::questions(&p, &r, labels)) }, "{c.export_questions}" }
                        }
                        if let Some(line) = message() { span { role: "status", class: "muted", "{line}" } }
                    }
                    if !all_sheets.is_empty() {
                        div { class: "screen-hidden all-sheets", "data-sheet": "all-sheets",
                            for (k, sheet) in all_sheets.iter().enumerate() {
                                div { key: "{k}", class: "sheet-page", {sheet_view(sheet, sheet_texts.0, sheet_texts.1)} }
                            }
                        }
                    }
                }
            }
            if !files_open && on_results { {files} }
        }
    }
}
