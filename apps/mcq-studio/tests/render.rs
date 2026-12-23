//! What a teacher sees in the Studio, rendered to HTML from the fictional sample paper.

use std::cell::RefCell;

use dioxus::prelude::*;
use mcq_edit::Project;
use mcq_publish::{Published, RoomSheet};
use mcq_studio::state::{Part, Space, Studio};
use mcq_studio::texts::{EN, FR};
use mcq_studio::{editor, publish, settings, sheets};

const SAMPLE: &str = include_str!("../../../crates/mcq-format/tests/fixtures/sample.qcm.md");

/// What a test changes in the sample before it is rendered.
type Setup = Box<dyn Fn(&mut Studio)>;

thread_local! {
    static SETUP: RefCell<Option<Setup>> = const { RefCell::new(None) };
}

/// The sample paper with stand-ins for its media files.
fn sample() -> Studio {
    let mut project = Project::default();
    let issues = project.set_source(SAMPLE);
    for path in project.used_media() {
        project.media.insert(path, vec![0]);
    }
    Studio::with_issues(project, issues)
}

#[allow(non_snake_case)]
fn Harness() -> Element {
    let studio = use_signal(|| {
        let mut studio = sample();
        SETUP.with(|s| {
            if let Some(setup) = s.borrow().as_ref() {
                setup(&mut studio);
            }
        });
        studio
    });
    let recording = use_signal(|| false);
    let notice = use_signal(|| None::<String>);
    let dark = use_signal(|| true);
    let preview = mcq_studio::preview::use_preview(dark);
    let identity = use_signal(|| None);
    let done = use_signal(|| None);
    let publishing = use_signal(publish::Publishing::default);
    let space = studio.read().space;
    match space {
        Space::Write => editor::write_space(studio, &EN, recording, notice, preview, None),
        Space::Settings => settings::settings_space(studio, &FR),
        Space::Publish => {
            rsx! { publish::PublishSpace { studio, identity, done, live: use_signal(|| None), correction: use_signal(Default::default), publishing, t: &FR } }
        }
        Space::Correct => rsx! {},
    }
}

/// Renders the Write, Settings or Publish space of the sample after `setup`.
fn render(setup: impl Fn(&mut Studio) + 'static) -> String {
    SETUP.with(|s| *s.borrow_mut() = Some(Box::new(setup)));
    let mut dom = VirtualDom::new(Harness);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn the_list_groups_questions_by_theme_with_their_state() {
    let html = render(|_| {});
    let colours = html.find("Fruit colours").expect("first theme");
    let loops = html.find("Counting loops").expect("second theme");
    assert!(colours < loops, "themes in paper order");
    assert!(html.contains("q-item current"), "{html}");
    // The sample has no error: every question shows a state, none in red.
    // Three questions, and the three shapes of the legend under the list.
    assert_eq!(html.matches("class=\"dot ").count(), 6, "{html}");
    assert!(html.contains("list-legend"), "{html}");
    assert_eq!(
        html.matches("dot error").count(),
        1,
        "the legend alone: {html}"
    );
}

#[test]
fn a_question_dragged_onto_another_theme_changes_theme_and_stays_open() {
    let html = render(|s| {
        s.start_drag("fruit-banana-colour");
        s.drag_over("loops");
    });
    assert!(html.contains("draggable=\"true\""), "{html}");
    assert!(html.contains("theme-group drop-target"), "{html}");

    let html = render(|s| {
        s.start_drag("fruit-banana-colour");
        s.drop_question("loops", Some("code-sum-of-squares"));
        assert!(s.drag.is_none());
        let paper = &s.project.paper;
        let banana = paper.question("fruit-banana-colour").expect("kept");
        assert_eq!(banana.theme_id, "loops");
        assert_eq!(
            paper.questions[0].id, "fruit-banana-colour",
            "before the target"
        );
        assert_eq!(s.selected.as_deref(), Some("fruit-banana-colour"));
    });
    assert!(!html.contains("drop-target"), "{html}");
    // The editor's theme menu follows.
    assert!(html.contains("value=\"loops\" selected"), "{html}");
}

#[test]
fn a_multiple_answer_question_edits_with_checkboxes_and_previews_as_students_see_it() {
    let html = render(|s| s.select("code-sum-of-squares"));
    let editor = &html[..html.find("class=\"preview\"").expect("preview")];
    assert!(
        editor.contains("aria-pressed=\"true\">Several answers"),
        "{editor}"
    );
    assert_eq!(editor.matches("type=\"checkbox\"").count(), 4, "{editor}");
    assert!(editor.contains("Counting loops"));
    assert!(editor.contains("value=\"cs\""), "the code block's language");

    let preview = &html[html.find("class=\"preview\"").expect("preview")..];
    assert!(preview.contains("Several answers · 2 to tick"), "{preview}");
    assert!(
        preview.contains("tok-keyword"),
        "code coloured live: {preview}"
    );
    assert!(preview.contains("line hl"), "highlighted line: {preview}");
}

#[test]
fn the_validator_speaks_next_to_the_question() {
    let html = render(|s| {
        s.edit_question("fruit-banana-colour", Part::Statement, |q| {
            for option in &mut q.options {
                option.is_correct = false;
            }
        });
    });
    assert!(html.contains("NO_CORRECT_OPTION"), "{html}");
    assert_eq!(
        html.matches("dot error").count(),
        2,
        "the question and the legend: {html}"
    );
    assert!(html.contains("lint-rules.md"), "link to the guide");
}

#[test]
fn the_editor_has_no_source_view() {
    let html = render(|_| {});
    assert!(html.contains("class=\"editor card\""), "{html}");
    assert!(!html.contains("source-text"), "{html}");
    assert!(!html.contains("view-switch"), "{html}");
}

#[test]
fn settings_show_the_header_values() {
    let html = render(|s| {
        s.space = Space::Settings;
        s.edit_paper(|p| p.penalty = 0.25);
    });
    assert!(
        html.contains("value=\"Sample paper: fruit and code\""),
        "{html}"
    );
    assert!(html.contains("value=\"0.25\""), "{html}");
    assert!(html.contains(FR.shuffle_questions), "{html}");
    assert!(html.contains("Fruit colours"), "{html}");
}

#[test]
fn the_opening_code_is_a_choice_and_the_correction_always_possible() {
    let html = render(|s| s.space = Space::Publish);
    let attr = |text: &str| text.replace('\'', "&#39;");
    for (label, help, ticked) in [
        (FR.with_opening_code, FR.opening_code_help, false),
        (FR.with_end_code, FR.end_code_help, true),
    ] {
        let at = html.find(&attr(label)).expect(label);
        let input = &html[html[..at].rfind("<input").expect("checkbox")..at];
        assert!(input.contains("type=\"checkbox\""), "{input}");
        assert_eq!(input.contains("checked=true"), ticked, "{label}: {input}");
        assert!(html.contains(&attr(help)), "{html}");
    }
}

#[test]
fn a_paper_without_opening_code_asks_only_for_the_name() {
    let sheet = RoomSheet::new(
        &sample().project.paper,
        &Published {
            package: Vec::new(),
            paper_id: [0; 16],
            opening_code: None,
            end_code: None,
            fingerprint: "FING-ERPR-INT0-0000".into(),
            practice: false,
        },
    );
    let mut dom =
        VirtualDom::new_with_props(|sheet: RoomSheet| sheets::room_sheet(&sheet, &FR), sheet);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains(FR.sheet_name_only), "{html}");
    assert!(
        !html.contains(&FR.opening_code.replace('\'', "&#39;")),
        "{html}"
    );
    assert!(
        !html.contains(&FR.sheet_practice.replace('\'', "&#39;")),
        "{html}"
    );
}

#[test]
fn the_room_sheet_shows_the_opening_code_and_never_the_end_code() {
    let sheet = RoomSheet::new(
        &sample().project.paper,
        &Published {
            package: Vec::new(),
            paper_id: [0; 16],
            opening_code: Some("AAAA-BBBB-CCCC".into()),
            end_code: Some("ZZZZ-YYYY-XXXX".into()),
            fingerprint: "FING-ERPR-INT0-0000".into(),
            practice: false,
        },
    );
    let mut dom =
        VirtualDom::new_with_props(|sheet: RoomSheet| sheets::room_sheet(&sheet, &FR), sheet);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("AAAA-BBBB-CCCC"), "{html}");
    // No fingerprint to compare: students never checked it, it only added noise.
    assert!(!html.contains("FING-ERPR-INT0-0000"), "{html}");
    let later = FR.sheet_correction_later.replace('\'', "&#39;");
    assert!(html.contains(&later), "{html}");
    assert!(!html.contains("ZZZZ"), "{html}");
}

#[test]
fn the_formula_button_adds_a_formula_the_preview_shows_at_once() {
    let html = render(|s| {
        s.select("fruit-banana-colour");
        s.add_formula_block("fruit-banana-colour");
    });
    let editor = &html[..html.find("class=\"preview\"").expect("preview")];
    assert!(editor.contains("aria-label=\"Add a formula\""), "{editor}");
    assert!(editor.contains("$$…$$ on its own line"), "{editor}");
    assert!(
        editor.contains(r"$$\frac{a}{b}$$"),
        "the example to replace"
    );
    let preview = &html[html.find("class=\"preview\"").expect("preview")..];
    assert!(
        preview.contains("<math display=\"block\"><mfrac><mi>a</mi><mi>b</mi></mfrac></math>"),
        "{preview}"
    );
}

#[test]
fn a_formula_that_does_not_convert_is_explained_and_shown_as_source() {
    let html = render(|s| {
        s.select("fruit-banana-colour");
        s.edit_question("fruit-banana-colour", Part::Statement, |q| {
            q.body
                .push(mcq_model::Block::Text(r"Is $\frac{1}{$ right?".into()));
        });
    });
    assert!(html.contains("BAD_FORMULA"), "{html}");
    assert!(html.contains("formula-source"), "{html}");
}

#[test]
fn the_studio_starts_dark_with_one_button_to_light() {
    let mut dom = VirtualDom::new(mcq_studio::App);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(
        html.contains("class=\"app studio\" data-theme=\"dark\""),
        "{html}"
    );
    assert!(
        html.contains("aria-label=\"Switch to the light theme\""),
        "{html}"
    );
    assert!(
        !html.contains("aria-label=\"Switch to the dark theme\""),
        "{html}"
    );
}

/// The Studio's bar (with both stylesheets) and its Write space, for `tools/layout-check.mjs`:
/// the first question's statement is long enough to need an ellipsis in the list.
#[test]
fn the_studio_markup_is_handed_to_the_layout_check() {
    let mut dom = VirtualDom::new(mcq_studio::App);
    dom.rebuild_in_place();
    let app = dioxus_ssr::render(&dom);
    assert!(app.contains("class=\"studio-bar\""), "{app}");
    let write = render(|s| {
        s.edit_question("fruit-banana-colour", Part::Statement, |q| {
            q.body = vec![mcq_model::Block::Text(
                "Which colour does a ripe banana show once it has been left for a whole week \
                 in a warm kitchen, next to the apples?"
                    .into(),
            )];
        });
    });
    assert!(write.contains("class=\"question-list\""), "{write}");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(dir.join("studio-app.html"), app).expect("write the layout fixture");
    std::fs::write(dir.join("studio-write.html"), write).expect("write the layout fixture");
}

#[test]
fn the_preview_follows_the_studio_theme_and_says_which_it_shows() {
    let html = render(|s| s.select("code-sum-of-squares"));
    let preview = &html[html.find("class=\"preview\"").expect("preview")..];
    assert!(preview.contains("data-theme=\"dark\""), "{preview}");
    assert!(preview.contains(EN.preview_dark), "{preview}");
    assert!(
        preview.contains(&format!("aria-label=\"{}\"", EN.tip_preview_light)),
        "{preview}"
    );
    // Two tabs: the question as asked, and its correction.
    assert!(preview.contains(EN.preview_correction), "{preview}");
}

#[test]
fn every_icon_of_write_and_settings_is_named_after_its_tip() {
    // Write renders in English, Settings in French: both tables are checked.
    for html in [render(|_| {}), render(|s| s.space = Space::Settings)] {
        assert!(html.contains("data-icon"), "the screen shows icons: {html}");
        let faults = mcq_player::icon::contract_faults(&html);
        assert!(faults.is_empty(), "{faults:#?}");
    }
}

/// The icons outside Write and Settings (top bar, spaces, Publish, Correct): each short label
/// is part of its tip, in both languages, so the name read aloud matches the word shown.
#[test]
fn the_other_tips_contain_their_labels() {
    for t in [&EN, &FR] {
        let c = t.correction;
        let pairs = [
            (t.new_paper, t.tip_new),
            (t.import, t.tip_import),
            (t.paste, t.tip_paste),
            (t.export, t.tip_export),
            (t.theme_light, t.tip_theme_light),
            (t.theme_dark, t.tip_theme_dark),
            (t.space_write, t.tip_space_write),
            (t.space_settings, t.tip_space_settings),
            (t.space_publish, t.tip_space_publish),
            (t.space_correct, t.tip_space_correct),
            (t.print, t.print_sheet),
            (t.download, t.tip_download_again),
            (c.undo, c.tip_undo),
            (c.open_sheet, c.tip_open_sheet),
            (c.open_timeline, c.tip_open_timeline),
            (c.print, c.print_student_sheet),
            (c.export, c.tip_export),
        ];
        for (label, tip) in pairs {
            assert!(
                tip.to_lowercase().contains(&label.to_lowercase()),
                "\"{tip}\" lacks \"{label}\""
            );
        }
    }
}

#[test]
fn the_answers_hint_follows_the_kind_of_question() {
    // The sample's banana question has one right answer; the loop question several.
    let single = render(|s| s.select("fruit-banana-colour"));
    assert!(single.contains(EN.answers_hint_single), "{single}");
    assert!(!single.contains(EN.answers_hint), "{single}");
    let multiple = render(|s| s.select("code-sum-of-squares"));
    assert!(multiple.contains(EN.answers_hint), "{multiple}");
    let true_false = render(|s| {
        s.select("fruit-banana-colour");
        s.set_kind("fruit-banana-colour", mcq_edit::ops::Kind::TrueFalse);
    });
    assert!(true_false.contains(EN.answers_hint_single), "{true_false}");
    assert_eq!(FR.answers_hint_single, "Cochez la bonne réponse.");
    assert_eq!(FR.answers_hint, "Cochez les bonnes réponses.");
}

#[test]
fn the_editor_speaks_without_jargon() {
    let html = render(|s| {
        s.select("fruit-banana-colour");
        s.add_text_block("fruit-banana-colour");
    });
    assert!(!html.contains("Markdown"), "{html}");
    assert!(!html.contains("LaTeX"), "{html}");
    for t in [&EN, &FR] {
        assert!(!t.text_block.contains("Markdown"));
        assert!(!t.formula_hint.contains("LaTeX"), "{}", t.formula_hint);
        assert!(t.formula_hint.contains("$x^2$"), "the syntax stays shown");
        // The formula button is named "Formula" aloud and in its tip.
        assert!(
            t.tip_add_formula
                .to_lowercase()
                .contains(&t.add_formula.to_lowercase())
        );
    }
    // Bloom's levels are explained where they are picked.
    assert!(
        html.contains(&format!(
            "title=\"{}\"",
            EN.level_hint.replace('\'', "&#39;")
        )),
        "{html}"
    );
}

#[test]
fn settings_show_theme_names_not_ids_and_the_time_rule_at_once() {
    let html = render(|s| {
        s.space = Space::Settings;
        s.edit_paper(|p| p.duration_minutes = 0);
    });
    // The sample's theme ids, never shown; their names are.
    for id in ["colours", "loops"] {
        assert!(!html.contains(&format!(">{id}<")), "{id}: {html}");
    }
    assert!(html.contains("Fruit colours"), "{html}");
    // Shown before a duration is typed: typing one does not push the page down.
    assert!(
        html.contains(&FR.duration_soft.replace('\'', "&#39;")),
        "{html}"
    );
}

#[test]
fn french_texts_say_candidat() {
    // Every French text of the Studio, the tour included, speaks of candidates.
    let source = include_str!("../src/texts.rs");
    let french: String = source
        .split("pub static FR: Texts")
        .nth(1)
        .expect("French texts")
        .split("pub static CORRECT_EN")
        .next()
        .expect("before the Correct texts")
        .to_string()
        + source
            .split("pub static DEMO_FR")
            .nth(1)
            .expect("French tour");
    for word in ["élève", "étudiant", "Élève", "Étudiant"] {
        assert!(
            !french.contains(word),
            "\"{word}\" is still in the French texts"
        );
    }
}

#[test]
fn each_question_and_kind_gets_its_own_answer_boxes() {
    use mcq_edit::ops::Kind;
    use mcq_studio::editor::answer_key;
    // A box reused for another question, or turned from checkbox to radio, is unticked by the
    // browser behind the model: new keys give new boxes.
    assert_ne!(
        answer_key("q1", Kind::Single, 0),
        answer_key("q2", Kind::Single, 0)
    );
    assert_ne!(
        answer_key("q1", Kind::Single, 0),
        answer_key("q1", Kind::Multiple, 0)
    );
    assert_eq!(
        answer_key("q1", Kind::Multiple, 1),
        answer_key("q1", Kind::Multiple, 1)
    );
}
