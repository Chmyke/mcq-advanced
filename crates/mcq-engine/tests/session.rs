//! Exam scenarios on fictional papers.

use mcq_engine::{
    Session, TickGap, decode_session, encode_session, format_duration, name_key, normalize_name,
    plain_letter, similar_names,
};
use mcq_model::{AnswerOption, Block, LogKind, Paper, Question, Theme, TimeExtension};

const ID: [u8; 16] = [3; 16];

/// `n` questions over `t` themes, 4 options each; question 0 has two correct options.
fn paper(n: usize, t: usize) -> Paper {
    let mut paper = Paper::new();
    paper.title = "Engine paper".into();
    for i in 0..t {
        paper.themes.push(Theme {
            id: format!("t{i}"),
            title: format!("Theme {i}"),
            ..Theme::default()
        });
    }
    for i in 0..n {
        let id = format!("q{i}");
        paper.questions.push(Question {
            options: (0..4)
                .map(|k| AnswerOption {
                    id: format!("{id}-o{}", k + 1),
                    text: format!("Option {k}"),
                    is_correct: k == 0 || (i == 0 && k == 1),
                    ..AnswerOption::default()
                })
                .collect(),
            id,
            theme_id: format!("t{}", i % t),
            body: vec![Block::Text(format!("Question {i}?"))],
            ..Question::default()
        });
    }
    paper
}

fn order(session: &Session) -> Vec<&str> {
    session
        .items
        .iter()
        .map(|i| i.question_id.as_str())
        .collect()
}

#[test]
fn same_student_same_order_other_student_other_order() {
    let p = paper(12, 3);
    let a = Session::new(&p, ID, "Alex Example");
    let again = Session::new(&p, ID, "  alex   EXAMPLE ");
    let b = Session::new(&p, ID, "Sam Sample");
    assert_eq!(order(&a), order(&again));
    assert_eq!(a.items[0].option_order, again.items[0].option_order);
    assert_ne!(order(&a), order(&b));
    let mut sorted = order(&a);
    sorted.sort_unstable();
    let mut expected: Vec<_> = p.questions.iter().map(|q| q.id.as_str()).collect();
    expected.sort_unstable();
    assert_eq!(sorted, expected, "every question exactly once");
}

#[test]
fn shuffled_themes_are_interleaved() {
    let p = paper(9, 3);
    let s = Session::new(&p, ID, "Alex Example");
    let themes: Vec<_> = s
        .items
        .iter()
        .map(|i| p.question(&i.question_id).expect("exists").theme_id.clone())
        .collect();
    for window in themes.chunks(3) {
        let mut w = window.to_vec();
        w.sort();
        w.dedup();
        assert_eq!(w.len(), 3, "each round shows each theme once: {themes:?}");
    }
}

#[test]
fn no_shuffle_keeps_source_order() {
    let mut p = paper(5, 2);
    p.shuffle_questions = false;
    p.shuffle_options = false;
    let s = Session::new(&p, ID, "Alex Example");
    assert_eq!(order(&s), ["q0", "q1", "q2", "q3", "q4"]);
    assert_eq!(
        s.items[1].option_order,
        ["q1-o1", "q1-o2", "q1-o3", "q1-o4"]
    );
}

fn ordered(n: usize) -> (Paper, Session) {
    let mut p = paper(n, 1);
    p.shuffle_questions = false;
    p.shuffle_options = false;
    let s = Session::new(&p, ID, "Alex Example");
    (p, s)
}

#[test]
fn single_answer_replaces_multiple_answer_adds() {
    let (p, mut s) = ordered(2);
    assert!(s.toggle(&p, "q0-o1"));
    assert!(s.toggle(&p, "q0-o3"));
    assert_eq!(
        s.items[0].selected,
        ["q0-o1", "q0-o3"],
        "q0 has two correct options"
    );
    assert!(s.toggle(&p, "q0-o1"));
    assert_eq!(s.items[0].selected, ["q0-o3"]);

    s.next();
    assert!(s.toggle(&p, "q1-o1"));
    assert!(s.toggle(&p, "q1-o2"));
    assert_eq!(s.items[1].selected, ["q1-o2"]);
    assert!(
        !s.toggle(&p, "q0-o1"),
        "options of another question are ignored"
    );
    let kinds: Vec<_> = s.log.iter().map(|e| e.kind).collect();
    assert_eq!(
        kinds,
        [
            LogKind::Tick,
            LogKind::Tick,
            LogKind::Untick,
            LogKind::Tick,
            LogKind::Untick,
            LogKind::Tick
        ]
    );
}

#[test]
fn navigation_and_flags() {
    let (_, mut s) = ordered(4);
    s.previous();
    assert_eq!(s.current, 0);
    s.go_to(9);
    assert_eq!(s.current, 0);
    s.go_to(3);
    s.next();
    assert_eq!(s.current, 3);
    assert!(!s.next_flagged());
    s.toggle_flag();
    s.go_to(1);
    s.toggle_flag();
    s.go_to(2);
    assert!(s.next_flagged());
    assert_eq!(s.current, 3);
    assert!(s.next_flagged());
    assert_eq!(s.current, 1, "wraps around");
    assert_eq!(s.flagged_count(), 2);
}

#[test]
fn time_goes_to_the_question_on_screen() {
    let (_, mut s) = ordered(2);
    s.tick(5);
    s.next();
    s.tick(7);
    assert_eq!(s.elapsed_seconds, 12);
    assert_eq!((s.items[0].seconds_spent, s.items[1].seconds_spent), (5, 7));
}

#[test]
fn deadline_warning_and_overtime_never_block() {
    let (mut p, mut s) = ordered(2);
    p.duration_minutes = 10;
    s.tick(299);
    let t = s.time_status(&p);
    assert_eq!((t.limit_seconds, t.remaining_seconds), (600, 301));
    assert!(!t.final_warning);
    s.tick(1);
    assert!(s.time_status(&p).final_warning);
    s.tick(400);
    let t = s.time_status(&p);
    assert_eq!((t.remaining_seconds, t.overtime_seconds), (0, 100));
    assert!(!t.final_warning);
    assert!(s.toggle(&p, "q0-o1"), "still answerable after the time");

    p.duration_minutes = 0;
    let t = s.time_status(&p);
    assert_eq!(
        (t.limit_seconds, t.overtime_seconds, t.lead_seconds),
        (0, 0, 0)
    );
}

#[test]
fn pace_alert_fires_once_and_rearms() {
    let (mut p, mut s) = ordered(10);
    p.duration_minutes = 10; // 60 s per question
    s.tick(179);
    assert!(!s.time_status(&p).show_pace_alert);
    s.tick(1);
    let t = s.time_status(&p);
    assert!(t.show_pace_alert);
    assert!(!t.on_pace);
    assert_eq!(t.lead_seconds, -180);
    s.tick(1);
    assert!(!s.time_status(&p).show_pace_alert, "once per lag");
    for (i, q) in ["q0", "q1", "q2"].iter().enumerate() {
        s.go_to(i);
        s.toggle(&p, &format!("{q}-o2"));
    }
    let t = s.time_status(&p);
    assert!(!s.pace_alerted, "re-armed within one budget");
    assert!(t.on_pace, "caught up: the alert comes down (V2-17)");
}

#[test]
fn a_short_exam_is_not_warned_from_its_first_second() {
    let (mut p, mut s) = ordered(2);
    p.duration_minutes = 5;
    s.tick(1);
    assert!(!s.time_status(&p).final_warning);
    s.tick(290);
    assert!(!s.time_status(&p).final_warning);
}

#[test]
fn a_closed_page_counts_its_time_as_a_window_exit() {
    let (_, mut s) = ordered(2);
    s.reopened_after(40);
    assert_eq!(s.elapsed_seconds, 0, "nothing counts before the start");
    s.tick(10);
    s.reopened_after(40);
    assert_eq!(
        (s.elapsed_seconds, s.focus_losses, s.seconds_away),
        (50, 1, 40)
    );
    assert_eq!(
        s.log.iter().map(|e| e.kind).collect::<Vec<_>>(),
        [LogKind::FocusLost, LogKind::FocusBack]
    );
    assert_eq!(s.items[0].seconds_spent, 10, "no question took that time");

    // Hidden, then closed: the exit is already logged.
    s.focus_lost();
    s.reopened_after(5);
    assert_eq!((s.focus_losses, s.seconds_away), (2, 45));

    s.submit();
    s.reopened_after(100);
    assert_eq!(s.elapsed_seconds, 55, "a handed-in copy never changes");
}

#[test]
fn true_or_false_keeps_its_order_when_options_are_shuffled() {
    let mut p = paper(1, 2);
    p.questions[0].options.truncate(2);
    p.questions[0].options[0].text = "Vrai".to_string();
    p.questions[0].options[1].text = "Faux".to_string();
    for seed in 0..20_u8 {
        let s = Session::new(&p, [seed; 16], "Alex Example");
        assert_eq!(s.items[0].option_order, ["q0-o1", "q0-o2"], "seed {seed}");
    }
}

#[test]
fn focus_events_are_counted_and_logged() {
    let (_, mut s) = ordered(1);
    s.focus_lost();
    s.focus_back(12);
    assert_eq!((s.focus_losses, s.seconds_away), (1, 12));
    assert_eq!(s.log.len(), 2);
}

#[test]
fn submission_freezes_the_session() {
    let (p, mut s) = ordered(2);
    s.toggle(&p, "q0-o1");
    s.tick(30);
    let copy = s.submit();
    assert_eq!(copy.answers.len(), 2);
    assert_eq!(copy.answers[0].selected, ["q0-o1"]);
    assert_eq!(copy.elapsed_seconds, 30);
    assert_eq!(copy.log.last().map(|e| e.kind), Some(LogKind::Submit));
    assert!(!s.toggle(&p, "q0-o2"));
    s.tick(10);
    s.toggle_flag();
    assert_eq!(s.submit(), copy, "a second submit gives the same copy");
}

#[test]
fn autosave_round_trips_and_refuses_damage() {
    let (p, mut s) = ordered(3);
    s.toggle(&p, "q0-o2");
    s.toggle_flag();
    s.next();
    s.tick(42);
    s.focus_lost();
    let bytes = encode_session(&s);
    assert_eq!(decode_session(&bytes), Ok(s.clone()));
    for len in 0..bytes.len() {
        assert!(decode_session(&bytes[..len]).is_err(), "length {len}");
    }
}

#[test]
fn helpers() {
    assert_eq!(format_duration(42), "42 s");
    assert_eq!(format_duration(185), "3 min 05 s");
    assert_eq!(normalize_name("  Alex \t Example "), "Alex Example");
}

#[test]
fn a_name_key_ignores_case_accents_and_spaces() {
    let key = name_key("Inès Morel");
    assert_eq!(key, "INES MOREL");
    for typed in ["ines morel", "  INÈS   morel ", "Ines Morel", "inés morel"] {
        assert_eq!(name_key(typed), key, "{typed}");
    }
    assert_eq!(name_key("Zoë O\u{2019}Brien"), name_key("zoe o'brien"));
    assert_eq!(name_key("Lætitia Çelik"), "LAETITIA CELIK");
    assert_eq!(name_key("Œdipe Łukasz Šárka"), "OEDIPE LUKASZ SARKA");
    assert_eq!(name_key("Jürgen Groß"), "JURGEN GROSS");
    assert_ne!(name_key("Ines Morel"), name_key("Inès Morelle"));
    // Letters outside the Latin table keep their own key.
    assert_eq!(name_key("Олег"), "ОЛЕГ");
    assert_eq!(plain_letter('é'), Some('e'));
    assert_eq!(plain_letter('x'), None);
}

#[test]
fn the_pace_gauge_shares_the_time_evenly_and_goes_away_past_the_limit() {
    let mut p = paper(10, 2);
    p.duration_minutes = 10;
    let mut s = Session::new(&p, [7; 16], "Alex Example");
    let gauge = s.pace(&p).expect("a limit");
    assert_eq!(gauge.share_seconds, 60);
    s.tick(20);
    let first = s.items[0].option_order[0].clone();
    s.toggle(&p, &first);
    s.next();
    s.tick(90);
    let gauge = s.pace(&p).expect("gauge");
    assert_eq!(gauge.current_seconds, 90);
    // One answer is worth 60 s of the pace; 110 s have gone.
    assert_eq!(gauge.lead_seconds, -50);
    assert!((gauge.time_fraction - 110.0 / 600.0).abs() < 1e-9);
    s.tick(600);
    assert_eq!(s.pace(&p), None, "past the limit");
    let mut free = paper(3, 1);
    free.duration_minutes = 0;
    assert_eq!(Session::new(&free, [7; 16], "A").pace(&free), None);
}

#[test]
fn extra_time_stretches_the_limit_the_pace_and_the_overtime() {
    let (mut p, mut s) = ordered(10);
    p.duration_minutes = 30;
    assert!(s.set_extension(TimeExtension::Third));
    let t = s.time_status(&p);
    assert_eq!((t.limit_seconds, t.remaining_seconds), (2400, 2400));
    assert_eq!(s.pace(&p).map(|g| g.share_seconds), Some(240));
    s.tick(1900);
    assert!(
        !s.time_status(&p).final_warning,
        "warned on the student's own limit"
    );
    s.tick(600);
    assert_eq!(s.time_status(&p).overtime_seconds, 100);
    assert_eq!(s.submit().extension, TimeExtension::Third);

    for (extension, limit) in [
        (TimeExtension::None, 1800),
        (TimeExtension::Half, 2700),
        (TimeExtension::Double, 3600),
        (TimeExtension::Untimed, 0),
    ] {
        let (_, mut s) = ordered(10);
        s.set_extension(extension);
        assert_eq!(s.limit_seconds(&p), limit, "{extension:?}");
    }
}

#[test]
fn untimed_shows_no_clock_pace_or_alert() {
    let (mut p, mut s) = ordered(4);
    p.duration_minutes = 10;
    s.set_extension(TimeExtension::Untimed);
    s.tick(5000);
    let t = s.time_status(&p);
    assert_eq!((t.limit_seconds, t.overtime_seconds), (0, 0));
    assert!(!t.show_pace_alert && !t.final_warning);
    assert!(s.pace(&p).is_none());
}

#[test]
fn extra_time_is_declared_before_the_start_only() {
    let (_, mut s) = ordered(2);
    s.tick(1);
    assert!(!s.set_extension(TimeExtension::Double));
    assert_eq!(s.extension, TimeExtension::None);
    let (_, mut s) = ordered(2);
    s.submit();
    assert!(!s.set_extension(TimeExtension::Double));
}

#[test]
fn autosave_keeps_the_extension_and_old_saves_resume_without_one() {
    let (_, mut s) = ordered(2);
    s.set_extension(TimeExtension::Half);
    let bytes = encode_session(&s);
    assert_eq!(decode_session(&bytes), Ok(s.clone()));

    // A version 1 save: no extension byte after the pace flag, no reported flags.
    let mut old = version_2_save(&s);
    let at = 4 + 1 + 16 + 4 + s.student_name.len() + 4 + 4 + 1 + 4 + 4 + 1;
    old.remove(at);
    old[4] = 1;
    let resumed = decode_session(&old).expect("version 1");
    assert_eq!(resumed.extension, TimeExtension::None);
    assert_eq!(resumed.items, s.items);
}

/// The session as a version 2 build saved it: no reported flag after each item's `flagged`.
fn version_2_save(s: &Session) -> Vec<u8> {
    let mut bytes = encode_session(s);
    let mut at = 4 + 1 + 16 + 4 + s.student_name.len() + 4 + 4 + 1 + 4 + 4 + 1 + 1 + 4;
    for item in &s.items {
        at += 4 + item.question_id.len() + 1;
        bytes.remove(at);
        at += 4 + 4;
        at += item.option_order.iter().map(|o| 4 + o.len()).sum::<usize>();
        at += 4 + item.selected.iter().map(|o| 4 + o.len()).sum::<usize>();
    }
    bytes[4] = 2;
    bytes
}

#[test]
fn a_report_is_independent_of_the_flag_and_never_moves() {
    let (p, mut s) = ordered(4);
    s.go_to(1);
    s.toggle(&p, "q1-o2");
    s.toggle_report();
    assert_eq!(s.current, 1, "reporting stays on the question");
    assert!(s.items[1].reported);
    assert!(!s.items[1].flagged, "a report is not a flag");
    assert_eq!(s.items[1].selected, ["q1-o2"], "nor an answer");
    assert!(
        !s.next_flagged(),
        "a reported question is not a flagged one"
    );
    assert_eq!(s.current, 1);

    s.toggle_flag();
    assert!(s.items[1].reported && s.items[1].flagged);
    s.toggle_report();
    assert!(!s.items[1].reported);
    assert!(s.items[1].flagged, "withdrawing the report keeps the flag");
    s.toggle_report();
    s.toggle_flag();
    assert!(
        s.items[1].reported && !s.items[1].flagged,
        "and unflagging keeps the report"
    );
    assert_eq!((s.reported_count(), s.flagged_count()), (1, 0));
    assert_eq!(s.current, 1);
}

#[test]
fn the_copy_carries_the_reports_and_keeps_the_flags_private() {
    let (_, mut s) = ordered(3);
    s.toggle_report();
    s.go_to(2);
    s.toggle_flag();
    let copy = s.submit();
    let reported: Vec<bool> = copy.answers.iter().map(|a| a.reported).collect();
    assert_eq!(reported, [true, false, false]);
    s.go_to(1);
    s.toggle_report();
    assert!(!s.items[1].reported, "a handed-in copy no longer changes");
    assert_eq!(s.submit(), copy);
}

#[test]
fn autosave_keeps_the_reports_and_old_saves_resume_without_them() {
    let (_, mut s) = ordered(3);
    s.go_to(1);
    s.toggle_report();
    s.toggle_flag();
    let bytes = encode_session(&s);
    assert_eq!(decode_session(&bytes), Ok(s.clone()));
    let resumed = decode_session(&version_2_save(&s)).expect("version 2");
    assert!(resumed.items.iter().all(|i| !i.reported));
    assert!(resumed.items[1].flagged);
    assert_eq!(resumed.current, 1);
}

#[test]
fn the_last_minute_is_told_apart_from_the_last_five() {
    let (mut p, mut s) = ordered(2);
    p.duration_minutes = 10;
    s.tick(539);
    let t = s.time_status(&p);
    assert!(t.final_warning && !t.last_minute);
    s.tick(1);
    let t = s.time_status(&p);
    assert!(t.final_warning && t.last_minute, "60 s left");
    s.tick(60);
    let t = s.time_status(&p);
    assert!(
        !t.last_minute && t.remaining_seconds == 0,
        "time up is its own state"
    );
    // The limit counts the declared extra time: 13 min 20 s for a third more.
    let (mut p, mut s) = ordered(2);
    p.duration_minutes = 10;
    assert!(s.set_extension(TimeExtension::Third));
    s.tick(760);
    let t = s.time_status(&p);
    assert_eq!(
        (t.limit_seconds, t.remaining_seconds, t.overtime_seconds),
        (800, 40, 0)
    );
    assert!(t.last_minute);
}

#[test]
fn an_announced_count_tells_short_and_long_ticks_apart() {
    let (mut p, mut s) = ordered(2);
    // q0 asks for two boxes.
    assert_eq!(
        s.tick_gap(&p, 0),
        None,
        "nothing ticked is unanswered, not short"
    );
    s.toggle(&p, "q0-o1");
    assert_eq!(s.tick_gap(&p, 0), Some(TickGap::Fewer));
    s.toggle(&p, "q0-o3");
    assert_eq!(s.tick_gap(&p, 0), None);
    s.toggle(&p, "q0-o4");
    assert_eq!(s.tick_gap(&p, 0), Some(TickGap::More));
    assert_eq!(s.tick_gaps(&p, TickGap::More), vec![0]);
    assert!(s.tick_gaps(&p, TickGap::Fewer).is_empty());
    s.next();
    s.toggle(&p, "q1-o2");
    assert_eq!(
        s.tick_gap(&p, 1),
        None,
        "a single answer has no count to miss"
    );
    // A hidden count stays hidden.
    p.show_answer_count = false;
    assert_eq!(s.tick_gap(&p, 0), None);
}

#[test]
fn close_names_are_one_slip_apart_or_the_same_words() {
    assert!(
        similar_names("Hugo Bernard", "Hugo Bernad"),
        "a letter missing"
    );
    assert!(
        similar_names("Hugo Bernard", "hugo  bernard"),
        "case and spaces"
    );
    assert!(
        similar_names("Inès Morel", "Ines Morle"),
        "two letters swapped, accent dropped"
    );
    assert!(
        similar_names("Hugo Bernard", "Hugo Bernart"),
        "a letter changed"
    );
    assert!(
        similar_names("Hugo Bernard", "Hugo Bernardd"),
        "a letter added"
    );
    assert!(
        similar_names("Hugo Bernard", "Bernard Hugo"),
        "words swapped"
    );
    assert!(
        similar_names("Hugo Bernard", "HugoBernard"),
        "a space missing"
    );
    assert!(!similar_names("Hugo Bernard", "Hugo Bertrand"));
    assert!(!similar_names("Emma Rousseau", "Yanis Haddou"));
    assert!(!similar_names("", "A"));
}

#[test]
fn a_new_copy_after_an_unfinished_one_keeps_its_time_on_record() {
    let (mut p, mut earlier) = ordered(2);
    p.duration_minutes = 10;
    assert!(earlier.set_extension(TimeExtension::Third));
    earlier.tick(250);
    let mut fresh = Session::new(&p, ID, "Alex Exampl");
    fresh.take_time_from(&earlier);
    assert_eq!(
        fresh.elapsed_seconds, 250,
        "the time already used still counts"
    );
    assert_eq!(fresh.extension, TimeExtension::Third);
    assert_eq!(
        (fresh.focus_losses, fresh.seconds_away),
        (1, 250),
        "shown as time away"
    );
    let kinds: Vec<_> = fresh.log.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [LogKind::FocusLost, LogKind::FocusBack]);
    assert!(
        !fresh.set_extension(TimeExtension::Double),
        "no new declaration after that"
    );
    // A handed-in copy, another paper or an untouched copy gives nothing.
    let mut other = Session::new(&p, [9; 16], "Alex Exampl");
    other.take_time_from(&earlier);
    assert_eq!(other.elapsed_seconds, 0);
    earlier.submit();
    let mut late = Session::new(&p, ID, "Alex Exampl");
    late.take_time_from(&earlier);
    assert_eq!(late.elapsed_seconds, 0);
}
