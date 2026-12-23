//! The question as a student will see it, drawn by the player's own views and stylesheet: as
//! asked during the exam, and as its correction reads afterwards.

use std::cell::OnceCell;

use dioxus::prelude::*;
use mcq_engine::{Session, SessionItem};
use mcq_highlight::Highlighter;
use mcq_math::Formulas;
use mcq_model::{Answer, Block, CodeTokens, Paper, Question, TimeExtension};
use mcq_player::icon::{Icon, IconButton};
use mcq_player::render::{self, Content};

use crate::state::Studio;
use crate::texts::{Lang, Texts};

thread_local! {
    /// Loading the grammars takes a moment: once per run, on first use.
    static HIGHLIGHTER: OnceCell<Highlighter> = const { OnceCell::new() };
}

/// The coloured lines of a question's code blocks, as the package will carry them.
pub fn tokens(question: &Question) -> Vec<CodeTokens> {
    HIGHLIGHTER.with(|cell| {
        let highlighter = cell.get_or_init(Highlighter::new);
        question
            .code_blocks()
            .enumerate()
            .map(|(block, code)| CodeTokens {
                question_id: question.id.clone(),
                block: u32::try_from(block).unwrap_or(u32::MAX),
                lines: highlighter.highlight(&code.language, &code.source),
            })
            .collect()
    })
}

/// The formulas of these texts as the package will carry them; those that do not convert show
/// as source, and the validator says why.
pub fn formulas(texts: &[&str]) -> Formulas {
    Formulas::from_package(mcq_math::convert_texts(texts))
}

/// The texts of a question a student sees: statement and options.
pub fn student_texts(question: &Question) -> Vec<&str> {
    let mut texts: Vec<&str> = question
        .body
        .iter()
        .filter_map(|b| match b {
            Block::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    texts.extend(question.options.iter().map(|o| o.text.as_str()));
    texts
}

/// The texts of a question's correction besides those asked: explanations, rule, where to revise.
pub fn correction_texts(question: &Question) -> Vec<&str> {
    let mut texts = student_texts(question);
    texts.extend(question.options.iter().map(|o| o.explanation.as_str()));
    texts.push(question.rule.as_str());
    texts.push(question.course_ref.as_str());
    texts
}

/// What the preview shows of the question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewTab {
    Question,
    Correction,
}

/// The preview's own state: the screen, the theme, the tab, and the answers ticked in it.
#[derive(Clone, Copy, PartialEq)]
pub struct PreviewState {
    pub phone: Signal<bool>,
    /// The theme picked for the preview; `None` follows the Studio's.
    pub dark: Signal<Option<bool>>,
    pub tab: Signal<PreviewTab>,
    /// The answers ticked in the preview, by option id, with the question they belong to.
    pub picked: Signal<(String, Vec<String>)>,
    /// The Studio's theme, followed until the preview picks its own.
    pub studio_dark: Signal<bool>,
}

impl PreviewState {
    fn is_dark(&self) -> bool {
        (self.dark)().unwrap_or_else(|| (self.studio_dark)())
    }
}

/// The preview's state, created once per Studio.
pub fn use_preview(studio_dark: Signal<bool>) -> PreviewState {
    PreviewState {
        phone: use_signal(|| false),
        dark: use_signal(|| None),
        tab: use_signal(|| PreviewTab::Question),
        picked: use_signal(|| (String::new(), Vec::new())),
        studio_dark,
    }
}

/// The answers the correction tab shows as the student's: those ticked in the preview, else a
/// wrong one when there is one, so the explanations of a mistake show too.
pub fn shown_answers(question: &Question, picked: &(String, Vec<String>)) -> Vec<String> {
    if picked.0 == question.id && !picked.1.is_empty() {
        return picked
            .1
            .iter()
            .filter(|id| question.option(id).is_some())
            .cloned()
            .collect();
    }
    question
        .options
        .iter()
        .find(|o| !o.is_correct)
        .or_else(|| question.options.first())
        .map(|o| vec![o.id.clone()])
        .unwrap_or_default()
}

/// A tick in the preview, as the player would record it: one answer for a single-answer
/// question, any number otherwise.
fn toggle(question: &Question, picked: &mut (String, Vec<String>), option: String) {
    if picked.0 != question.id {
        *picked = (question.id.clone(), Vec::new());
    }
    let selected = &mut picked.1;
    if question.is_multiple() {
        if let Some(k) = selected.iter().position(|id| *id == option) {
            selected.remove(k);
        } else {
            selected.push(option);
        }
    } else {
        *selected = vec![option];
    }
}

pub fn question_preview(
    studio: &Studio,
    question: &Question,
    index: usize,
    t: &'static Texts,
    state: PreviewState,
) -> Element {
    let PreviewState {
        mut phone,
        mut dark,
        mut tab,
        mut picked,
        ..
    } = state;
    let paper = &studio.project.paper;
    let tokens = tokens(question);
    let correction = tab() == PreviewTab::Correction;
    let formulas = if correction {
        formulas(&correction_texts(question))
    } else {
        formulas(&student_texts(question))
    };
    let content = Content {
        paper,
        media: studio.media_urls(),
        tokens: &tokens,
        formulas: &formulas,
    };
    let ticked = {
        let picked = picked.read();
        if picked.0 == question.id {
            picked.1.clone()
        } else {
            Vec::new()
        }
    };
    let item = SessionItem {
        question_id: question.id.clone(),
        option_order: question.options.iter().map(|o| o.id.clone()).collect(),
        selected: ticked,
        ..SessionItem::default()
    };
    // The student's interface speaks the paper's language.
    let student = Lang::from_tag(&paper.lang).texts();
    let view = if correction {
        correction_view(paper, question, index, &picked.read(), student, content)
    } else {
        let tickable = question.clone();
        render::question_view(
            question,
            &item,
            index,
            paper.questions.len(),
            content,
            student,
            EventHandler::new(move |option: String| toggle(&tickable, &mut picked.write(), option)),
            EventHandler::new(|_: ()| {}),
            EventHandler::new(|_: ()| {}),
        )
    };
    let is_dark = state.is_dark();
    let theme = if is_dark { "dark" } else { "light" };
    // Named after what the preview shows now, unlike the Studio's switch: the two are told apart.
    let (theme_label, theme_tip, theme_icon) = if is_dark {
        (t.preview_dark, t.tip_preview_light, Icon::Moon)
    } else {
        (t.preview_light, t.tip_preview_dark, Icon::Sun)
    };
    rsx! {
        section { class: "preview", "aria-label": "{t.preview}",
            div { class: "preview-bar",
                h2 { "{t.preview}" }
                div { class: "segmented preview-tabs", role: "group", "aria-label": "{t.preview_tabs}",
                    button { "aria-pressed": "{!correction}", onclick: move |_| tab.set(PreviewTab::Question), "{t.preview_question}" }
                    button { "aria-pressed": "{correction}", onclick: move |_| tab.set(PreviewTab::Correction), "{t.preview_correction}" }
                }
                div { class: "segmented",
                    IconButton { icon: Icon::Monitor, label: t.preview_computer, tip: t.tip_preview_computer, aria_pressed: "{!phone()}", onclick: move |_| phone.set(false) }
                    IconButton { icon: Icon::Phone, label: t.preview_phone, tip: t.tip_preview_phone, aria_pressed: "{phone()}", onclick: move |_| phone.set(true) }
                }
                // The preview's own theme, not remembered; until picked, it follows the Studio's.
                IconButton { class: "preview-theme", icon: theme_icon, label: theme_label, tip: theme_tip, shown: true,
                    onclick: move |_| dark.set(Some(!is_dark)) }
            }
            p { class: "muted hint",
                if correction { "{t.preview_correction_hint}" } else { "{t.preview_question_hint}" }
            }
            div { class: if phone() { "app preview-frame phone" } else { "app preview-frame" }, "data-theme": "{theme}",
                {view}
            }
        }
    }
}

/// The question's correction as the player shows it once the copy is handed in, numbered as in
/// the paper, with the answers ticked in the preview as the student's and the time the question
/// is planned for as the time spent (no clock ran).
fn correction_view(
    paper: &Paper,
    question: &Question,
    index: usize,
    picked: &(String, Vec<String>),
    student: &'static mcq_player::texts::Texts,
    content: Content<'_>,
) -> Element {
    let selected = shown_answers(question, picked);
    let seconds = question.effective_seconds();
    // Without a limit, the correction compares the time spent with the question's own estimate.
    let full = Paper {
        duration_minutes: 0,
        ..paper.clone()
    };
    let items = full
        .questions
        .iter()
        .map(|q| SessionItem {
            question_id: q.id.clone(),
            option_order: q.options.iter().map(|o| o.id.clone()).collect(),
            selected: if q.id == question.id {
                selected.clone()
            } else {
                Vec::new()
            },
            seconds_spent: seconds,
            ..SessionItem::default()
        })
        .collect();
    let session = Session {
        items,
        ..Session::default()
    };
    let answers = [Answer {
        question_id: question.id.clone(),
        selected,
        seconds_spent: seconds,
        reported: false,
    }];
    let result = mcq_grade::grade(&full, &answers, 0, TimeExtension::None);
    let review =
        mcq_player::review::question_review(&full, &session, &result, index, student, content);
    rsx! {
        section { class: "review", lang: (!paper.lang.is_empty()).then(|| paper.lang.clone()),
            {review}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mcq_model::AnswerOption;

    fn question(multiple: bool) -> Question {
        let option = |k: usize, correct: bool| AnswerOption {
            id: format!("q-o{k}"),
            text: format!("Answer {k}"),
            is_correct: correct,
            explanation: String::new(),
        };
        Question {
            id: "q".into(),
            options: vec![option(1, true), option(2, multiple), option(3, false)],
            ..Question::default()
        }
    }

    #[test]
    fn the_correction_shows_a_mistake_until_answers_are_ticked() {
        let q = question(false);
        let none = (String::new(), Vec::new());
        assert_eq!(shown_answers(&q, &none), ["q-o2"]);
        let mut picked = none;
        toggle(&q, &mut picked, "q-o1".into());
        toggle(&q, &mut picked, "q-o3".into());
        assert_eq!(shown_answers(&q, &picked), ["q-o3"], "one answer at a time");
        let q = question(true);
        toggle(&q, &mut picked, "q-o1".into());
        toggle(&q, &mut picked, "q-o2".into());
        assert_eq!(shown_answers(&q, &picked), ["q-o3", "q-o1", "q-o2"]);
        toggle(&q, &mut picked, "q-o3".into());
        assert_eq!(shown_answers(&q, &picked), ["q-o1", "q-o2"]);
    }
}
