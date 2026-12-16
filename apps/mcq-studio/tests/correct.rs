//! The Correct space end to end: a paper published, taken by students, sealed, dropped back into
//! the Studio, opened with the teacher's identity and analysed; then the diagnosis as shown.

use std::convert::Infallible;

use dioxus::prelude::*;
use mcq_analysis::{Adjustment, Copy, analyse, synth};
use mcq_crypto::rand_core::{TryCryptoRng, TryRng};
use mcq_crypto::{Identity, KdfParams};
use mcq_engine::Session;
use mcq_model::{
    Answer, AnswerOption, Block, LogEntry, LogKind, Paper, Question, Scoring, Submission, Theme,
};
use mcq_publish::{Mode, publish};
use mcq_studio::correct::{ReportAction, report_view, sheet_view};
use mcq_studio::correction::{Correction, KeptPaper, Package, Refusal};
use mcq_studio::texts::{EN, FR, Lang};

const SAMPLE: &str = include_str!("../../../crates/mcq-format/tests/fixtures/sample.qcm.md");

/// SplitMix64 bytes: reproducible, long period, test use only.
struct TestRng(u64);

impl TryRng for TestRng {
    type Error = Infallible;
    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        Ok(self.try_next_u64()? as u32)
    }
    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Ok(z ^ (z >> 31))
    }
    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Infallible> {
        for chunk in dst.chunks_mut(8) {
            let bytes = self.try_next_u64()?.to_le_bytes();
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
        Ok(())
    }
}
impl TryCryptoRng for TestRng {}

/// A package of the sample paper and sealed copies of students who tick the first option shown.
fn exam(teacher: &Identity, rng: &mut TestRng, names: &[&str]) -> (Vec<u8>, Vec<Vec<u8>>) {
    let (paper, _) = mcq_format::read(SAMPLE);
    let published = publish(
        teacher,
        &paper,
        |path: &str| Ok(path.as_bytes().to_vec()),
        Mode::Exam {
            opening_code: true,
            end_code: false,
        },
        KdfParams::TESTING,
        rng,
    )
    .expect("publish");
    let code = published.opening_code.clone().expect("code");
    let student = mcq_crypto::open(&published.package, &code).expect("open");
    let copies = names
        .iter()
        .map(|name| {
            let mut session = Session::new(&student.paper, student.header.paper_id, name);
            for i in 0..session.items.len() {
                session.go_to(i);
                let first = session.items[i].option_order[0].clone();
                session.toggle(&student.paper, &first);
            }
            let submission = session.submit();
            mcq_crypto::seal_result(&student.header, &submission, rng)
                .expect("seal")
                .bytes
        })
        .collect();
    (published.package, copies)
}

#[test]
fn copies_wait_for_the_identity_then_open_once() {
    let mut rng = TestRng(11);
    let teacher = Identity::generate(&mut rng);
    let stranger = Identity::generate(&mut rng);
    assert_ne!(
        teacher.public().fingerprint(),
        stranger.public().fingerprint()
    );
    let (package, copies) = exam(&teacher, &mut rng, &["Alex Example", "Sam Sample"]);
    let (_, foreign) = exam(&stranger, &mut rng, &["Other Class"]);

    let mut c = Correction::default();
    c.add_file("a.mcqres", copies[0].clone(), None);
    c.add_file("exam.mcqpack", package.clone(), None);
    c.add_file("notes.txt", b"hello".to_vec(), None);
    assert_eq!(c.pending(), 2);
    assert_eq!(c.refused, vec![("notes.txt".to_string(), Refusal::Unknown)]);
    assert!(c.report().is_none());

    c.open_pending(&teacher);
    assert_eq!(c.pending(), 0);
    assert!(c.package.is_some());
    assert_eq!(c.copies.len(), 1);

    c.add_file("b.mcqres", copies[1].clone(), Some(&teacher));
    c.add_file("a-again.mcqres", copies[0].clone(), Some(&teacher));
    c.add_file("other.mcqres", foreign[0].clone(), Some(&teacher));
    let mut broken = copies[1].clone();
    let last = broken.len() - 1;
    broken[last] ^= 1;
    c.add_file("broken.mcqres", broken, Some(&teacher));
    assert_eq!(c.copies.len(), 2);
    assert!(
        c.refused
            .contains(&("a-again.mcqres".to_string(), Refusal::AlreadyIn))
    );
    assert!(
        c.refused
            .contains(&("other.mcqres".to_string(), Refusal::NotYours))
    );
    assert!(c.refused.iter().any(|(n, _)| n == "broken.mcqres"));

    let report = c.report().expect("report");
    assert_eq!(report.students.len(), 2);
    let copy_id = report.students[0].copy_id.clone();
    let sheet = c.sheet(&report, &copy_id).expect("sheet");
    assert_eq!(sheet.name, report.students[0].name);
    assert_eq!(
        sheet.mistakes.len(),
        report.students[0].grade.to_review().count()
    );
}

#[test]
fn a_package_for_another_teacher_is_refused() {
    let mut rng = TestRng(13);
    let teacher = Identity::generate(&mut rng);
    let stranger = Identity::generate(&mut rng);
    assert_ne!(
        teacher.public().fingerprint(),
        stranger.public().fingerprint()
    );
    let (package, _) = exam(&stranger, &mut rng, &[]);
    let mut c = Correction::default();
    c.add_file("theirs.mcqpack", package, Some(&teacher));
    assert!(c.package.is_none());
    assert_eq!(
        c.refused,
        vec![("theirs.mcqpack".to_string(), Refusal::NotYours)]
    );
}

fn synthetic() -> (mcq_model::Paper, Vec<Copy>) {
    let (paper, submissions, _) = synth::cohort(2026, 40);
    let copies = submissions
        .into_iter()
        .map(|submission| Copy {
            copy_id: format!("R-{}", submission.student_name),
            submission,
        })
        .collect();
    (paper, copies)
}

/// An option as a report sentence quotes it, already rendered.
fn quoted(html: &str) -> String {
    format!("«<span class=\"quoted\">{html}</span>»")
}

fn render(view: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(view);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn the_diagnosis_reads_as_sentences_in_the_teachers_order() {
    let html = render(|| {
        let (paper, copies) = synthetic();
        let report = analyse(&paper, synth::PAPER_ID, &copies);
        report_view(
            &report,
            &paper,
            &FR,
            Lang::Fr,
            EventHandler::new(|_: ReportAction| {}),
        )
    });
    let at = |needle: &str| {
        html.find(needle)
            .unwrap_or_else(|| panic!("{needle}: {html}"))
    };
    let order = [
        at("1 · À réenseigner"),
        at("2 · Idées fausses partagées"),
        at("3 · Questions à revoir"),
        at("4 · Copies à regarder de près"),
        at("5 · Notes"),
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    assert!(html.contains("Pointers : "), "theme to reteach: {html}");
    assert!(
        html.contains(&format!("ont choisi {}", quoted("Choice 3 of arrays-2"))),
        "{html}"
    );
    assert!(
        html.contains(&format!(
            "» · corrigé ou énoncé à vérifier : les meilleurs préfèrent {}",
            quoted("Choice 2 of loops-3")
        )) && !html.contains("loops-3 · "),
        "the question by its number and statement, never its id: {html}"
    );
    assert!(html.contains("Q3 « "), "{html}");
    assert!(
        html.contains("Student 02 et Student 03 : mêmes réponses"),
        "{html}"
    );
    assert!(html.contains("Fiabilité du sujet (KR-20) : 0,"), "{html}");
    assert!(!html.contains("Moins de 30 copies"), "40 copies: {html}");
    assert_eq!(
        html.matches("aria-label=\"Fiche de révision de ce candidat\"")
            .count(),
        40,
        "one sheet per copy"
    );
    let faults = mcq_player::icon::contract_faults(&html);
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn a_small_class_is_told_its_figures_are_trends() {
    let html = render(|| {
        let (paper, copies) = synthetic();
        let report = analyse(&paper, synth::PAPER_ID, &copies[..6]);
        report_view(
            &report,
            &paper,
            &EN,
            Lang::En,
            EventHandler::new(|_: ReportAction| {}),
        )
    });
    assert!(html.contains("Fewer than 30 copies"), "{html}");
    assert!(html.contains("Fewer than 8 copies"), "{html}");
    assert!(!html.contains("KR-20"), "{html}");
}

#[test]
fn a_revision_sheet_shows_each_mistake_with_the_right_answer() {
    let html = render(|| {
        let (paper, copies) = synthetic();
        let report = analyse(&paper, synth::PAPER_ID, &copies);
        let student = report
            .students
            .iter()
            .find(|s| s.grade.to_review().count() > 0)
            .expect("a student with mistakes");
        let copy = copies
            .iter()
            .find(|c| c.copy_id == student.copy_id)
            .expect("copy");
        let sheet = mcq_analysis::sheet::revision_sheet(&paper, &report, student, copy);
        sheet_view(&sheet, &FR, Lang::Fr)
    });
    assert!(html.contains("Ce que j&#39;ai à revoir"), "{html}");
    assert!(html.contains("Mes erreurs ("), "{html}");
    assert!(html.contains("La bonne réponse :"), "{html}");
    assert!(html.contains("printable"), "{html}");
}

#[test]
fn a_doubtful_key_is_settled_in_one_click_and_undone_in_another() {
    let (paper, copies) = synthetic();
    let mut correction = Correction::default();
    correction.package = Some(Package {
        file_name: "paper.mcqpack".into(),
        paper_id: synth::PAPER_ID,
        key: paper.clone(),
        bytes: std::rc::Rc::from(Vec::new()),
    });
    correction.copies = copies;
    let view = |correction: &Correction| {
        let report = correction.report().expect("report");
        let paper = paper.clone();
        let mut dom = VirtualDom::new_with_props(
            |(report, paper): (mcq_analysis::Report, mcq_model::Paper)| {
                report_view(
                    &report,
                    &paper,
                    &FR,
                    Lang::Fr,
                    EventHandler::new(|_: ReportAction| {}),
                )
            },
            (report.clone(), paper),
        );
        dom.rebuild_in_place();
        (report, dioxus_ssr::render(&dom))
    };

    let (before, html) = view(&correction);
    assert!(html.contains(">Neutraliser</button>"), "{html}");
    let first = html.find(&format!("Accepter {}", quoted("Choice 2 of loops-3")));
    let other = html.find(&format!("Accepter {}", quoted("Choice 3 of loops-3")));
    assert!(first.is_some() && first < other, "the rival first: {html}");

    correction.decide(Adjustment::rekey("loops-3", &["loops-3-o2"]));
    let (rekeyed, html) = view(&correction);
    assert!(rekeyed.mean_mark > before.mean_mark);
    assert!(
        html.contains(&format!(
            "» : corrigé rectifié, bonne réponse {}",
            quoted("Choice 2 of loops-3")
        )),
        "{html}"
    );
    assert!(
        !html.contains(">Neutraliser</button>"),
        "doubt settled: {html}"
    );

    // A second decision on the same question replaces the first.
    correction.decide(Adjustment::neutralize("loops-3"));
    let (neutral, html) = view(&correction);
    assert_eq!(neutral.adjustments, vec![Adjustment::neutralize("loops-3")]);
    let n = paper.questions.len() - 1;
    assert!(
        html.contains(&format!(
            "» neutralisée : hors barème, chaque copie est notée sur {n} questions"
        )),
        "{html}"
    );
    assert!(
        html.contains("aria-label=\"Annuler cette décision\""),
        "{html}"
    );

    correction.undo("loops-3");
    let (undone, _) = view(&correction);
    assert_eq!(undone, before);
}

/// The synthetic cohort with the rival on the doubtful key written as a formula and the trap as
/// code: the analysis goes by option ids, so the texts can change after the copies are made.
fn synthetic_with_formula_and_code() -> (mcq_model::Paper, Vec<Copy>) {
    let (mut paper, copies) = synthetic();
    let mut set = |question: &str, option: &str, text: &str| {
        let q = paper
            .questions
            .iter_mut()
            .find(|q| q.id == question)
            .expect("question");
        let o = q
            .options
            .iter_mut()
            .find(|o| o.id == option)
            .expect("option");
        o.text = text.into();
    };
    set("loops-3", "loops-3-o2", r"$\frac{5}{6}$");
    set("arrays-2", "arrays-2-o3", "`7` <b>");
    (paper, copies)
}

#[test]
fn quoted_options_show_their_formulas_and_code() {
    let html = render(|| {
        let (paper, copies) = synthetic_with_formula_and_code();
        let report = analyse(&paper, synth::PAPER_ID, &copies);
        report_view(
            &report,
            &paper,
            &FR,
            Lang::Fr,
            EventHandler::new(|_: ReportAction| {}),
        )
    });
    let fraction = "<mfrac><mn>5</mn><mn>6</mn></mfrac>";
    let accept = html
        .find("Accepter «<span class=\"quoted\"><math")
        .unwrap_or_else(|| panic!("formula in the button: {html}"));
    assert!(html[accept..].contains(fraction), "{html}");
    assert!(
        html.contains("les meilleurs préfèrent «<span class=\"quoted\"><math"),
        "{html}"
    );
    // The shared confusion: code rendered, raw HTML from the paper shown as text.
    assert!(
        html.contains(&format!(
            "ont choisi {}",
            quoted("<code>7</code> &lt;b&gt;")
        )),
        "{html}"
    );
    assert!(!html.contains(r"\frac") && !html.contains("`7`"), "{html}");
}

#[test]
fn a_copy_timeline_tells_changes_and_absences_in_order() {
    let html = render(|| {
        let (paper, copies) = synthetic();
        let report = analyse(&paper, synth::PAPER_ID, &copies);
        // The distracted student left the window many times.
        let copy = copies
            .iter()
            .max_by_key(|c| c.submission.focus_losses)
            .expect("copy");
        let timeline = mcq_analysis::timeline::timeline(&paper, &copy.submission);
        assert!(timeline.away_count >= 5, "{timeline:?}");
        let _ = report;
        mcq_studio::correct::timeline_view(
            &copy.submission.student_name,
            &timeline,
            &paper,
            &FR,
            Lang::Fr,
        )
    });
    assert!(html.contains("Chronologie de la copie"), "{html}");
    assert!(
        html.contains("sorties de la fenêtre d&#39;épreuve, 4 min 00 s dehors"),
        "plural and duration: {html}"
    );
    assert!(
        html.contains("0 changement de réponse"),
        "French: 0 takes the singular: {html}"
    );
    assert!(html.contains("quitte la fenêtre d&#39;épreuve ("), "{html}");
    assert!(html.contains("rend sa copie"), "{html}");
    assert!(html.contains("timeline-strip"), "{html}");
}

/// Two fictional questions: a single answer, then three right options out of four, graded with
/// partial credit; each theme says where to revise it.
fn small_paper() -> Paper {
    let mut paper = Paper::new();
    paper.title = "Fictional paper".into();
    paper.scoring = Scoring::Partial;
    paper.themes.push(Theme {
        id: "t0".into(),
        title: "Colours".into(),
        course_ref: "Colours, chapter 1".into(),
        ..Theme::default()
    });
    for (n, (statement, right)) in [
        ("The sky on a clear day is blue.", 1),
        ("Pick the primary colours.", 3),
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("q{n}");
        paper.questions.push(Question {
            body: vec![Block::Text(statement.into())],
            options: (0..4)
                .map(|o| AnswerOption {
                    id: format!("{id}-o{o}"),
                    text: format!("Option {o}"),
                    is_correct: o < right,
                    ..AnswerOption::default()
                })
                .collect(),
            theme_id: "t0".into(),
            id,
            ..Question::default()
        });
    }
    paper
}

/// A copy of `small_paper` that met the questions in reverse order.
fn small_copy(paper: &Paper, picks: [&[&str]; 2]) -> Copy {
    let answers = paper
        .questions
        .iter()
        .zip(picks)
        .rev()
        .map(|(q, picked)| Answer {
            question_id: q.id.clone(),
            selected: picked.iter().map(|o| o.to_string()).collect(),
            seconds_spent: 30,
            reported: false,
        })
        .collect();
    Copy {
        submission: Submission {
            paper_id: [7; 16],
            student_name: "Alex Example".into(),
            answers,
            elapsed_seconds: 300,
            ..Submission::default()
        },
        copy_id: "R-Alex".into(),
    }
}

#[test]
fn a_timeline_names_questions_as_the_teacher_numbered_them() {
    let html = render(|| {
        let paper = small_paper();
        let mut copy = small_copy(&paper, [&["q0-o0"], &["q1-o0"]]);
        // Shown first to the student, the second question of the paper.
        copy.submission.log = vec![
            LogEntry::new(5, LogKind::Tick, "q1", "q1-o0"),
            LogEntry::new(9, LogKind::Tick, "q0", "q0-o0"),
            LogEntry::new(12, LogKind::Untick, "q1", "q1-o0"),
        ];
        let timeline = mcq_analysis::timeline::timeline(&paper, &copy.submission);
        mcq_studio::correct::timeline_view("Alex Example", &timeline, &paper, &FR, Lang::Fr)
    });
    assert!(
        html.contains("Q2 « Pick the primary colours. » : «"),
        "the paper's number and statement: {html}"
    );
    assert!(
        html.contains("(en partie juste)"),
        "one right box of three, no wrong one: {html}"
    );
    assert!(
        html.contains("Q1 « The sky on a clear day is blue. » : «"),
        "{html}"
    );
    assert!(html.contains("(juste)"), "{html}");
    assert!(
        html.contains("Q2 « Pick the primary colours. » : réponse effacée"),
        "{html}"
    );
    let partial = html.find("(en partie juste)").unwrap_or(0);
    let right = html.find("(juste)").unwrap_or(0);
    assert!(partial < right, "in the order of the exam: {html}");
}

#[test]
fn a_revision_sheet_points_to_the_theme_when_the_question_has_no_reference() {
    let html = render(|| {
        let paper = small_paper();
        let copy = small_copy(&paper, [&["q0-o1"], &[]]);
        let report = analyse(&paper, [7; 16], std::slice::from_ref(&copy));
        let sheet =
            mcq_analysis::sheet::revision_sheet(&paper, &report, &report.students[0], &copy);
        sheet_view(&sheet, &FR, Lang::Fr)
    });
    assert_eq!(
        html.matches("Réviser : Colours, chapter 1").count(),
        2,
        "under each mistake: {html}"
    );
    assert!(
        html.contains("Colours<span class=\"muted\"> → Colours, chapter 1</span>"),
        "where to start, with where to revise: {html}"
    );
}

#[test]
fn a_question_left_blank_reads_as_left_blank_not_missed() {
    let html = render(|| {
        let paper = small_paper();
        let copy = small_copy(&paper, [&["q0-o0"], &[]]);
        let report = analyse(&paper, [7; 16], std::slice::from_ref(&copy));
        report_view(
            &report,
            &paper,
            &FR,
            Lang::Fr,
            EventHandler::new(|_: ReportAction| {}),
        )
    });
    assert!(
        html.contains("» · laissée vide par 100 % de la classe"),
        "{html}"
    );
    assert!(!html.contains("ratée par 100 %"), "{html}");
}

#[test]
fn the_last_published_paper_comes_back_without_asking_for_the_file() {
    let mut rng = TestRng(17);
    let teacher = Identity::generate(&mut rng);
    let stranger = Identity::generate(&mut rng);
    let (package, _) = exam(&teacher, &mut rng, &[]);
    let kept = KeptPaper {
        file_name: "exam.mcqpack".into(),
        title: "Fictional « paper »\nwith a new line".into(),
        package,
    };
    assert_eq!(KeptPaper::decode(&kept.encode()), Some(kept.clone()));
    assert_eq!(KeptPaper::decode("not a record"), None);
    assert_eq!(KeptPaper::decode(""), None);

    // Before the identity: it waits, its title already known.
    let mut c = Correction::default();
    c.take_kept(&kept, None);
    assert!(c.package_pending() && !c.holds(&kept));
    c.take_kept(&kept, None);
    assert_eq!(c.pending(), 1, "taken once");
    c.open_pending(&teacher);
    assert!(c.holds(&kept));

    // Another package in: the kept one does not replace it.
    let (other, _) = exam(&teacher, &mut rng, &[]);
    let mut c = Correction::default();
    c.add_file("other.mcqpack", other, Some(&teacher));
    c.take_kept(&kept, Some(&teacher));
    assert!(c.package.is_some() && !c.holds(&kept));

    // Another teacher's browser: refused once, not again at every visit.
    let mut c = Correction::default();
    c.take_kept(&kept, Some(&stranger));
    c.take_kept(&kept, Some(&stranger));
    assert_eq!(
        c.refused,
        vec![("exam.mcqpack".to_string(), Refusal::NotYours)]
    );
}
