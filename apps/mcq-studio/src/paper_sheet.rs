//! The paper to print: the questions without their answers, drawn by the player's own views so
//! formulas, coloured code and images look as on screen, and its answer key apart, in the same
//! option order (see `mcq_convert::handout::sheet`).

use dioxus::prelude::*;
use mcq_convert::handout;
use mcq_model::Paper;
use mcq_player::markdown;
use mcq_player::render::{self, Content};

use crate::preview;
use crate::state::Studio;
use crate::texts::{Lang, Texts, fill, texts};

/// The `data-sheet` names `platform::print_sheet` prints by.
pub const PAPER_SHEET: &str = "paper";
pub const PAPER_KEY: &str = "paper-key";

/// The paper and its answer key, as printed. The paper speaks the paper's language; the key
/// is for the teacher, in the interface's.
pub fn paper_sheets(studio: &Studio, t: &'static Texts) -> Element {
    let paper: &Paper = &studio.project.paper;
    let sheet = handout::sheet(paper);
    let tokens: Vec<_> = paper.questions.iter().flat_map(preview::tokens).collect();
    let texts_seen: Vec<&str> = paper
        .questions
        .iter()
        .flat_map(preview::student_texts)
        .collect();
    let formulas = preview::formulas(&texts_seen);
    let content = Content {
        paper,
        media: studio.media_urls(),
        tokens: &tokens,
        formulas: &formulas,
    };
    let lang = Lang::from_tag(&paper.lang);
    let student = lang.texts();
    let own = texts(lang);
    let rules = handout::rules(paper).join(" ");
    let questions: Vec<Element> = sheet
        .iter()
        .map(|q| {
            let badge = q.question.is_multiple().then(|| {
                if paper.show_answer_count {
                    format!(
                        "{} · {} {}",
                        student.several_answers,
                        q.question.answers_to_tick(),
                        student.tick
                    )
                } else {
                    student.several_answers.to_string()
                }
            });
            let options: Vec<(String, String)> = q
                .options
                .iter()
                .enumerate()
                .map(|(k, o)| {
                    (
                        render::option_key(k),
                        markdown::inline(&o.text, content.formulas),
                    )
                })
                .collect();
            rsx! {
                if let Some(theme) = q.theme_start { h2 { class: "paper-theme", "{theme}" } }
                article { class: "paper-question",
                    header { class: "question-head",
                        h3 { "{student.question} {q.number}" }
                        if let Some(badge) = badge { span { class: "badge multi", "{badge}" } }
                    }
                    {render::body(q.question, content)}
                    ol { class: "paper-options",
                        for (key, html) in options {
                            li { key: "{key}",
                                span { class: "box", "aria-hidden": "true" }
                                span { class: "key", "{key}" }
                                span { class: "option-text", dangerous_inner_html: "{html}" }
                            }
                        }
                    }
                }
            }
        })
        .collect();
    let key_rows: Vec<(usize, String)> = sheet
        .iter()
        .map(|q| (q.number, q.correct_letters()))
        .collect();
    let key_title = fill(t.paper_key_title, &[("title", paper.title.clone())]);
    rsx! {
        section { class: "paper-sheet card", "data-sheet": PAPER_SHEET, lang: "{paper.lang}",
            h1 { "{paper.title}" }
            p { class: "paper-name", "{own.paper_name_line}" }
            if !paper.description.is_empty() { p { "{paper.description}" } }
            p { class: "paper-rules", "{rules}" }
            for (k, question) in questions.into_iter().enumerate() {
                div { key: "{k}", {question} }
            }
        }
        section { class: "paper-key card", "data-sheet": PAPER_KEY,
            h1 { "{key_title}" }
            p { class: "sheet-warning", "{t.paper_key_keep}" }
            table { class: "marks",
                thead { tr { th { "{student.question}" } th { "{t.paper_key_answer}" } } }
                tbody {
                    for (number, letters) in key_rows {
                        tr { key: "{number}", td { "{number}" } td { class: "mono", "{letters}" } }
                    }
                }
            }
        }
    }
}
