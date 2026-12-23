//! Publishing as a teacher sees it: the choices and what blocks, the result that tells when it is
//! out of date, the sheets, the paper to print, and the Export menu.

use std::cell::RefCell;

use dioxus::prelude::*;
use mcq_edit::Project;
use mcq_publish::{Mode, Published, RoomSheet, TeacherSheet};
use mcq_studio::publish::{self, Choices, Done, Publishing, Stale, Way};
use mcq_studio::state::{Part, Space, Studio};
use mcq_studio::texts::{EN, FR, Texts};
use mcq_studio::{actions, sheets};

const SAMPLE: &str = include_str!("../../../crates/mcq-format/tests/fixtures/sample.qcm.md");

fn sample() -> Studio {
    let mut project = Project::default();
    let issues = project.set_source(SAMPLE);
    for path in project.used_media() {
        project.media.insert(path, vec![0]);
    }
    Studio::with_issues(project, issues)
}

fn attr(text: &str) -> String {
    text.replace('\'', "&#39;")
}

fn published(practice: bool) -> Published {
    Published {
        package: Vec::new(),
        paper_id: [0; 16],
        opening_code: (!practice).then(|| "AAAA-BBBB-CCCC".into()),
        end_code: (!practice).then(|| "ZZZZ-YYYY-XXXX".into()),
        fingerprint: "FING-ERPR-INT0-0000".into(),
        practice,
    }
}

type Setup = Box<dyn Fn(&mut Studio)>;

thread_local! {
    static SETUP: RefCell<Option<Setup>> = const { RefCell::new(None) };
}

#[allow(non_snake_case)]
fn Harness() -> Element {
    let studio = use_signal(|| {
        let mut studio = sample();
        studio.space = Space::Publish;
        SETUP.with(|s| {
            if let Some(setup) = s.borrow().as_ref() {
                setup(&mut studio);
            }
        });
        studio
    });
    let identity = use_signal(|| None);
    let done = use_signal(|| None);
    let live = use_signal(|| None);
    let correction = use_signal(Default::default);
    let publishing = use_signal(|| Publishing {
        paper_shown: true,
        ..Publishing::default()
    });
    rsx! { publish::PublishSpace { studio, identity, done, live, correction, publishing, t: &FR } }
}

fn render_publish(setup: impl Fn(&mut Studio) + 'static) -> String {
    SETUP.with(|s| *s.borrow_mut() = Some(Box::new(setup)));
    let mut dom = VirtualDom::new(Harness);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn package_names_carry_the_mode_in_the_interface_language() {
    let studio = sample();
    let stem = mcq_edit::qcmz::file_stem(&studio.project);
    assert_eq!(
        publish::package_file_name(&studio, false, &FR),
        format!("{stem}-examen.mcqpack")
    );
    assert_eq!(
        publish::package_file_name(&studio, true, &FR),
        format!("{stem}-entrainement.mcqpack")
    );
    assert_eq!(
        publish::package_file_name(&studio, true, &EN),
        format!("{stem}-practice.mcqpack")
    );
}

#[test]
fn a_result_made_with_other_choices_or_an_older_paper_is_out_of_date() {
    let studio = sample();
    let exam = Choices {
        way: Way::File,
        practice: false,
        opening_code: true,
        end_code: true,
    };
    let done = Done {
        published: published(false),
        sheet: RoomSheet::new(&studio.project.paper, &published(false)),
        teacher: TeacherSheet::new(&studio.project.paper, &published(false), "x.mcqpack"),
        file_name: "x.mcqpack".into(),
        choices: exam,
        revision: 4,
    };
    assert_eq!(done.stale(exam, 4), None);
    let practice = Choices {
        practice: true,
        ..exam
    };
    assert_eq!(done.stale(practice, 4), Some(Stale::Choices));
    assert_eq!(done.stale(exam, 5), Some(Stale::Paper));
}

#[test]
fn the_room_needs_no_code_and_can_always_show_the_correction() {
    let room = Choices {
        way: Way::Room,
        practice: false,
        opening_code: true,
        end_code: false,
    };
    assert_eq!(
        room.mode(),
        Mode::Exam {
            opening_code: false,
            end_code: true
        }
    );
}

#[test]
fn a_first_paper_is_published_without_asking_for_a_key() {
    let html = render_publish(|_| {});
    assert!(!html.contains(&attr(FR.publish_needs_identity)), "{html}");
    assert!(!html.contains("disabled=true>Créer le sujet"), "{html}");
    // In a browser or a check, no room: the reason is said, not hidden.
    assert!(html.contains(&attr(FR.way_room_elsewhere)), "{html}");
}

fn meta_option(s: &mut Studio) {
    s.edit_question("fruit-banana-colour", Part::Statement, |q| {
        q.options[2].text = "None of the above".into();
    });
}

#[test]
fn warnings_are_listed_with_a_way_to_them_and_counted_alike() {
    let html = render_publish(meta_option);
    let mut studio = sample();
    meta_option(&mut studio);
    let found = publish::findings(&studio, &FR);
    assert!(
        found
            .iter()
            .any(|f| f.question == Some(("fruit-banana-colour".into(), 1))),
        "{found:?}"
    );
    let head = mcq_studio::texts::fill(FR.publish_findings, &[("n", found.len().to_string())]);
    assert!(html.contains(&attr(&head)), "{head}\n{html}");
    assert!(html.contains("Aller à la question 1"), "{html}");
}

#[test]
fn the_room_sheet_names_itself_and_its_mode() {
    let paper = sample().project.paper;
    let sheet = RoomSheet::new(&paper, &published(false));
    let mut dom =
        VirtualDom::new_with_props(|sheet: RoomSheet| sheets::room_sheet(&sheet, &FR), sheet);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(
        html.contains("Fiche de salle : Sample paper: fruit and code (EXAMEN)"),
        "{html}"
    );
    assert!(html.contains("mode-badge mode-exam"), "{html}");
    assert!(html.contains(&attr(FR.sheet_has_code)), "{html}");
    assert!(!html.contains("ZZZZ"), "{html}");
}

#[test]
fn the_teacher_sheet_holds_every_code_and_is_only_printed() {
    let paper = sample().project.paper;
    let sheet = TeacherSheet::new(&paper, &published(false), "x-examen.mcqpack");
    let mut dom = VirtualDom::new_with_props(
        |sheet: TeacherSheet| sheets::teacher_sheet(&sheet, &FR),
        sheet,
    );
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("AAAA-BBBB-CCCC") && html.contains("ZZZZ-YYYY-XXXX"));
    assert!(html.contains("screen-hidden"), "{html}");
    assert!(html.contains("data-sheet=\"teacher\""), "{html}");
    assert!(html.contains("x-examen.mcqpack"), "{html}");
}

#[test]
fn the_paper_to_print_hides_the_answers_and_its_key_follows_its_order() {
    let html = render_publish(|_| {});
    let at = html.find("data-sheet=\"paper\"").expect("paper sheet");
    let key_at = html.find("data-sheet=\"paper-key\"").expect("answer key");
    let paper = &html[at..key_at];
    assert!(paper.contains("Question 1"), "{paper}");
    assert!(paper.contains("class=\"box\""), "{paper}");
    // The sample's explanations and rules stay with the key.
    for secret in ["Ripening", "Colour follows", "No banana pigment"] {
        assert!(!paper.contains(secret), "{secret} leaked: {paper}");
    }
    let studio = sample();
    let order = mcq_convert::handout::sheet(&studio.project.paper);
    let key = &html[key_at..];
    for q in &order {
        assert!(
            key.contains(&format!("{}</td>", q.correct_letters())),
            "{key}"
        );
    }
}

fn export_item_html(t: &'static Texts, answers: bool) -> String {
    let mut dom = VirtualDom::new_with_props(
        |(t, answers): (&'static Texts, bool)| {
            actions::export_item(
                t.export_qcmz,
                t.export_qcmz_help,
                answers.then_some(t.export_has_answers),
                |_| {},
            )
        },
        (t, answers),
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn exports_say_what_they_are_for_and_warn_when_they_hold_the_answers() {
    let html = export_item_html(&FR, true);
    assert!(
        html.contains("Sauvegarder le QCM complet (.qcmz)"),
        "{html}"
    );
    assert!(html.contains(&attr(FR.export_qcmz_help)), "{html}");
    assert!(html.contains("ne pas donner aux candidats"), "{html}");
    assert!(!export_item_html(&EN, false).contains("never give it"));
}
