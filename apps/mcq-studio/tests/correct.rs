//! The Correct space end to end: a paper published, taken by students, sealed, dropped back into
//! the Studio, opened with the teacher's identity and analysed; then the diagnosis as shown.

use std::convert::Infallible;

use dioxus::prelude::*;
use mcq_analysis::Report;
use mcq_analysis::{Adjustment, Copy, analyse, synth};
use mcq_crypto::rand_core::{TryCryptoRng, TryRng};
use mcq_crypto::{Identity, KdfParams};
use mcq_engine::Session;
use mcq_model::{
    Answer, AnswerOption, Block, LogEntry, LogKind, Paper, Question, Scoring, Submission, Theme,
};
use mcq_publish::{Mode, publish};
use mcq_studio::correct::{
    ReportAction, Sort, ViewState, flag_reason, mark_rows, question_rows, question_view,
    report_view, sheet_view, sort_marks, sort_questions,
};
use mcq_studio::correction::{Correction, Effect, KeptPaper, Package, Refusal};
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

/// The report of a class as the Correct space shows it, in name and paper order.
fn report_html(report: &Report, paper: &Paper, before: &[Effect], lang: Lang) -> String {
    let mut dom = VirtualDom::new_with_props(
        |(report, paper, before, lang): (Report, Paper, Vec<Effect>, Lang)| {
            let view = ViewState {
                before,
                ..ViewState::default()
            };
            let t = if lang == Lang::Fr { &FR } else { &EN };
            report_view(
                &report,
                &paper,
                &view,
                t,
                lang,
                EventHandler::new(|_: ReportAction| {}),
            )
        },
        (report.clone(), paper.clone(), before.to_vec(), lang),
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// The page of one question, in French.
fn question_html(report: &Report, paper: &Paper, id: &str, before: &[Effect]) -> String {
    question_html_in(report, paper, id, before, true)
}

fn question_html_in(
    report: &Report,
    paper: &Paper,
    id: &str,
    before: &[Effect],
    in_editor: bool,
) -> String {
    let mut dom = VirtualDom::new_with_props(
        |(report, paper, id, before, in_editor): (Report, Paper, String, Vec<Effect>, bool)| {
            question_view(
                &report,
                &paper,
                &id,
                &before,
                in_editor,
                &FR,
                Lang::Fr,
                EventHandler::new(|_: ReportAction| {}),
            )
        },
        (
            report.clone(),
            paper.clone(),
            id.to_string(),
            before.to_vec(),
            in_editor,
        ),
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn the_diagnosis_reads_as_sentences_in_the_teachers_order() {
    let (paper, copies) = synthetic();
    let report = analyse(&paper, synth::PAPER_ID, &copies);
    let html = report_html(&report, &paper, &[], Lang::Fr);
    let at = |needle: &str| {
        html.find(needle)
            .unwrap_or_else(|| panic!("{needle}: {html}"))
    };
    let order = [
        at("À réexpliquer"),
        at("Vérifiez votre corrigé"),
        at("Quoi dire en classe"),
        at(">Notes<"),
        at("Copies à regarder de près"),
        at("Par thème"),
        at("Toutes les questions"),
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    assert_eq!(
        html.matches("class=\"card lesson-point\"").count(),
        3,
        "what fits in ten seconds: {html}"
    );
    assert!(html.contains("Pointers : "), "theme to reteach: {html}");
    assert!(
        html.contains(&format!(
            " candidats sur 40 ont répondu {}",
            quoted("Choice 3 of arrays-2")
        )),
        "{html}"
    );
    assert!(
        html.contains(&format!(
            "mais les candidats qui ont le mieux réussi ont choisi {}",
            quoted("Choice 2 of loops-3")
        )) && html.contains(&format!(
            "La bonne réponse est {}",
            quoted("Choice 2 of loops-3")
        )) && !html.contains("loops-3 · "),
        "the doubtful key and its one click: {html}"
    );
    assert!(html.contains("Q3 « "), "{html}");
    assert!(
        html.contains("Student 02 et Student 03 : mêmes réponses"),
        "{html}"
    );
    assert!(html.contains("Fiabilité des notes : "), "{html}");
    assert!(
        html.contains("title=\"Indice KR-20"),
        "the index's name in the tooltip only: {html}"
    );
    assert!(!html.contains("Petite classe"), "40 copies: {html}");
    assert!(html.contains("Écart-type "), "{html}");
    assert!(
        html.contains("role=\"img\" aria-label=\"0 à 2 : "),
        "the histogram read aloud: {html}"
    );
    assert!(
        html.contains("Acquis : 75 % et plus · Fragile : de 50 à 74 %"),
        "the code's thresholds: {html}"
    );
    assert_eq!(
        html.matches("aria-label=\"Fiche de révision de ce candidat\"")
            .count(),
        40,
        "one sheet per copy"
    );
    assert_eq!(
        html.matches("aria-label=\"Chronologie de cette copie\"")
            .count(),
        40,
        "one timeline per copy"
    );
    assert!(
        html.contains("class=\"flag-reason\""),
        "copies to look at are marked in the marks, with why: {html}"
    );
    assert!(!html.contains("les meilleurs"), "{html}");
    assert!(!html.contains('\u{2014}'), "no long dash: {html}");
    let faults = mcq_player::icon::contract_faults(&html);
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn a_small_class_is_told_its_figures_are_indications() {
    let (paper, copies) = synthetic();
    let report = analyse(&paper, synth::PAPER_ID, &copies[..6]);
    let html = report_html(&report, &paper, &[], Lang::En);
    assert!(html.contains("Small class (6 copies)"), "{html}");
    assert!(html.contains("Fewer than 8 copies"), "{html}");
    assert!(!html.contains("Reliability of the marks"), "{html}");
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
    assert!(
        html.contains("<strong>Q"),
        "each mistake by its number: {html}"
    );
    assert!(html.contains("printable"), "{html}");
}

/// The synthetic class, opened in a correction as the Studio holds it.
fn corrected() -> (Paper, Correction) {
    let (paper, copies) = synthetic();
    let mut correction = Correction::default();
    correction.package = Some(Package {
        file_name: "paper.mcqpack".into(),
        paper_id: synth::PAPER_ID,
        key: paper.clone(),
        bytes: std::rc::Rc::from(Vec::new()),
    });
    correction.copies = copies;
    (paper, correction)
}

fn before(correction: &Correction) -> Vec<Effect> {
    correction.effects()
}

#[test]
fn a_doubtful_key_is_settled_from_its_page_and_undone_in_one_click() {
    let (paper, mut correction) = corrected();
    let view = |correction: &Correction| {
        let report = correction.report().expect("report");
        let html = question_html(&report, &paper, "loops-3", &before(correction));
        (report, html)
    };

    let (first, html) = view(&correction);
    assert!(html.contains(">Neutraliser</button>"), "{html}");
    assert!(
        html.contains(&format!("Accepter aussi {}", quoted("Choice 2 of loops-3"))),
        "{html}"
    );
    assert!(
        html.contains(&format!(
            "Remplacer la clé par {}",
            quoted("Choice 2 of loops-3")
        )),
        "{html}"
    );
    assert!(html.contains("class=\"class-right\""), "{html}");
    assert!(html.contains(">Sans réponse</span>"), "{html}");
    assert!(html.contains("Ouvrir dans l&#39;éditeur"), "{html}");

    correction.decide(Adjustment::rekey("loops-3", &["loops-3-o2"]));
    let (rekeyed, html) = view(&correction);
    assert!(rekeyed.mean_mark > first.mean_mark);
    assert!(
        html.contains(&format!(
            "» : corrigé rectifié, bonne réponse {}",
            quoted("Choice 2 of loops-3")
        )),
        "{html}"
    );
    let was = format!("{:.1}", first.mean_mark.expect("mean")).replace('.', ",");
    assert!(
        html.contains(&format!(" · moyenne {was} → ")),
        "the effect on the mean: {html}"
    );
    // V2-02: the marks that moved are named, not only the mean.
    assert!(
        html.contains(" note change\u{a0}: ") || html.contains(" notes changent\u{a0}: "),
        "the marks that changed: {html}"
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
    assert!(!html.contains(">Neutraliser</button>"), "{html}");
    assert!(
        html.contains("aria-label=\"Annuler cette décision\""),
        "{html}"
    );
    let report = report_html(&neutral, &paper, &before(&correction), Lang::Fr);
    assert!(
        report.contains("neutralisée : hors barème"),
        "the decision shows in the report too: {report}"
    );

    correction.undo("loops-3");
    let (undone, _) = view(&correction);
    assert_eq!(undone, first);
}

#[test]
fn any_question_accepts_another_answer_as_well() {
    let (paper, mut correction) = corrected();
    let question = &paper.questions[0];
    let wrong = question
        .options
        .iter()
        .find(|o| !o.is_correct)
        .expect("a wrong option");
    let first = correction.report().expect("report");
    correction.decide(mcq_analysis::decision::also(
        &correction.adjustments,
        &question.id,
        &wrong.id,
    ));
    let after = correction.report().expect("report");
    assert!(after.mean_mark >= first.mean_mark);
    let html = question_html(&after, &paper, &question.id, &before(&correction));
    assert!(html.contains("acceptée aussi"), "{html}");
    assert!(
        !html.contains(&format!("Accepter aussi {}", quoted(&wrong.text))),
        "already accepted: {html}"
    );
}

#[test]
fn tables_sort_by_any_column_both_ways() {
    let (paper, copies) = synthetic();
    let report = analyse(&paper, synth::PAPER_ID, &copies);
    let mut marks = mark_rows(&report);
    sort_marks(&mut marks, Sort::default().toggle(1));
    assert!(marks.windows(2).all(|w| w[0].mark <= w[1].mark));
    sort_marks(&mut marks, Sort::default().toggle(1).toggle(1));
    assert!(marks.windows(2).all(|w| w[0].mark >= w[1].mark));
    sort_marks(&mut marks, Sort::default());
    assert!(
        marks
            .windows(2)
            .all(|w| w[0].name.to_lowercase() <= w[1].name.to_lowercase())
    );

    let mut questions = question_rows(&report, &paper);
    assert_eq!(questions.len(), paper.questions.len());
    assert!(questions.iter().all(|q| !q.statement.contains('$')));
    sort_questions(&mut questions, Sort::default().toggle(2));
    assert!(
        questions
            .windows(2)
            .all(|w| w[0].shares[0] <= w[1].shares[0])
    );
    // V1-08: right, partly right, wrong and blank make the whole class on every line.
    assert!(
        questions
            .iter()
            .all(|q| q.shares.iter().sum::<u32>() == 100)
    );
    sort_questions(&mut questions, Sort::default().toggle(7).toggle(7));
    let ds: Vec<f64> = questions.iter().filter_map(|q| q.discrimination).collect();
    assert!(ds.windows(2).all(|w| w[0] >= w[1]));
    sort_questions(&mut questions, Sort::default());
    assert!(questions.windows(2).all(|w| w[0].number < w[1].number));
}

#[test]
fn a_correction_comes_back_as_it_was_left() {
    let mut rng = TestRng(19);
    let teacher = Identity::generate(&mut rng);
    let (package, copies) = exam(&teacher, &mut rng, &["Alex Example", "Sam Sample"]);
    let mut c = Correction::default();
    c.add_file("exam.mcqpack", package, Some(&teacher));
    c.add_file("a.mcqres", copies[0].clone(), Some(&teacher));
    c.add_file("b.mcqres", copies[1].clone(), Some(&teacher));
    let id = c.package.as_ref().expect("package").key.questions[0]
        .id
        .clone();
    c.decide(Adjustment::neutralize(&id));
    let kept = c.session();
    assert!(!kept.is_empty());

    let mut back = Correction::default();
    back.restore(&kept, Some(&teacher));
    assert!(back.restored);
    assert_eq!(back.copies.len(), 2);
    assert_eq!(back.adjustments, c.adjustments);
    assert_eq!(back.report(), c.report());
    assert!(back.refused.is_empty(), "{:?}", back.refused);

    // Emptying keeps the paper and drops the copies and the decisions.
    back.clear_copies();
    assert!(back.copies.is_empty() && back.adjustments.is_empty());
    assert!(back.package.is_some());
    let mut again = Correction::default();
    again.restore(&back.session(), Some(&teacher));
    assert!(again.copies.is_empty() && again.package.is_some());

    // Nothing to keep: nothing written.
    assert!(Correction::default().session().is_empty());
}

#[test]
fn a_paper_published_again_does_not_drop_the_copies_of_the_first() {
    let mut rng = TestRng(23);
    let teacher = Identity::generate(&mut rng);
    let (first, copies) = exam(&teacher, &mut rng, &["Alex Example"]);
    let (second, _) = exam(&teacher, &mut rng, &[]);
    let mut c = Correction::default();
    c.add_file("exam.mcqpack", first, Some(&teacher));
    c.add_file("a.mcqres", copies[0].clone(), Some(&teacher));
    c.add_file("exam (2).mcqpack", second, Some(&teacher));
    assert_eq!(
        c.package.as_ref().map(|p| p.file_name.as_str()),
        Some("exam.mcqpack"),
        "the copies answer the first publication"
    );
    assert_eq!(c.others.len(), 1);
    assert_eq!(c.report().expect("report").students.len(), 1);
    let aside = c.others[0].paper_id;
    c.drop_other(aside);
    assert!(c.others.is_empty());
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
    let (paper, copies) = synthetic_with_formula_and_code();
    let report = analyse(&paper, synth::PAPER_ID, &copies);
    let html = report_html(&report, &paper, &[], Lang::Fr);
    let fraction = "<mfrac><mn>5</mn><mn>6</mn></mfrac>";
    let rival = html
        .find("le mieux réussi ont choisi «<span class=\"quoted\"><math")
        .unwrap_or_else(|| panic!("formula in the sentence: {html}"));
    assert!(html[rival..].contains(fraction), "{html}");
    // The shared confusion: code rendered, raw HTML from the paper shown as text.
    assert!(
        html.contains(&format!(
            "ont répondu {}",
            quoted("<code>7</code> &lt;b&gt;")
        )),
        "{html}"
    );
    assert!(!html.contains(r"\frac") && !html.contains("`7`"), "{html}");
    let page = question_html(&report, &paper, "loops-3", &[]);
    let accept = page
        .find("Accepter aussi «<span class=\"quoted\"><math")
        .unwrap_or_else(|| panic!("formula in the button: {page}"));
    assert!(page[accept..].contains(fraction), "{page}");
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
    let paper = small_paper();
    let copy = small_copy(&paper, [&["q0-o0"], &[]]);
    let report = analyse(&paper, [7; 16], std::slice::from_ref(&copy));
    let html = report_html(&report, &paper, &[], Lang::Fr);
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

/// V2-05: corrected on a browser whose editor holds another paper, the question's page does not
/// offer to open it there, and says what to do.
#[test]
fn a_question_not_in_this_editor_is_not_offered_to_edit() {
    let (paper, copies) = synthetic();
    let report = analyse(&paper, synth::PAPER_ID, &copies);
    let id = paper.questions[0].id.clone();
    let here = question_html_in(&report, &paper, &id, &[], true);
    let label = FR.correction.open_in_editor.replace('\'', "&#39;");
    assert!(here.contains(&label), "{here}");
    let elsewhere = question_html_in(&report, &paper, &id, &[], false);
    assert!(!elsewhere.contains(&label), "{elsewhere}");
    assert!(elsewhere.contains("importez d"), "{elsewhere}");
}

#[test]
fn locking_the_key_seals_the_correction_and_another_key_loses_nothing() {
    let mut rng = TestRng(23);
    let amira = Identity::generate(&mut rng);
    let julien = Identity::generate(&mut rng);
    let (package, copies) = exam(&amira, &mut rng, &["Alex Example", "Sam Sample"]);
    let (theirs, their_copies) = exam(&julien, &mut rng, &["Other Class"]);
    let mut c = Correction::default();
    c.add_file("exam.mcqpack", package, Some(&amira));
    c.add_file("a.mcqres", copies[0].clone(), Some(&amira));
    c.add_file("b.mcqres", copies[1].clone(), Some(&amira));
    let id = c.package.as_ref().expect("package").key.questions[0]
        .id
        .clone();
    c.decide(Adjustment::neutralize(&id));
    let report = c.report();
    let kept = c.session();
    assert!(c.is_open());

    // Locked: nothing readable stays, the same files are kept, the decisions too.
    c.lock();
    assert!(!c.is_open());
    assert!(c.package.is_none() && c.copies.is_empty() && c.report().is_none());
    assert_eq!(c.pending(), 3);
    assert_eq!(c.pending_copies(), 2);
    assert_eq!(c.session(), kept);

    // Another teacher's key: Amira's files are set aside, not refused, and kept.
    c.open_pending(&julien);
    assert!(c.refused.is_empty(), "{:?}", c.refused);
    assert_eq!(c.foreign(), 3);
    assert_eq!(c.pending(), 0);
    c.add_file("theirs.mcqpack", theirs, Some(&julien));
    c.add_file("o.mcqres", their_copies[0].clone(), Some(&julien));
    assert_eq!(c.copies.len(), 1);
    let both = c.session();
    let mut back = Correction::default();
    back.restore(&both, Some(&julien));
    assert_eq!(back.foreign(), 3);
    assert!(back.refused.is_empty(), "{:?}", back.refused);

    // Locked again and Amira's key unlocked: her correction comes back whole, his set aside.
    c.lock();
    c.open_pending(&amira);
    assert_eq!(c.copies.len(), 2);
    assert_eq!(c.foreign(), 2);
    assert_eq!(c.report(), report);
}

#[test]
fn before_unlocking_correct_says_the_correction_is_kept_not_zero_copies() {
    use mcq_studio::correct::locked_line;
    let c = FR.correction;
    let line = locked_line(Some("Sample paper"), 2, c).expect("line");
    assert!(
        line.starts_with("Votre correction en cours (Sample paper, 2 copies) est gardée ici"),
        "{line}"
    );
    assert!(!line.contains("0 copie"), "{line}");
    let one = locked_line(None, 1, EN.correction).expect("line");
    assert_eq!(
        one,
        "Your correction in progress (1 copy) is kept here: unlock your key above to reopen it."
    );
    let paper = locked_line(Some("Sample paper"), 0, EN.correction).expect("line");
    assert!(
        paper.starts_with("The paper “Sample paper” is kept here"),
        "{paper}"
    );
    assert_eq!(locked_line(None, 0, c), None);
}

/// A copy to look at closely says why under its name: the other student of an identical pair,
/// the times out of the window; extra time declared is no reason at all.
#[test]
fn a_flagged_copy_says_why() {
    use mcq_analysis::Anomaly;
    use mcq_model::TimeExtension;
    let identical = Anomaly::Identical {
        first: "Ana".into(),
        second: "Bob".into(),
        shared_wrong: 3,
    };
    assert_eq!(
        flag_reason(&identical, "Ana", EN.correction),
        "same answers as Bob"
    );
    assert_eq!(
        flag_reason(&identical, "Bob", FR.correction),
        "mêmes réponses que Ana"
    );
    let away = Anomaly::LeftWindow {
        name: "Ana".into(),
        times: 3,
        seconds_away: 90,
    };
    assert_eq!(
        flag_reason(&away, "Ana", FR.correction),
        "3 sorties de la fenêtre"
    );
    let (paper, copies) = synthetic();
    let mut report = analyse(&paper, synth::PAPER_ID, &copies);
    let names: Vec<String> = report.students.iter().map(|s| s.name.clone()).collect();
    report.anomalies = vec![
        Anomaly::Identical {
            first: names[0].clone(),
            second: names[1].clone(),
            shared_wrong: 3,
        },
        Anomaly::LeftWindow {
            name: names[0].clone(),
            times: 3,
            seconds_away: 90,
        },
        Anomaly::ExtraTime {
            name: names[2].clone(),
            extension: TimeExtension::Third,
        },
    ];
    let rows = mark_rows(&report);
    let concerns = |name: &str| {
        rows.iter()
            .find(|r| r.name == name)
            .map(|r| r.concerns.len())
    };
    assert_eq!(concerns(&names[0]), Some(2));
    assert_eq!(concerns(&names[1]), Some(1));
    assert_eq!(concerns(&names[2]), Some(0));
}

/// The same attempt at two moments: after the first answer, and handed in.
fn attempt(teacher: &Identity, rng: &mut TestRng, name: &str) -> (Vec<u8>, [Vec<u8>; 3]) {
    let (package, _) = exam(teacher, rng, &[]);
    let paper = mcq_crypto::open_answer_key(&package, mcq_crypto::KeyUnlock::Teacher(teacher))
        .expect("key");
    let header = mcq_crypto::inspect(&package).expect("header");
    let mut session = Session::new(&paper, header.paper_id, name);
    let mut seal = |copy: &Submission| {
        mcq_crypto::seal_result(&header, copy, rng)
            .expect("seal")
            .bytes
    };
    let first = session.items[0].option_order[0].clone();
    session.toggle(&paper, &first);
    let draft = seal(&session.draft());
    session.go_to(1);
    let second = session.items[1].option_order[0].clone();
    session.toggle(&paper, &second);
    let copy = session.submit();
    // Sealed again after a reload: other bytes, the same copy.
    (package, [draft, seal(&copy), seal(&copy)])
}

/// A copy as the exam room gives it, from the attempt `desk`.
fn collected(desk: &str, sealed: Vec<u8>) -> mcq_studio::host::Collected {
    mcq_studio::host::Collected {
        desk: desk.to_string(),
        file_name: format!("{desk}.mcqres"),
        sealed,
    }
}

#[test]
fn one_attempt_received_three_times_is_one_student() {
    let mut rng = TestRng(31);
    let teacher = Identity::generate(&mut rng);
    let (package, [draft, copy, again]) = attempt(&teacher, &mut rng, "Léa Fictive");
    let mut c = Correction::default();
    c.add_file("x.mcqpack", package, Some(&teacher));
    c.collect(collected("1", draft.clone()), Some(&teacher));
    assert_eq!(c.copies.len(), 1);
    c.collect(collected("1", copy), Some(&teacher));
    c.collect(collected("1", again.clone()), Some(&teacher));
    // Late or out of order, a draft never replaces the copy handed in.
    c.collect(collected("1", draft), Some(&teacher));
    assert_eq!(c.copies.len(), 1);
    let submit = |c: &Correction| c.copies[0].submission.log.last().map(|e| e.kind);
    assert_eq!(submit(&c), Some(LogKind::Submit));
    assert!(c.refused.is_empty(), "{:?}", c.refused);
    // Added by hand, the double is said.
    c.add_file("again.mcqres", again, Some(&teacher));
    assert_eq!(c.refused.last().map(|r| r.1), Some(Refusal::AlreadyIn));
}

#[test]
fn two_students_of_one_name_in_the_room_stay_two() {
    let mut rng = TestRng(34);
    let teacher = Identity::generate(&mut rng);
    let (package, copies) = exam(&teacher, &mut rng, &["Martin"]);
    let key = mcq_crypto::open_answer_key(&package, mcq_crypto::KeyUnlock::Teacher(&teacher));
    let header = mcq_crypto::inspect(&package).expect("header");
    let mut blank = Session::new(&key.expect("key"), header.paper_id, "Martin");
    let blank = mcq_crypto::seal_result(&header, &blank.submit(), &mut rng).expect("seal");
    let mut c = Correction::default();
    c.add_file("x.mcqpack", package, Some(&teacher));
    c.collect(collected("1", copies[0].clone()), Some(&teacher));
    c.collect(collected("2", blank.bytes), Some(&teacher));
    // Even an exact replay of a copy under another attempt adds nothing and removes nothing.
    c.collect(collected("3", copies[0].clone()), Some(&teacher));
    assert_eq!(c.copies.len(), 2);
}

#[test]
fn copies_come_in_a_zip_or_pasted_together() {
    let mut rng = TestRng(32);
    let teacher = Identity::generate(&mut rng);
    let (package, copies) = exam(&teacher, &mut rng, &["Ana", "Ben", "Cléo"]);
    let mut project = mcq_edit::Project::default();
    project.set_source("---\ntitle: x\n---\n");
    let mut c = Correction::default();
    c.add_file("x.mcqpack", package, Some(&teacher));

    let mut text = String::from("Bonjour\n");
    for (name, copy) in ["Ana", "Ben"].iter().zip(&copies) {
        text.push_str(&mcq_player::sealed_text::wrap(name, copy));
    }
    let cut = mcq_player::sealed_text::wrap("Cléo", &copies[2]);
    text.push_str(&cut[..90]);
    assert!(mcq_studio::correction::is_correction_file(
        "mail.txt",
        text.as_bytes()
    ));
    c.add_file("mail.txt", text.into_bytes(), Some(&teacher));
    assert_eq!(c.copies.len(), 2);
    assert_eq!(c.refused.len(), 1, "the copy cut short is told");

    // A paper's own zip is not taken for copies.
    let paper = mcq_edit::qcmz::export(&project).expect("zip");
    assert!(!mcq_studio::correction::is_correction_file("x.zip", &paper));
}

#[test]
fn the_rooms_paper_is_analysed_alone_and_the_former_class_kept() {
    let mut rng = TestRng(33);
    let teacher = Identity::generate(&mut rng);
    let (old, former) = exam(&teacher, &mut rng, &["Ana", "Ben", "Cléo"]);
    let (new, now) = exam(&teacher, &mut rng, &["Dan"]);
    let mut c = Correction::default();
    c.add_file("old.mcqpack", old, Some(&teacher));
    for copy in former {
        c.add_file("old.mcqres", copy, Some(&teacher));
    }
    let id = mcq_crypto::inspect(&new).expect("header").paper_id;
    c.add_file("new.mcqpack", new, Some(&teacher));
    c.focus(id);
    c.collect(collected("Dan", now[0].clone()), Some(&teacher));
    let report = c.report().expect("report");
    assert_eq!(report.students.len(), 1);
    assert_eq!(report.left_out(), 0);
    assert_eq!(c.copies.len(), 4);
    // It stays so after a restart.
    let mut back = Correction::default();
    back.restore(&c.session(), Some(&teacher));
    assert_eq!(back.report().expect("report").students.len(), 1);
}
