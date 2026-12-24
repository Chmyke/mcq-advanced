//! The Write space, as on the validated board: the questions by theme with the validator's state,
//! the selected question in the middle (type, statement blocks, answers, advice), the student
//! preview under it.

use dioxus::prelude::*;
use mcq_edit::ops::{IdError, Kind};
use mcq_model::{Block, Issue, Level, MediaKind, Paper, Question, Severity};
use mcq_player::icon::{Glyph, Icon, IconButton, IconFile, IconMenu};
use mcq_player::markdown;

use crate::class_stats::{self, ClassResults};
use crate::preview::PreviewState;
use crate::state::{self, FORMULA_PALETTE, Field, Part, Space, Studio, Tone};
use crate::texts::{Lang, Texts, fill};
use crate::{actions, preview};

/// The value of the theme menu's last entry, which creates a theme. Not a valid theme id: ids
/// never start with a dash.
const NEW_THEME: &str = "-new-theme";

/// Where every check is listed, for the validator's links that have no guide section.
pub const RULES_GUIDE: &str = "https://github.com/Chmyke/mcq-advanced/blob/main/docs/lint-rules.md";

/// The website's "Writing a good test" guide, per interface language.
const WRITING_GUIDE_EN: &str = "https://mickaelmancini.com/mcq-advanced/en/guide/";
const WRITING_GUIDE_FR: &str = "https://mickaelmancini.com/mcq-advanced/guide/";

/// The website's tutorial, "my first quiz in five minutes", per interface language.
const TUTORIAL_EN: &str = "https://mickaelmancini.com/mcq-advanced/en/tutorial/";
const TUTORIAL_FR: &str = "https://mickaelmancini.com/mcq-advanced/tutorial/";

/// The writing guide in the interface language.
pub fn guide_link(lang: Lang) -> &'static str {
    match lang {
        Lang::Fr => WRITING_GUIDE_FR,
        Lang::En => WRITING_GUIDE_EN,
    }
}

/// The tutorial in the interface language.
pub fn tutorial_link(lang: Lang) -> &'static str {
    match lang {
        Lang::Fr => TUTORIAL_FR,
        Lang::En => TUTORIAL_EN,
    }
}

/// The writing advice the guide explains, each at the anchor named after its code
/// (`LENGTH_BIAS` at `#length-bias`): every warning of docs/lint-rules.md that is about writing,
/// not reading the file. The website's check (tools/check-mcq-advanced.py) holds the same list.
pub const GUIDE_CODES: [&str; 24] = [
    "MISSING_QUESTION",
    "VAGUE_STEM",
    "NEGATIVE_STEM",
    "TOO_MANY_OPTIONS",
    "META_OPTION",
    "LENGTH_BIAS",
    "LENGTH_RANK_BIAS",
    "ANSWER_POSITION_BIAS",
    "NO_EXPLANATION",
    "PARTIAL_EXPLANATION",
    "NO_RULE",
    "NO_COURSE_REF",
    "DUPLICATE_QUESTION",
    "LEVEL_MISSING",
    "TOO_MUCH_RECALL",
    "NOT_ENOUGH_APPLY",
    "EMPTY_THEME",
    "THIN_THEME",
    "TOO_LONG",
    "DURATION_MISMATCH",
    "MEDIA_WITHOUT_ALT",
    "HEAVY_MEDIA",
    "HEAVY_PAPER",
    "STRAY_DOLLAR",
];

/// Where a validator code is explained: its section of the writing guide, in the interface
/// language, or the list of every check.
pub fn rule_link(code: &str, lang: Lang) -> String {
    if !GUIDE_CODES.contains(&code) {
        return RULES_GUIDE.to_string();
    }
    let guide = guide_link(lang);
    format!("{guide}#{}", code.to_ascii_lowercase().replace('_', "-"))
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

/// How a finding is drawn: its class, its word and its icon. Advice is told apart from warnings
/// by colour, word and shape, so a question to enrich never reads as a question at fault.
fn tone_look(tone: Tone, t: &Texts) -> (&'static str, &'static str, Icon) {
    match tone {
        Tone::Error => ("error", t.severity_error, Icon::Close),
        Tone::Warning => ("warning", t.severity_warning, Icon::Warning),
        Tone::Advice => ("advice", t.severity_advice, Icon::Info),
        Tone::Info => ("info", t.severity_info, Icon::Info),
    }
}

/// Where the setting that announces the number of right answers lives (Settings, Exam).
pub const ANSWER_COUNT_FIELD: &str = "p-answer-count";

/// One finding as the list shows it.
struct IssueRow {
    place: String,
    class: &'static str,
    label: &'static str,
    icon: Icon,
    code: &'static str,
    message: String,
    link: String,
    /// The finding is about several right answers: the setting is one click away.
    answer_count: bool,
}

/// The validator's findings; `places` names where each one is, for the findings about the
/// whole paper. With the Studio, a finding about a setting offers to open it.
pub fn issue_list(
    issues: &[&Issue],
    t: &'static Texts,
    places: Option<&Paper>,
    studio: Option<Signal<Studio>>,
) -> Element {
    if issues.is_empty() {
        return rsx! { p { class: "ok-note", "{t.no_issue}" } };
    }
    let rows: Vec<IssueRow> = issues
        .iter()
        .map(|issue| {
            let (class, label, icon) = tone_look(state::tone(issue), t);
            IssueRow {
                place: places.map_or(String::new(), |paper| t.place(&issue.location, paper)),
                class,
                label,
                icon,
                code: issue.code,
                message: t.form_issue(issue),
                link: rule_link(issue.code, t.lang),
                answer_count: studio.is_some() && issue.code == "MULTIPLE_CORRECT_OPTIONS",
            }
        })
        .collect();
    rsx! {
        ul { class: "issues",
            for (k, row) in rows.into_iter().enumerate() {
                li { key: "{k}", class: "issue {row.class}",
                    span { class: "issue-level", Glyph { icon: row.icon } "{row.label}" }
                    span { "{row.place}{row.message} " }
                    // The code is for whoever helps the teacher: in the tip, not in the sentence.
                    a { class: "issue-code", href: "{row.link}", target: "_blank", rel: "noopener", title: "{row.code}", "{t.why}" }
                    if let Some(mut studio) = studio.filter(|_| row.answer_count) {
                        button { class: "link issue-setting",
                            onclick: move |_| {
                                studio.write().space = Space::Settings;
                                focus_field(ANSWER_COUNT_FIELD);
                            },
                            "{t.answer_count_link}"
                        }
                    }
                }
            }
        }
    }
}

/// Puts the keyboard on a field once the screen holding it is drawn, and scrolls it into view.
pub fn focus_field(id: &'static str) {
    let eval = document::eval(
        "const id = await dioxus.recv(); \
         setTimeout(() => { const el = document.getElementById(id); \
         const fold = el && el.closest('details'); if (fold) fold.open = true; \
         if (el) { el.scrollIntoView({ block: 'center' }); el.focus(); } }, 50);",
    );
    let _ = eval.send(id);
}

pub fn write_space(
    studio: Signal<Studio>,
    t: &'static Texts,
    recording: Signal<bool>,
    notice: Signal<Option<String>>,
    preview: PreviewState,
    class: Option<&ClassResults>,
) -> Element {
    let s = studio.read();
    let issues = s.issues();
    rsx! {
        div { class: "write",
            {question_list(studio, &s, &issues, t)}
            div { class: "workspace",
                match s.selected_question() {
                    Some(question) => question_editor(studio, &s, question, &issues, t, recording, notice, preview, class),
                    None => rsx! { p { class: "card muted", "{t.empty_paper}" } },
                }
            }
        }
    }
}

/// One line of the question list.
struct ListItem {
    /// Position in the paper, from 0.
    n: usize,
    id: String,
    text: String,
    class: &'static str,
    label: &'static str,
}

fn question_list(
    mut studio: Signal<Studio>,
    s: &Studio,
    issues: &[Issue],
    t: &'static Texts,
) -> Element {
    let paper = &s.project.paper;
    let selected = s.selected.clone().unwrap_or_default();
    let mut groups: Vec<(String, String)> = paper
        .themes
        .iter()
        .map(|th| (th.id.clone(), th.title.clone()))
        .collect();
    if paper.questions.iter().any(|q| q.theme_id.is_empty()) {
        groups.insert(0, (String::new(), "?".to_string()));
    }
    let groups: Vec<(String, String, Vec<ListItem>)> = groups
        .into_iter()
        .map(|(id, title)| {
            let items = paper
                .questions
                .iter()
                .enumerate()
                .filter(|(_, q)| q.theme_id == id)
                .map(|(n, q)| {
                    let mine = state::issues_for(paper, issues, &q.id);
                    let (class, label) = match state::worst(&mine) {
                        Some(Severity::Error) => ("dot error", t.state_error),
                        Some(_) => ("dot warning", t.state_warning),
                        None => ("dot ok", t.state_ok),
                    };
                    let text = match state::summary(q, 70) {
                        s if s.is_empty() => t.no_statement.to_string(),
                        s => s,
                    };
                    ListItem {
                        n,
                        id: q.id.clone(),
                        text,
                        class,
                        label,
                    }
                })
                .collect();
            (id, title, items)
        })
        .collect();
    let over = s.drag.as_ref().and_then(|d| d.over.clone());
    let renaming = s.renaming_theme.clone();
    let legend = [
        ("dot ok", t.state_ok),
        ("dot warning", t.state_warning),
        ("dot error", t.state_error),
    ];
    rsx! {
        nav { class: "question-list", "aria-label": "{t.questions}",
            for (theme_id, title, items) in groups {
                section {
                    key: "{theme_id}",
                    class: if over.as_deref() == Some(theme_id.as_str()) { "theme-group drop-target" } else { "theme-group" },
                    // A question dropped on the group goes to the end of its theme; the
                    // questions themselves catch the drops that land on them.
                    ondragover: {
                        let theme_id = theme_id.clone();
                        move |e: DragEvent| {
                            if !theme_id.is_empty() && studio.peek().drag.is_some() {
                                e.prevent_default();
                                studio.write().drag_over(&theme_id);
                            }
                        }
                    },
                    ondrop: {
                        let theme_id = theme_id.clone();
                        move |e: DragEvent| {
                            e.prevent_default();
                            studio.write().drop_question(&theme_id, None);
                        }
                    },
                    div { class: "theme-head",
                        if renaming.as_deref() == Some(theme_id.as_str()) {
                            ThemeName { key: "{theme_id}", studio, theme_id: theme_id.clone(), title: title.clone(), label: t.theme_title }
                        } else {
                            h2 {
                                title: if theme_id.is_empty() { "" } else { t.tip_rename_theme },
                                ondoubleclick: {
                                    let theme_id = theme_id.clone();
                                    move |_| if !theme_id.is_empty() { studio.write().renaming_theme = Some(theme_id.clone()) }
                                },
                                "{title}"
                            }
                        }
                        if !theme_id.is_empty() && renaming.as_deref() != Some(theme_id.as_str()) {
                            IconButton {
                                icon: Icon::Pen, label: t.rename_theme, tip: t.tip_rename_theme,
                                onclick: {
                                    let theme_id = theme_id.clone();
                                    move |_| studio.write().renaming_theme = Some(theme_id.clone())
                                },
                            }
                        }
                        // A theme emptied by moving its questions away goes where it is seen.
                        if !theme_id.is_empty() && items.is_empty() {
                            IconButton {
                                icon: Icon::Trash, label: t.delete, tip: t.remove_theme,
                                onclick: {
                                    let theme_id = theme_id.clone();
                                    move |_| studio.write().remove_theme(&theme_id)
                                },
                            }
                        }
                        if !theme_id.is_empty() {
                            IconButton {
                                class: "add-question labelled", icon: Icon::Plus, label: t.add_question, tip: t.tip_add_question, shown: true,
                                onclick: {
                                    let theme_id = theme_id.clone();
                                    move |_| {
                                        studio.write().add_question(&theme_id);
                                        to_top();
                                    }
                                },
                            }
                        }
                    }
                    ol {
                        for ListItem { n, id, text, class, label } in items {
                            li {
                                key: "{id}",
                                ondrop: {
                                    let (theme_id, id) = (theme_id.clone(), id.clone());
                                    move |e: DragEvent| {
                                        e.prevent_default();
                                        e.stop_propagation();
                                        studio.write().drop_question(&theme_id, Some(&id));
                                    }
                                },
                                button {
                                    class: if id == selected { "q-item current" } else { "q-item" },
                                    "aria-current": if id == selected { "true" } else { "false" },
                                    draggable: "true",
                                    title: t.drag_question,
                                    ondragstart: {
                                        let id = id.clone();
                                        move |e: DragEvent| {
                                            // Firefox only starts a drag that carries data; a
                                            // private type keeps text fields from taking it.
                                            let data = e.data_transfer();
                                            let _ = data.set_data("application/x-mcq-question", &id);
                                            data.set_effect_allowed("move");
                                            studio.write().start_drag(&id);
                                        }
                                    },
                                    ondragend: move |_| studio.write().end_drag(),
                                    onclick: {
                                        let id = id.clone();
                                        move |_| {
                                            studio.write().select(&id);
                                            to_top();
                                        }
                                    },
                                    span { class: "q-num", "{n + 1}" }
                                    span { class: "q-text", "{text}" }
                                    span { class: "{class}", title: "{label}",
                                        span { class: "sr-only", "{label}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            // What the shapes mean, once, under the list; the advice never marks a question.
            ul { class: "list-legend", "aria-label": "{t.list_legend}",
                for (class, label) in legend {
                    li { key: "{class}", span { class: "{class}", "aria-hidden": "true" } "{label}" }
                }
            }
        }
    }
}

/// A theme's name being edited in place in the list: typed changes apply at once, Enter or
/// leaving the field ends the edit.
#[component]
fn ThemeName(
    mut studio: Signal<Studio>,
    theme_id: String,
    title: String,
    label: &'static str,
) -> Element {
    rsx! {
        input {
            class: "theme-name", r#type: "text", value: "{title}", "aria-label": "{label}",
            onmounted: move |e: MountedEvent| async move { let _ = e.set_focus(true).await; },
            oninput: move |e: FormEvent| studio.write().rename_theme(&theme_id, &e.value()),
            onkeydown: move |e: KeyboardEvent| if matches!(e.key(), Key::Enter | Key::Escape) { studio.write().renaming_theme = None },
            onblur: move |_| studio.write().renaming_theme = None,
        }
    }
}

/// The key of an answer row in the editor: a new row, so a new box, for another question or
/// another kind of question.
pub fn answer_key(question_id: &str, kind: Kind, index: usize) -> String {
    format!("{question_id}-{kind:?}-{index}")
}

/// Another question or another space opens at its top, not where the previous one was scrolled.
pub fn to_top() {
    let _ = document::eval("setTimeout(() => window.scrollTo(0, 0), 0);");
}

/// The label of a field the student reads in the correction, with that said quietly after it.
fn student_label(field: &str, name: &str, t: &Texts) -> Element {
    rsx! {
        div { class: "field-label",
            label { r#for: "{field}", "{name}" span { class: "who-sees", ", {t.student_sees}" } }
        }
    }
}

/// The label of a field no student ever sees.
pub fn private_label(field: &str, name: &str, t: &Texts) -> Element {
    rsx! {
        div { class: "field-label",
            label { r#for: "{field}", "{name}" }
            span { class: "who-sees", Glyph { icon: Icon::Lock } " {t.private}" }
        }
    }
}

/// The field the caret was last in, as the page recorded it on leaving it (`KEYS_SCRIPT`):
/// its question, its `data-field` name and the selection, in UTF-16 units.
const LAST_FIELD: &str = "const f = window.mcqLastField; \
     return f ? [f.question, f.field, f.start, f.end] : null;";

/// Inserts a formula of the palette where the caret was in the open question, then puts the
/// caret back after it. Without such a field, the formula ends the statement.
async fn insert_from_palette(mut studio: Signal<Studio>, id: String, latex: &'static str) {
    let last = document::eval(LAST_FIELD)
        .join::<Option<(String, String, usize, usize)>>()
        .await
        .ok()
        .flatten();
    let target = last.and_then(|(question, field, start, end)| {
        (question == id)
            .then(|| Field::parse(&field))
            .flatten()
            .map(|field| (field, start, end))
    });
    let caret = studio.write().insert_formula(&id, target, latex);
    if let (Some((field, _, _)), Some(caret)) = (target, caret) {
        let eval = document::eval(
            "const [field, caret] = await dioxus.recv(); \
             setTimeout(() => { const el = document.querySelector(`[data-field=\"${CSS.escape(field)}\"]`); \
             if (el) { el.focus(); el.setSelectionRange(caret, caret); } }, 30);",
        );
        let _ = eval.send((field.name(), caret));
    }
}

#[allow(clippy::too_many_arguments)] // WHY: one screen of one question; grouping would only rename.
fn question_editor(
    mut studio: Signal<Studio>,
    s: &Studio,
    question: &Question,
    issues: &[Issue],
    t: &'static Texts,
    recording: Signal<bool>,
    notice: Signal<Option<String>>,
    preview: PreviewState,
    class: Option<&ClassResults>,
) -> Element {
    let paper = &s.project.paper;
    let id = question.id.clone();
    let index = paper.questions.iter().position(|q| q.id == id).unwrap_or(0);
    let kind = s.kind(question);
    let mine = state::issues_for(paper, issues, &id);
    // A question not yet written gets no list of errors: it would only say it is empty.
    let untouched = state::is_untouched(question);
    let themes: Vec<(String, String)> = paper
        .themes
        .iter()
        .map(|th| (th.id.clone(), th.title.clone()))
        .collect();
    let level = level_number(question.level);
    let seconds = if question.estimated_seconds > 0 {
        question.estimated_seconds.to_string()
    } else {
        String::new()
    };
    // The time the level gives, shown where an empty field would leave it to guess.
    let level_seconds = question.level.default_seconds();
    let seconds_auto = fill(t.seconds_auto, &[("s", level_seconds.to_string())]);
    let kinds = [
        (Kind::Single, t.kind_single),
        (Kind::Multiple, t.kind_multiple),
        (Kind::TrueFalse, t.kind_true_false),
    ];
    let preview = preview::question_preview(s, question, index, t, preview);
    let results = class.and_then(|c| class_stats::for_question(c, question));
    let qid = id.clone();
    let blocks = question.body.len();
    let has_formula = question
        .body
        .iter()
        .any(|b| matches!(b, Block::Text(text) if text.contains('$')));
    // What most questions leave as it is, open when this one says something there.
    let more_open = !question.rule.is_empty()
        || !question.course_ref.is_empty()
        || level > 0
        || question.estimated_seconds > 0;
    rsx! {
        article { class: "editor card", "aria-labelledby": "editor-title",
            header { class: "editor-head",
                h1 { id: "editor-title", "{t.question} {index + 1}" }
                label { class: "editor-theme", r#for: "q-theme", span { "{t.theme}" }
                    select {
                        id: "q-theme",
                        onchange: { let id = id.clone(); move |e: FormEvent| {
                            let value = e.value();
                            if value == NEW_THEME {
                                studio.write().new_theme_for(&id, t.new_theme);
                            } else {
                                studio.write().set_question_theme(&id, &value);
                            }
                        } },
                        for (theme_id, title) in themes {
                            option { key: "{theme_id}", value: "{theme_id}", selected: theme_id == question.theme_id, "{title}" }
                        }
                        option { key: "{NEW_THEME}", value: NEW_THEME, "{t.new_theme_option}" }
                    }
                }
                div { class: "editor-actions",
                    IconButton { icon: Icon::ArrowUp, label: t.move_up, tip: t.tip_question_up, onclick: { let id = id.clone(); move |_| studio.write().move_question(&id, true) } }
                    IconButton { icon: Icon::ArrowDown, label: t.move_down, tip: t.tip_question_down, onclick: { let id = id.clone(); move |_| studio.write().move_question(&id, false) } }
                    IconButton { icon: Icon::Copy, label: t.duplicate, tip: t.tip_duplicate, onclick: { let id = id.clone(); move |_| studio.write().duplicate_question(&id) } }
                    IconButton { class: "danger", icon: Icon::Trash, label: t.delete, tip: t.tip_delete, onclick: { let id = id.clone(); move |_| studio.write().remove_question(&id) } }
                }
            }
            section { class: "statement", "aria-labelledby": "statement-title",
                div { class: "statement-bar",
                    h2 { id: "statement-title", "{t.statement}" }
                    // Each button says what it adds, at every width: they are not obvious icons.
                    div { class: "toolbar labelled",
                        IconButton { icon: Icon::Text, label: t.add_text, tip: t.tip_add_text, shown: true, onclick: { let id = id.clone(); move |_| studio.write().add_text_block(&id) } }
                        IconButton { icon: Icon::Braces, label: t.add_code, tip: t.tip_add_code, shown: true, onclick: { let id = id.clone(); move |_| {
                            let lang = studio.read().project.paper.questions.iter().flat_map(|q| q.code_blocks()).last().map(|c| c.language.clone()).unwrap_or_default();
                            studio.write().add_code_block(&id, &lang);
                        } } }
                        IconMenu { icon: Icon::Sigma, label: t.add_formula, tip: t.tip_add_formula, shown: true,
                            for (k, latex) in FORMULA_PALETTE.into_iter().enumerate() {
                                button { key: "{k}",
                                    onclick: { let id = id.clone(); move |_| insert_from_palette(studio, id.clone(), latex) },
                                    "{t.palette[k]}"
                                }
                            }
                            button { class: "menu-separated", onclick: { let id = id.clone(); move |_| studio.write().add_formula_block(&id) }, "{t.formula_line}" }
                            p { class: "muted small-text menu-note", "{t.formula_hint}" }
                        }
                        IconFile { icon: Icon::Image, label: t.add_media, tip: t.tip_add_media, multiple: true, shown: true,
                            accept: "image/*,audio/*,video/*",
                            onchange: { let id = id.clone(); move |e: FormEvent| {
                                let id = id.clone();
                                async move {
                                    for file in e.files() {
                                        if let Ok(bytes) = file.read_bytes().await {
                                            actions::add_media(studio, notice, t, &id, &file.name(), bytes.to_vec());
                                        }
                                    }
                                }
                            } },
                        }
                        if recording() {
                            IconButton { class: "recording", icon: Icon::Stop, label: t.stop, tip: t.stop_recording, shown: true, onclick: move |_| actions::stop_recording() }
                        } else {
                            IconButton { icon: Icon::Mic, label: t.record, tip: t.tip_record, shown: true, onclick:{ let id = id.clone(); move |_| actions::start_recording(studio, recording, notice, t, id.clone()) } }
                        }
                    }
                }
                for (k, block) in question.body.iter().enumerate() {
                    div { key: "{k}", class: "block",
                        {block_editor(studio, s, &id, k, block, t)}
                        // A single block has nowhere to go: a plain statement stays a plain field.
                        if blocks > 1 || !matches!(block, Block::Text(_)) { div { class: "block-actions",
                            IconButton { icon: Icon::ArrowUp, label: t.move_up, tip: t.block_up, onclick: { let id = id.clone(); move |_| studio.write().move_block(&id, k, true) } }
                            IconButton { icon: Icon::ArrowDown, label: t.move_down, tip: t.block_down, onclick: { let id = id.clone(); move |_| studio.write().move_block(&id, k, false) } }
                            IconButton { icon: Icon::Close, label: t.remove, tip: t.block_remove, onclick: { let id = id.clone(); move |_| studio.write().remove_block(&id, k) } }
                        } }
                    }
                }
                // How to write one, as soon as there is one to write.
                if has_formula { p { class: "muted hint", "{t.formula_hint}" } }
            }

            section { class: "answers", "aria-labelledby": "answers-title",
                div { class: "statement-bar",
                    h2 { id: "answers-title", "{t.answers}" }
                div { class: "segmented kinds", role: "group", "aria-label": "{t.kind_label}",
                    for (k, label) in kinds {
                        button {
                            key: "{label}",
                            "aria-pressed": "{kind == k}",
                            onclick: { let id = id.clone(); move |_| studio.write().set_kind(&id, k) },
                            "{label}"
                        }
                    }
                }
                }
                p { class: "muted hint", if kind == Kind::Multiple { "{t.answers_hint}" } else { "{t.answers_hint_single}" } }
                // WHY the key names the question and its kind: a reused box that changes from
                // checkbox to radio, or joins another question's radio group, is unchecked by the
                // browser behind the model's back, and the next click then removes a right answer.
                for (k, option, letter) in question.options.iter().enumerate().map(|(k, o)| (k, o, mcq_player::render::option_key(k))) {
                    div { key: "{answer_key(&id, kind, k)}", class: if option.is_correct { "answer correct" } else { "answer" },
                        input {
                            r#type: if kind == Kind::Multiple { "checkbox" } else { "radio" },
                            name: "correct-{id}",
                            checked: option.is_correct,
                            "aria-label": "{t.correct} {letter}",
                            onclick: { let id = id.clone(); move |_| studio.write().toggle_correct(&id, k) },
                        }
                        div { class: "answer-texts",
                            input {
                                r#type: "text", class: "answer-text",
                                "data-field": "{Field::Answer(k).name()}", "data-question": "{qid}",
                                "aria-label": "{t.answer_placeholder} {letter}",
                                placeholder: "{t.answer_placeholder} {letter}",
                                value: "{option.text}",
                                oninput: { let id = id.clone(); move |e: FormEvent| studio.write().edit_question(&id, Part::Answer(state::letter(k)), |q| q.options[k].text = e.value()) },
                            }
                            label { class: "sr-only", r#for: "x-{id}-{k}", "{t.explanation} {letter}, {t.student_sees}" }
                            textarea {
                                id: "x-{id}-{k}", class: "explanation-text", rows: "1",
                                "data-field": "{Field::Explanation(k).name()}", "data-question": "{qid}",
                                placeholder: "{t.explanation_why}",
                                value: "{option.explanation}",
                                oninput: { let id = id.clone(); move |e: FormEvent| studio.write().edit_question(&id, Part::Explanation(state::letter(k)), |q| q.options[k].explanation = e.value()) },
                            }
                        }
                        div { class: "block-actions",
                            IconButton { icon: Icon::ArrowUp, label: t.move_up, tip: t.tip_answer_up, onclick: { let id = id.clone(); move |_| studio.write().move_option(&id, k, true) } }
                            IconButton { icon: Icon::ArrowDown, label: t.move_down, tip: t.tip_answer_down, onclick: { let id = id.clone(); move |_| studio.write().move_option(&id, k, false) } }
                            IconButton { icon: Icon::Close, label: t.remove, tip: t.remove_answer, onclick: { let id = id.clone(); move |_| studio.write().remove_option(&id, k) } }
                        }
                    }
                }
                if kind != Kind::TrueFalse {
                    IconButton { icon: Icon::Plus, label: t.add_answer, tip: t.tip_add_answer, shown: true, onclick: { let id = id.clone(); move |_| studio.write().add_option(&id) } }
                }
            }

            Fold { key: "more-{id}", open: more_open, summary: t.more,
                div { class: "fields wide",
                    div { class: "field",
                        {student_label("q-rule", t.rule, t)}
                        textarea { id: "q-rule", rows: "2", value: "{question.rule}", placeholder: "{t.rule_placeholder}",
                            "data-field": "{Field::Rule.name()}", "data-question": "{qid}",
                            oninput: { let id = id.clone(); move |e: FormEvent| studio.write().edit_question(&id, Part::Rule, |q| q.rule = e.value().replace('\n', " ")) } }
                    }
                    div { class: "field",
                        {student_label("q-review", t.review, t)}
                        input { id: "q-review", r#type: "text", value: "{question.course_ref}", placeholder: "{t.review_placeholder}",
                            oninput: { let id = id.clone(); move |e: FormEvent| studio.write().edit_question(&id, Part::Revise, |q| q.course_ref = e.value()) } }
                    }
                }
                div { class: "fields",
                    div { class: "field",
                        label { r#for: "q-level", title: "{t.level_hint}", "{t.level}" }
                        select {
                            id: "q-level", title: "{t.level_hint}", "aria-describedby": "q-level-hint",
                            onchange: { let id = id.clone(); move |e: FormEvent| {
                                let level = e.value().parse().ok().and_then(Level::from_number).unwrap_or_default();
                                studio.write().edit_question(&id, Part::Level, |q| q.level = level);
                            } },
                            for (n, label) in t.levels.iter().enumerate() {
                                option { key: "{n}", value: "{n}", selected: n as u32 == level, "{label}" }
                            }
                        }
                        // Bloom's levels are not every teacher's words: what they mean, in a line.
                        p { id: "q-level-hint", class: "muted small-text", "{t.level_short}" }
                    }
                    div { class: "field narrow",
                        label { r#for: "q-seconds", "{t.seconds}" }
                        input {
                            id: "q-seconds", r#type: "number", min: "0", placeholder: "{level_seconds}", value: "{seconds}",
                            "aria-describedby": "q-seconds-hint",
                            oninput: { let id = id.clone(); move |e: FormEvent| {
                                let seconds = e.value().trim().parse().unwrap_or(0);
                                studio.write().edit_question(&id, Part::Time, |q| q.estimated_seconds = seconds);
                            } },
                        }
                        p { id: "q-seconds-hint", class: "muted small-text", "{seconds_auto}" }
                    }
                }
                div { class: "fields",
                    IdField { key: "{id}", studio, id: id.clone(), t_id: t.id, t_empty: t.id_empty, t_bad: t.id_bad, t_taken: t.id_taken }
                }
            }

            section { class: "advice", "aria-labelledby": "advice-title",
                h2 { id: "advice-title", "{t.validator}" }
                // Read out when the count changes, not at every keystroke: the list itself is not live.
                if untouched {
                    p { class: "muted", "{t.untouched_hint}" }
                } else {
                    p { class: "sr-only", role: "status", "{t.issue_count(&mine)}" }
                    {issue_list(&mine, t, None, Some(studio))}
                }
            }
            if let Some(results) = results {
                {class_results(question, &results, t)}
            }
        }
        {preview}
    }
}

fn block_editor(
    mut studio: Signal<Studio>,
    s: &Studio,
    id: &str,
    k: usize,
    block: &Block,
    t: &'static Texts,
) -> Element {
    let id = id.to_string();
    match block {
        Block::Text(text) => rsx! {
            div { class: "block-body",
                label { r#for: "b-{k}", class: "sr-only", "{t.text_block}" }
                textarea {
                    id: "b-{k}", rows: "3", value: "{text}",
                    placeholder: if k == 0 { t.statement_placeholder } else { "" },
                    "data-field": "{Field::Block(k).name()}", "data-question": "{id}",
                    oninput: move |e| studio.write().edit_question(&id, Part::Statement, |q| if let Some(Block::Text(text)) = q.body.get_mut(k) { *text = e.value() }),
                }
            }
        },
        Block::Code(code) => {
            let lines: Vec<String> = code.highlighted_lines.iter().map(u32::to_string).collect();
            let lines = lines.join(",");
            let rows = code.source.lines().count().max(2) + 1;
            let (id_a, id_b) = (id.clone(), id.clone());
            rsx! {
                div { class: "block-body",
                    span { class: "block-label", "{t.code_block}" }
                    div { class: "code-meta",
                        label { "{t.language}"
                            input { r#type: "text", class: "mono", value: "{code.language}", placeholder: "cs, cpp, python...",
                                oninput: move |e| studio.write().edit_question(&id_a, Part::Code, |q| if let Some(Block::Code(c)) = q.body.get_mut(k) { c.language = e.value().trim().to_string() }) }
                        }
                        label { "{t.highlighted_lines}"
                            input { r#type: "text", class: "mono", value: "{lines}", placeholder: "3,5-6",
                                onchange: move |e| studio.write().edit_question(&id_b, Part::Code, |q| if let Some(Block::Code(c)) = q.body.get_mut(k) { c.highlighted_lines = mcq_format::line_ranges(&e.value()) }) }
                        }
                    }
                    textarea {
                        class: "mono code-text", rows: "{rows}", spellcheck: "false", value: "{code.source}",
                        "aria-label": "{t.code_block}",
                        oninput: move |e| studio.write().edit_question(&id, Part::Code, |q| if let Some(Block::Code(c)) = q.body.get_mut(k) { c.source = e.value().replace('\t', "    ").trim_end_matches('\n').to_string() }),
                    }
                }
            }
        }
        Block::Media(media) => {
            let src = s.media_urls().get(&media.path).cloned().unwrap_or_default();
            let path = media.path.clone();
            let alt = media.alt.clone();
            rsx! {
                div { class: "block-body media-block",
                    match media.kind {
                        MediaKind::Image => rsx! { img { class: "thumb", src: "{src}", alt: "{alt}" } },
                        MediaKind::Audio => rsx! { audio { controls: true, src: "{src}" } },
                        MediaKind::Video => rsx! { video { class: "thumb", controls: true, src: "{src}" } },
                    }
                    div { class: "media-meta",
                        span { class: "mono muted", "{path}" }
                        label { r#for: "alt-{k}", "{t.alt_text}" }
                        input { id: "alt-{k}", r#type: "text", value: "{alt}", placeholder: "{t.alt_hint}",
                            oninput: move |e| studio.write().edit_question(&id, Part::Caption, |q| if let Some(Block::Media(m)) = q.body.get_mut(k) { m.alt = e.value() }) }
                    }
                }
            }
        }
    }
}

/// A part folded until asked for, open at first when `open` says it holds something. The browser
/// keeps it as the teacher leaves it: following the content would close it under the caret.
#[component]
fn Fold(open: bool, summary: &'static str, children: Element) -> Element {
    let first = use_hook(|| open);
    rsx! {
        details { class: "advanced", open: first,
            summary { "{summary}" }
            {children}
        }
    }
}

/// The question id, renamed when the field is left, with the reason when it cannot be.
#[component]
fn IdField(
    studio: Signal<Studio>,
    id: String,
    t_id: &'static str,
    t_empty: &'static str,
    t_bad: &'static str,
    t_taken: &'static str,
) -> Element {
    let mut error = use_signal(|| None::<&'static str>);
    let current = id.clone();
    rsx! {
        div { class: "field",
            label { r#for: "q-id", "{t_id}" }
            input {
                id: "q-id", r#type: "text", class: "mono", value: "{id}",
                "aria-invalid": if error().is_some() { "true" } else { "false" },
                "aria-describedby": error().is_some().then_some("q-id-error"),
                onchange: move |e: FormEvent| {
                    let wanted = e.value().trim().to_string();
                    match studio.write().rename_question(&current, &wanted) {
                        Ok(()) => error.set(None),
                        Err(IdError::Empty) => error.set(Some(t_empty)),
                        Err(IdError::BadCharacter) => error.set(Some(t_bad)),
                        Err(IdError::Taken) => error.set(Some(t_taken)),
                    }
                },
            }
            if let Some(message) = error() { p { id: "q-id-error", class: "error small-text", role: "alert", "{message}" } }
        }
    }
}

/// The class's figures for the question, under the validator's advice: what the copies say about
/// the question as written now.
fn class_results(
    question: &Question,
    results: &class_stats::QuestionResults,
    t: &'static Texts,
) -> Element {
    let summary = fill(
        t.class_summary,
        &[
            ("percent", results.percent.to_string()),
            ("asked", results.asked.to_string()),
            ("blank", results.blank.to_string()),
            ("seconds", results.mean_seconds.to_string()),
        ],
    );
    // Each answer as the student saw it: formulas and code drawn, the rest as safe text.
    let texts: Vec<&str> = question.options.iter().map(|o| o.text.as_str()).collect();
    let formulas = preview::formulas(&texts);
    let rows: Vec<(char, String, Option<class_stats::AnswerShare>)> = question
        .options
        .iter()
        .zip(&results.answers)
        .enumerate()
        .map(|(k, (option, share))| {
            let letter = char::from(b'A' + (k % 26) as u8);
            (letter, markdown::inline(&option.text, &formulas), *share)
        })
        .collect();
    let figure = |a: class_stats::AnswerShare| {
        fill(
            t.class_answer,
            &[
                ("percent", a.percent.to_string()),
                ("picked", a.picked.to_string()),
            ],
        )
    };
    let blank_figure = fill(
        t.class_answer,
        &[
            ("percent", results.blank_percent.to_string()),
            ("picked", results.blank.to_string()),
        ],
    );
    rsx! {
        section { class: "class-results", "aria-labelledby": "class-results-title",
            h2 { id: "class-results-title", "{t.class_results}" }
            p { class: "muted", "{summary}" }
            if results.small_cohort { p { class: "muted", "{t.class_small}" } }
            ul { class: "class-answers",
                for (k, (letter, text, share)) in rows.into_iter().enumerate() {
                    li { key: "{k}",
                        span { class: "class-letter", "{letter}" }
                        span { class: "class-text quoted", dangerous_inner_html: "{text}" }
                        match share {
                            Some(a) => rsx! {
                                span { class: if a.correct { "class-bar correct" } else { "class-bar" }, style: "--share: {a.percent}%" }
                                span { class: "class-figure", "{figure(a)}" }
                                if a.correct { span { class: "class-right", Glyph { icon: Icon::Check } " {t.class_correct}" } }
                            },
                            None => rsx! { span { class: "class-figure muted", "{t.class_unmatched}" } },
                        }
                    }
                }
                li { class: "class-blank",
                    span { class: "class-letter" }
                    span { class: "class-text", "{t.class_blank_row}" }
                    span { class: "class-bar blank", style: "--share: {results.blank_percent}%" }
                    span { class: "class-figure", "{blank_figure}" }
                }
            }
        }
    }
}
