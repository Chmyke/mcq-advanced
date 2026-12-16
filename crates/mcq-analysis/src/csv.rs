//! The three spreadsheets of a class, as the earlier tool wrote them: the marks (`notes.csv` in
//! French, `marks.csv` in English), `themes.csv` and `questions.csv`. UTF-8 with a byte order
//! mark, `\n` between lines, fields and decimals as the language's spreadsheets expect them:
//! `;` and `0,5` in French, `,` and `0.5` in English, so they open in columns as they are.
//!
//! The earlier tool's columns keep their place and meaning, so what read its files still reads
//! these; the columns the screen adds (partly right, theme names, shares of the whole class) come
//! after them. Durations are in minutes to a tenth, never rounded down to 0. Statements and
//! options are written whole, as readable text, a formula as by hand: a cell cannot draw
//! `$\frac{5}{6}$`, and `5/6` reads at once.

use mcq_model::{Level, Paper, TimeExtension};

use crate::{Anomaly, Decision, Finding, Report, TOO_EASY, TOO_HARD};

/// A word or phrase in the singular and the plural.
pub struct Plural {
    pub one: &'static str,
    pub many: &'static str,
}

/// The words of the spreadsheets, in one language.
pub struct Labels {
    /// `,` in French, `.` in English.
    pub decimal: char,
    /// Between fields: `;` in French, `,` in English.
    pub separator: char,
    /// The files' names: marks, themes, questions.
    pub files: [&'static str; 3],
    /// French takes the singular for 0 and 1, English for 1 only.
    pub zero_is_singular: bool,
    pub notes_header: [&'static str; 9],
    pub themes_header: [&'static str; 10],
    pub questions_header: [&'static str; 11],
    /// After the earlier tool's columns of the marks, before the themes: partly right answers,
    /// the questions that count in the mark.
    pub notes_extra: [&'static str; 2],
    /// After the earlier tool's columns of `questions.csv`: the question's number, its theme by
    /// name, its level in words, the share of the whole class (blanks included) that got it or
    /// ticked the option, partly right, blank, and the row's role in words.
    pub questions_extra: [&'static str; 7],
    /// Level 0 (none) to 5, in words.
    pub levels: [&'static str; 6],
    pub right_role: &'static str,
    pub wrong_role: &'static str,
    pub yes: &'static str,
    pub right_row: &'static str,
    pub distractor_row: &'static str,
    /// Followed by the count of students who reported the question as unclear or flawed.
    pub reported: &'static str,
    /// The key may be wrong: see `Finding::KeyDoubt`.
    pub key_doubt: &'static str,
    /// The teacher took the question out of the grading.
    pub neutralized: &'static str,
    /// The teacher replaced the key; the right rows show the new one.
    pub rekeyed: &'static str,
    /// Followed by the options accepted as well as the key.
    pub accepted: &'static str,
    pub too_hard: &'static str,
    pub too_easy: &'static str,
    /// Followed by the count.
    pub dead_distractors: Plural,
    pub shared_confusion: &'static str,
    /// A right option many left unticked: see `Finding::Forgotten`.
    pub forgotten: &'static str,
    pub never_chosen: &'static str,
    pub other_paper: &'static str,
    pub same_name: &'static str,
    /// Followed by the count, in brackets.
    pub unknown_questions: Plural,
    pub identical: &'static str,
    /// Followed by the count, in brackets.
    pub left_window: Plural,
    pub overtime: &'static str,
    pub fast: &'static str,
    pub hurried: &'static str,
    /// Followed by the extension, such as "+1/3".
    pub extra_time: &'static str,
    pub untimed: &'static str,
}

pub const EN: Labels = Labels {
    decimal: '.',
    separator: ',',
    files: ["marks.csv", "themes.csv", "questions.csv"],
    zero_is_singular: false,
    notes_header: [
        "Name",
        "Mark /20",
        "Correct",
        "Wrong",
        "Blank",
        "Minutes",
        "Overtime (min)",
        "Window exits",
        "Anomalies",
    ],
    themes_header: [
        "Theme",
        "Questions",
        "Students",
        "Mean success %",
        "Acquired",
        "Fragile",
        "To relearn",
        "Not acquired %",
        "Reteach",
        "Where to revise",
    ],
    questions_header: [
        "Type",
        "Question",
        "Theme",
        "Level",
        "Success %",
        "Blank",
        "Mean seconds",
        "Discrimination",
        "Point-biserial",
        "Alert",
        "Text",
    ],
    notes_extra: ["Partly correct", "Questions graded"],
    questions_extra: [
        "No.",
        "Theme name",
        "Level in words",
        "% of the class",
        "Partly correct %",
        "Blank %",
        "Role",
    ],
    levels: [
        "",
        "1 Remember",
        "2 Understand",
        "3 Apply",
        "4 Analyse",
        "5 Evaluate",
    ],
    right_role: "right answer",
    wrong_role: "wrong answer",
    yes: "YES",
    right_row: "  RIGHT",
    distractor_row: "  distractor",
    reported: "REPORTED AS UNCLEAR by",
    key_doubt: "KEY TO CHECK: the best quarter of the class avoids it",
    neutralized: "NEUTRALIZED: out of the marks",
    rekeyed: "KEY CORRECTED: marked with the right rows below",
    accepted: "ALSO ACCEPTED:",
    too_hard: "missed by almost everyone",
    too_easy: "succeeded by everyone",
    dead_distractors: Plural {
        one: "dead distractor:",
        many: "dead distractors:",
    },
    shared_confusion: "SHARED CONFUSION",
    forgotten: "OFTEN FORGOTTEN",
    never_chosen: "never chosen",
    other_paper: "another paper",
    same_name: "same name",
    unknown_questions: Plural {
        one: "unknown question",
        many: "unknown questions",
    },
    identical: "identical to",
    left_window: Plural {
        one: "left the window",
        many: "left the window",
    },
    overtime: "overtime",
    fast: "unusually fast",
    hurried: "rushed",
    extra_time: "extra time",
    untimed: "extra time without limit",
};

pub const FR: Labels = Labels {
    decimal: ',',
    separator: ';',
    files: ["notes.csv", "themes.csv", "questions.csv"],
    zero_is_singular: true,
    notes_header: [
        "Nom",
        "Note /20",
        "Justes",
        "Fausses",
        "Sans réponse",
        "Minutes",
        "Dépassement (min)",
        "Sorties de fenêtre",
        "Anomalies",
    ],
    themes_header: [
        "Thème",
        "Questions",
        "Candidats",
        "Réussite moyenne %",
        "Acquis",
        "Fragile",
        "À reprendre",
        "Non acquis %",
        "À réenseigner",
        "Où réviser",
    ],
    questions_header: [
        "Type",
        "Question",
        "Thème",
        "Niveau",
        "Réussite %",
        "Sans réponse",
        "Secondes moy.",
        "Discrimination",
        "Point-bisérial",
        "Alerte",
        "Texte",
    ],
    notes_extra: ["En partie justes", "Questions notées"],
    questions_extra: [
        "N°",
        "Nom du thème",
        "Niveau en mots",
        "% de la classe",
        "En partie justes %",
        "Sans réponse %",
        "Rôle",
    ],
    levels: [
        "",
        "1 Se souvenir",
        "2 Comprendre",
        "3 Appliquer",
        "4 Analyser",
        "5 Évaluer",
    ],
    right_role: "bonne réponse",
    wrong_role: "mauvaise réponse",
    yes: "OUI",
    right_row: "  BONNE",
    distractor_row: "  distracteur",
    reported: "SIGNALÉE COMME DOUTEUSE par",
    key_doubt: "CORRIGÉ À VÉRIFIER : le quart de la classe qui a le mieux réussi l'évite",
    neutralized: "NEUTRALISÉE : hors barème",
    rekeyed: "CORRIGÉ RECTIFIÉ : noté selon les lignes BONNE ci-dessous",
    accepted: "ACCEPTÉE AUSSI :",
    too_hard: "ratée par presque tout le monde",
    too_easy: "réussie par tout le monde",
    dead_distractors: Plural {
        one: "distracteur mort :",
        many: "distracteurs morts :",
    },
    shared_confusion: "IDÉE FAUSSE PARTAGÉE",
    forgotten: "SOUVENT OUBLIÉE",
    never_chosen: "jamais choisi",
    other_paper: "autre sujet",
    same_name: "doublon de nom",
    unknown_questions: Plural {
        one: "question inconnue du sujet",
        many: "questions inconnues du sujet",
    },
    identical: "identique à",
    left_window: Plural {
        one: "sortie de fenêtre",
        many: "sorties de fenêtre",
    },
    overtime: "temps dépassé",
    fast: "terminé anormalement vite",
    hurried: "rendu à la hâte",
    extra_time: "temps majoré",
    untimed: "temps majoré sans limite",
};

/// A field, quoted when it holds a separator, a quote or a line break.
fn field(text: &str, separator: char) -> String {
    if text.contains([separator, '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

/// The form of `words` that agrees with `count`.
fn agree(count: usize, words: &Plural, labels: &Labels) -> &'static str {
    if count == 1 || (count == 0 && labels.zero_is_singular) {
        words.one
    } else {
        words.many
    }
}

fn number(value: f64, labels: &Labels) -> String {
    format!("{value:.1}").replace('.', &labels.decimal.to_string())
}

fn line(out: &mut String, fields: &[String], labels: &Labels) {
    let row: Vec<String> = fields.iter().map(|f| field(f, labels.separator)).collect();
    out.push_str(&row.join(&labels.separator.to_string()));
    out.push('\n');
}

fn start() -> String {
    "\u{feff}".to_string()
}

/// The text whole, as read: no Markdown marks, formulas as by hand, on one line.
fn readable(text: &str) -> String {
    crate::text::readable(text)
}

/// What the notes sheet says about one student's copy.
fn anomalies_of(report: &Report, name: &str, labels: &Labels) -> String {
    let mut words: Vec<String> = Vec::new();
    for anomaly in &report.anomalies {
        let word = match anomaly {
            Anomaly::SameName { name: n, .. } if n.eq_ignore_ascii_case(name) => {
                labels.same_name.to_string()
            }
            Anomaly::UnknownQuestions { name: n, count } if n == name => {
                let words = agree(*count, &labels.unknown_questions, labels);
                format!("{words} ({count})")
            }
            Anomaly::Identical { first, second, .. } if first == name => {
                format!("{} {second}", labels.identical)
            }
            Anomaly::Identical { first, second, .. } if second == name => {
                format!("{} {first}", labels.identical)
            }
            Anomaly::LeftWindow { name: n, times, .. } if n == name => {
                let words = agree(*times as usize, &labels.left_window, labels);
                format!("{words} ({times})")
            }
            Anomaly::Overtime { name: n, .. } if n == name => labels.overtime.to_string(),
            Anomaly::Fast { name: n, .. } if n == name => labels.fast.to_string(),
            Anomaly::Hurried { name: n, .. } if n == name => labels.hurried.to_string(),
            Anomaly::ExtraTime { name: n, extension } if n == name => match extension {
                TimeExtension::Untimed => labels.untimed.to_string(),
                _ => format!("{} {}", labels.extra_time, extension.label()),
            },
            _ => continue,
        };
        words.push(word);
    }
    words.join(", ")
}

/// A duration in minutes, to a tenth: 49 s reads 0.8, never 0.
fn minutes(seconds: u32, labels: &Labels) -> String {
    number(f64::from(seconds) / 60.0, labels)
}

/// One row per student, in name order, then one column per theme.
pub fn notes(paper: &Paper, report: &Report, labels: &Labels) -> String {
    let mut out = start();
    let graded = report.graded_questions().to_string();
    let mut header: Vec<String> = labels.notes_header.iter().map(|h| h.to_string()).collect();
    header.extend(labels.notes_extra.iter().map(|h| h.to_string()));
    header.extend(paper.themes.iter().map(|t| format!("{} %", t.title)));
    line(&mut out, &header, labels);
    for s in &report.students {
        let mut row = vec![
            s.name.clone(),
            number(f64::from(s.mark), labels),
            s.grade.correct.to_string(),
            s.grade.wrong.to_string(),
            s.grade.unanswered.to_string(),
            minutes(s.elapsed_seconds, labels),
            minutes(s.grade.overtime_seconds, labels),
            s.focus_losses.to_string(),
            anomalies_of(report, &s.name, labels),
            s.grade.partial.to_string(),
            graded.clone(),
        ];
        for theme in &paper.themes {
            let rate = s
                .grade
                .themes
                .iter()
                .find(|t| t.theme_id == theme.id && t.total > 0)
                .map(|t| number(f64::from(t.rate()) * 100.0, labels))
                .unwrap_or_default();
            row.push(rate);
        }
        line(&mut out, &row, labels);
    }
    out
}

pub fn themes(report: &Report, labels: &Labels) -> String {
    let mut out = start();
    let header: Vec<String> = labels.themes_header.iter().map(|h| h.to_string()).collect();
    line(&mut out, &header, labels);
    for t in &report.themes {
        let n = t.assessed();
        let not_acquired = if n == 0 {
            0.0
        } else {
            f64::from(t.fragile + t.to_relearn) / f64::from(n) * 100.0
        };
        line(
            &mut out,
            &[
                t.title.clone(),
                t.questions.to_string(),
                n.to_string(),
                number(t.mean_rate * 100.0, labels),
                t.acquired.to_string(),
                t.fragile.to_string(),
                t.to_relearn.to_string(),
                number(not_acquired, labels),
                if t.needs_reteaching() {
                    labels.yes.to_string()
                } else {
                    String::new()
                },
                t.course_ref.clone(),
            ],
            labels,
        );
    }
    out
}

fn level_number(level: Level) -> u32 {
    match level {
        Level::Unknown => 0,
        Level::Remember => 1,
        Level::Understand => 2,
        Level::Apply => 3,
        Level::Analyse => 4,
        Level::Evaluate => 5,
    }
}

/// One row per question, then one sub-row per option.
pub fn questions(paper: &Paper, report: &Report, labels: &Labels) -> String {
    let mut out = start();
    let mut header: Vec<String> = labels
        .questions_header
        .iter()
        .map(|h| h.to_string())
        .collect();
    header.extend(labels.questions_extra.iter().map(|h| h.to_string()));
    let percent = |value: f64| number(value * 100.0, labels);
    line(&mut out, &header, labels);
    let optional = |value: Option<f64>| {
        value
            .map(|v| format!("{v:.2}").replace('.', &labels.decimal.to_string()))
            .unwrap_or_default()
    };
    for (n, (q, stats)) in paper.questions.iter().zip(&report.questions).enumerate() {
        let theme_name = paper
            .theme(&q.theme_id)
            .map_or_else(|| q.theme_id.clone(), |t| t.title.clone());
        let dead = stats
            .options
            .iter()
            .filter(|o| !o.is_correct && o.picked == 0)
            .count();
        let doubtful = report
            .findings
            .iter()
            .any(|f| matches!(f, Finding::KeyDoubt { question, .. } if *question == q.id));
        let alert = if let Some(decision) = report.decision(&q.id) {
            match decision {
                Decision::Neutralize => labels.neutralized.to_string(),
                Decision::Rekey(_) => labels.rekeyed.to_string(),
                Decision::AcceptAlso(options) => {
                    let texts: Vec<String> = options
                        .iter()
                        .filter_map(|id| q.option(id))
                        .map(|o| readable(&o.text))
                        .collect();
                    format!("{} {}", labels.accepted, texts.join(" | "))
                }
            }
        } else if doubtful {
            labels.key_doubt.to_string()
        } else if stats.asked > 0 && stats.facility <= TOO_HARD {
            labels.too_hard.to_string()
        } else if stats.facility >= TOO_EASY {
            labels.too_easy.to_string()
        } else if report.items_computed && dead > 0 {
            format!("{} {dead}", agree(dead, &labels.dead_distractors, labels))
        } else {
            String::new()
        };
        // The students' own report comes first: the alert above says what the figures add.
        let alert = match (stats.reported, alert.is_empty()) {
            (0, _) => alert,
            (n, true) => format!("{} {n}", labels.reported),
            (n, false) => format!("{} {n} · {alert}", labels.reported),
        };
        line(
            &mut out,
            &[
                "QUESTION".to_string(),
                q.id.clone(),
                q.theme_id.clone(),
                level_number(q.level).to_string(),
                number(stats.facility * 100.0, labels),
                stats.blank.to_string(),
                number(stats.mean_seconds, labels),
                optional(stats.discrimination),
                optional(stats.point_biserial),
                alert,
                readable(&q.statement_text()),
                (n + 1).to_string(),
                theme_name.clone(),
                labels.levels[level_number(q.level) as usize].to_string(),
                percent(stats.facility),
                percent(stats.partial_rate()),
                percent(stats.blank_rate()),
                String::new(),
            ],
            labels,
        );
        for (option, o) in q.options.iter().zip(&stats.options) {
            let alert = if report
                .findings
                .iter()
                .any(|f| matches!(f, Finding::Forgotten { option, .. } if *option == o.id))
            {
                labels.forgotten.to_string()
            } else if o.is_correct {
                String::new()
            } else if report
                .findings
                .iter()
                .any(|f| matches!(f, Finding::Trap { option, .. } if *option == o.id))
            {
                labels.shared_confusion.to_string()
            } else if report.items_computed && o.picked == 0 {
                labels.never_chosen.to_string()
            } else {
                String::new()
            };
            line(
                &mut out,
                &[
                    if o.is_correct {
                        labels.right_row
                    } else {
                        labels.distractor_row
                    }
                    .to_string(),
                    q.id.clone(),
                    String::new(),
                    String::new(),
                    number(o.rate * 100.0, labels),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    alert,
                    readable(&option.text),
                    (n + 1).to_string(),
                    String::new(),
                    String::new(),
                    percent(o.class_rate),
                    String::new(),
                    String::new(),
                    if o.is_correct {
                        labels.right_role
                    } else {
                        labels.wrong_role
                    }
                    .to_string(),
                ],
                labels,
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_quoted_only_when_needed() {
        assert_eq!(field("plain", ';'), "plain");
        assert_eq!(field("a;b", ';'), "\"a;b\"");
        assert_eq!(field("a,b", ';'), "a,b");
        assert_eq!(field("a,b", ','), "\"a,b\"");
        assert_eq!(field("say \"hi\"", ';'), "\"say \"\"hi\"\"\"");
        assert_eq!(field("two\nlines", ';'), "\"two\nlines\"");
    }

    #[test]
    fn numbers_use_the_language_decimal() {
        assert_eq!(number(15.0, &FR), "15,0");
        assert_eq!(number(12.345, &EN), "12.3");
    }

    #[test]
    fn counted_words_agree_with_the_count() {
        let words = &FR.dead_distractors;
        assert_eq!(agree(0, words, &FR), "distracteur mort :");
        assert_eq!(agree(1, words, &FR), "distracteur mort :");
        assert_eq!(agree(2, words, &FR), "distracteurs morts :");
        let words = &EN.dead_distractors;
        assert_eq!(agree(0, words, &EN), "dead distractors:");
        assert_eq!(agree(1, words, &EN), "dead distractor:");
        assert_eq!(agree(2, words, &EN), "dead distractors:");
    }

    #[test]
    fn long_text_stays_whole() {
        let text = "word ".repeat(40);
        assert_eq!(readable(&text), text.trim_end());
        assert_eq!(readable("a\n  b"), "a b");
    }

    #[test]
    fn durations_read_in_tenths_of_minutes() {
        assert_eq!(minutes(49, &EN), "0.8");
        assert_eq!(minutes(600, &FR), "10,0");
    }
}
