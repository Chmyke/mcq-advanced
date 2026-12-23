//! The player: screens in order (open, identify, intro, exam, hand in, correction), the session
//! saved after every change, and the page events wired to the engine.

use std::rc::Rc;

use dioxus::prelude::*;
use mcq_crypto::{KeyUnlock, OpeningKind, PackageHeader, SealedResult};
use mcq_engine::{Session, TickGap, decode_session, encode_session, similar_names};
use mcq_grade::GradeResult;
use mcq_model::{Paper, TimeExtension};

use crate::icon::{Glyph, Icon, IconButton};
use crate::platform::{self, EVENTS_SCRIPT};
use crate::render::{self, Opened};
use crate::review::{ResultAction, ReviewAction, ReviewState};
use crate::room::{self, Delivery, News, Room};
use crate::texts::{Lang, Texts, interface_for};
use crate::{STYLE, b64};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Welcome,
    Identify,
    Intro,
    Exam,
    Confirm,
    Submitted,
    Review,
}

struct Loaded {
    bytes: Vec<u8>,
    header: PackageHeader,
    cover: render::Cover,
}

impl Loaded {
    /// `title`: the one noted on this device with a copy; `file`: the file the student chose.
    fn new(bytes: Vec<u8>, title: Option<String>, file: Option<String>) -> Option<Loaded> {
        let header = mcq_crypto::inspect(&bytes).ok()?;
        let cover = render::Cover::read(&bytes, &header, title, file);
        Some(Loaded {
            bytes,
            header,
            cover,
        })
    }
}

struct Graded {
    full: Paper,
    result: GradeResult,
    /// The student's formulas and those of the explanations.
    formulas: mcq_math::Formulas,
}

fn save(session: &Session) {
    let key = platform::save_key(&session.paper_id, &session.student_name);
    platform::storage_set(&key, &b64::encode(&encode_session(session)));
    platform::storage_stamp(&key);
}

#[component]
pub fn App() -> Element {
    let mut lang = use_signal(Lang::default);
    // From the link or the browser; an open paper may override it.
    let mut asked = use_signal(Lang::default);
    // Languages the switch cycles through: all of them until a paper is open, then what the
    // paper offers.
    let mut choices = use_signal(|| Lang::ALL.to_vec());
    let mut stage = use_signal(|| Stage::Welcome);
    let mut loaded = use_signal(|| None::<Rc<Loaded>>);
    let mut opened = use_signal(|| None::<Rc<Opened>>);
    let mut session = use_signal(|| None::<Session>);
    let mut sealed = use_signal(|| None::<SealedResult>);
    let mut graded = use_signal(|| None::<Rc<Graded>>);
    let mut error = use_signal(|| None::<&'static str>);
    let mut notice = use_signal(|| None::<&'static str>);
    let mut resumed = use_signal(|| false);
    // The sealed copy went to a file this time; until then the teacher does not have it.
    let mut copy_saved = use_signal(|| false);
    // Remembered with the handed-in copy, so a reload does not say it is still missing.
    use_effect(move || {
        if copy_saved()
            && let Some(s) = session.peek().as_ref().filter(|s| s.submitted)
        {
            platform::remember_copy_out(&platform::save_key(&s.paper_id, &s.student_name), true);
        }
    });
    let mut erased = use_signal(|| false);
    // Dark unless the student picks light; the pick is remembered on this device.
    let mut dark = use_signal(|| true);
    let mut text_scale = use_signal(|| 100_u32);
    // Single-key shortcuts can be turned off (WCAG 2.1.4): speech input then ticks nothing by mistake.
    let mut shortcuts = use_signal(|| true);
    let mut name = use_signal(String::new);
    let mut code = use_signal(String::new);
    let mut end_code = use_signal(String::new);
    let mut away = use_signal(|| None::<u32>);
    let mut review = use_signal(ReviewState::default);
    // The paper's source on this site, for "open in the editor"; empty when the link gave none.
    let mut source = use_signal(String::new);
    // The paper came from a `?paper=` link, so the page's address can be passed on.
    let mut shareable = use_signal(|| false);
    let mut shared = use_signal(|| None::<&'static str>);
    // The papers with a copy left unfinished on this device (id in hex), for the welcome screen.
    let mut unfinished = use_signal(Vec::<(String, render::UnfinishedPaper)>::new);
    // A letter or digit pressed with no answer behind it, said once, until the next action.
    let mut key_hint = use_signal(|| None::<String>);
    let mut can_share = use_signal(|| false);
    // The unfinished copies of the opened paper on this device, for "Resume X's copy".
    let mut resumable = use_signal(Vec::<Session>::new);
    use_effect(move || {
        let paper_id = loaded.read().as_ref().map(|l| l.header.paper_id);
        resumable.set(Vec::new());
        if let Some(id) = paper_id {
            spawn(async move {
                let saved = platform::saved_sessions(&id).await;
                resumable.set(unfinished_sessions(&saved, &id));
            });
        }
    });
    // A name typed close to an unfinished copy's: the copy found and the name typed, until the
    // student says which.
    let mut similar = use_signal(|| None::<(Session, String)>);
    // What the last save or share did ("File downloaded: ..."), until the next one.
    let mut save_message = use_signal(|| None::<String>);
    let mut erase_asking = use_signal(|| false);
    // The window was left and the student came back: how many times in all, said once.
    let mut away_note = use_signal(|| None::<u32>);
    // The mark of the practice attempt before this one, shown when taking it again.
    let mut previous_mark = use_signal(|| None::<String>);
    let begin = Begin {
        opened,
        session,
        sealed,
        stage,
        resumed,
        copy_saved,
        erased,
        similar,
        save_message,
        erase_asking,
    };
    // Grades the handed-in copy with the unlocked key and opens the correction; false when the
    // key stays locked.
    let mut open_correction = move |unlock: KeyUnlock| -> bool {
        let Some(package) = loaded.read().as_ref().map(Rc::clone) else {
            return false;
        };
        let Ok((full, key_files)) = mcq_crypto::open_answer_key_files(&package.bytes, unlock)
        else {
            return false;
        };
        let Some(s) = session.read().clone() else {
            return false;
        };
        let copy_answers: Vec<_> = s
            .items
            .iter()
            .map(|i| mcq_model::Answer {
                question_id: i.question_id.clone(),
                selected: i.selected.clone(),
                seconds_spent: i.seconds_spent,
                reported: i.reported,
            })
            .collect();
        let result = mcq_grade::grade(&full, &copy_answers, s.elapsed_seconds, s.extension);
        review.set(ReviewState::opening(&s, &result));
        shared.set(None);
        let formulas = opened
            .read()
            .as_ref()
            .map(|o| render::correction_formulas(&o.formulas, &key_files))
            .unwrap_or_default();
        graded.set(Some(Rc::new(Graded {
            full,
            result,
            formulas,
        })));
        stage.set(Stage::Review);
        let _ = document::eval("setTimeout(() => window.scrollTo(0, 0), 0);");
        true
    };
    // A package chosen as a file or kept on this device: on to the identification screen.
    let mut open_package =
        move |bytes: Vec<u8>, title: Option<String>, file: Option<String>| match Loaded::new(
            bytes, title, file,
        ) {
            Some(package) => {
                loaded.set(Some(Rc::new(package)));
                shareable.set(false);
                error.set(None);
                stage.set(Stage::Identify);
            }
            None => error.set(Some(lang().texts().not_a_package)),
        };
    // Ends the exam: the copy frozen, sealed, and the screen that follows.
    let mut hand_in = move || {
        let Some(o) = opened.read().as_ref().map(Rc::clone) else {
            return;
        };
        let copy = match session.write().as_mut() {
            Some(s) => {
                let copy = s.submit();
                save(s);
                let key = platform::save_key(&s.paper_id, &s.student_name);
                spawn(async move {
                    platform::forget_in_progress(&key).await;
                    unfinished.set(unfinished_copies().await);
                });
                copy
            }
            None => return,
        };
        if let Ok(result) = mcq_crypto::seal_result(&o.header, &copy, &mut platform::rng()) {
            sealed.set(Some(result));
        }
        // Practice opens on the correction; an exam waits for its end code.
        if !(crate::review::correction_on_hand_in(&o.header)
            && open_correction(KeyUnlock::Practice))
        {
            stage.set(Stage::Submitted);
        }
    };
    // In an exam room: the line to the teacher's computer, where the copy stands there, and
    // whether this attempt is sent (a practice paper taken again stays on the device).
    let mut in_room = use_signal(|| None::<Room>);
    let mut delivery = use_signal(Delivery::default);
    let mut room_attempt = use_signal(|| true);
    let mut room_over = use_signal(|| false);
    // The correction the teacher opened, kept for a copy handed in after.
    let mut room_correction = use_signal(|| None::<String>);
    let mut draft_mark = use_signal(|| None::<room::Mark>);
    // The copy goes to the teacher while it is written, so a student who leaves, a flat battery
    // or a closed tab loses nothing.
    use_effect(move || {
        let (Some(line), true) = (in_room(), room_attempt()) else {
            return;
        };
        let (Some(o), Some(s)) = (
            opened.read().as_ref().map(Rc::clone),
            session.read().clone(),
        ) else {
            return;
        };
        let mark = room::Mark::of(&s);
        if s.submitted || !matches!(stage(), Stage::Exam | Stage::Confirm) {
            return;
        }
        if draft_mark.peek().as_ref() == Some(&mark) {
            return;
        }
        draft_mark.set(Some(mark));
        let draft = s.draft();
        let key = platform::save_key(&s.paper_id, &s.student_name);
        if let Ok(result) = mcq_crypto::seal_result(&o.header, &draft, &mut platform::rng()) {
            spawn(async move { line.send(&room::token(&key).await, false, &result.bytes) });
        }
    });
    // Handed in, or reopened after a reload: the sealed copy goes at once, until received. Sent
    // even when saved as a file: only the room's word says that the teacher has it, and the room
    // keeps the first copy handed in whatever comes after.
    use_effect(move || {
        let (Some(line), true) = (in_room(), room_attempt()) else {
            return;
        };
        let Some(bytes) = sealed.read().as_ref().map(|r| r.bytes.clone()) else {
            return;
        };
        let Some(key) = session
            .peek()
            .as_ref()
            .map(|s| platform::save_key(&s.paper_id, &s.student_name))
        else {
            return;
        };
        delivery.set(Delivery::Sending);
        spawn(async move { line.send(&room::token(&key).await, true, &bytes) });
    });
    // The teacher ended the exam, or opened the correction: the page follows.
    use_effect(move || {
        if room_over() && matches!(stage(), Stage::Exam | Stage::Confirm) {
            hand_in();
        }
    });
    use_effect(move || {
        if let Some(code) = room_correction()
            && stage() == Stage::Submitted
            && sealed.read().is_some()
        {
            open_correction(KeyUnlock::EndCode(&code));
        }
    });
    let mut last_current = use_signal(|| 0_usize);
    use_effect(move || {
        let current = session.read().as_ref().map_or(0, |s| s.current);
        if current != *last_current.peek() {
            last_current.set(current);
            focus_question();
        }
    });
    // Every new screen takes the focus to its title, so the keyboard and the screen reader start
    // from its top instead of the page's; the hand-in question and its way back place it themselves.
    let mut last_stage = use_signal(|| Stage::Welcome);
    use_effect(move || {
        let now = stage();
        let before = *last_stage.peek();
        if now != before {
            last_stage.set(now);
            if now != Stage::Confirm && before != Stage::Confirm {
                focus_screen();
            }
        }
    });
    use_effect(move || {
        let tag = lang().tag();
        let _ = document::eval(&format!("document.documentElement.lang = '{tag}';"));
    });

    use_future(move || async move {
        dark.set(platform::remembered_dark().await);
        can_share.set(platform::can_share_files().await);
        unfinished.set(unfinished_copies().await);
        let options = platform::link_options().await;
        let picked = platform::remembered_lang().await;
        let browser = if options.lang.is_empty() && picked.is_none() {
            platform::browser_language().await
        } else {
            String::new()
        };
        let tag = platform::preferred_lang(&options.lang, picked.as_deref(), &browser);
        asked.set(Lang::from_tag(&tag));
        lang.set(Lang::from_tag(&tag));
        if name.peek().is_empty() {
            name.set(options.name);
        }
        source.set(options.source);
        let mut line = Room::join().await;
        // The room's paper, or the one a link carries or names, opens without choosing a file.
        let given = if line.is_some() {
            platform::package_from_room().await
        } else {
            match platform::package_from_hash().await {
                Some(bytes) => Some(bytes),
                None => platform::package_from_link().await,
            }
        };
        in_room.set(line);
        if let Some(bytes) = given {
            match Loaded::new(bytes, None, None) {
                Some(package) => {
                    loaded.set(Some(Rc::new(package)));
                    shareable.set(true);
                    stage.set(Stage::Identify);
                }
                None => error.set(Some(lang().texts().not_a_package)),
            }
        }
        while let Some(line) = line.as_mut() {
            let Some(news) = line.news().await else {
                break;
            };
            match news {
                News::Sent { handed_in: true } => {
                    delivery.set(Delivery::Received);
                    copy_saved.set(true);
                }
                News::Sent { handed_in: false } | News::Online => {
                    if delivery() == Delivery::Offline {
                        delivery.set(Delivery::Sending);
                    }
                }
                News::Offline if !matches!(delivery(), Delivery::Received | Delivery::Offline) => {
                    delivery.set(Delivery::Offline);
                }
                News::Offline => {}
                News::Refused => delivery.set(Delivery::Refused),
                News::Open => room_over.set(false),
                News::Over => room_over.set(true),
                News::Correction(code) => {
                    room_over.set(true);
                    room_correction.set(Some(code));
                }
            }
        }
    });

    crate::icon::use_keep_in_view();
    use_future(move || async move {
        let mut events = document::eval(EVENTS_SCRIPT);
        while let Ok(message) = events.recv::<String>().await {
            if stage() == Stage::Review {
                let key = message.trim_start_matches("k:");
                let action = match key {
                    "ArrowLeft" | "PageUp" => Some(ReviewAction::Previous),
                    "ArrowRight" | "PageDown" | "Enter" => Some(ReviewAction::Next),
                    " " => Some(ReviewAction::Understood),
                    _ => None,
                };
                let graded_now = graded.read().as_ref().map(Rc::clone);
                let session_now = session.read().clone();
                if let (Some(action), Some(g), Some(s)) = (action, graded_now, session_now) {
                    review.write().apply(action, &s, &g.result);
                    keep_review_in_view();
                }
                continue;
            }
            // Outside the exam, events change nothing (and must not re-render every second).
            if !matches!(stage(), Stage::Exam | Stage::Confirm) {
                continue;
            }
            let Some(paper) = opened.read().as_ref().map(Rc::clone) else {
                continue;
            };
            let mut guard = session.write();
            let Some(s) = guard.as_mut() else {
                continue;
            };
            if let Some(seconds) = tick_seconds(&message) {
                let before = s.elapsed_seconds;
                s.tick(seconds);
                if let Some(gone) = away() {
                    away.set(Some(gone.saturating_add(seconds)));
                }
                let status = s.time_status(&paper.paper);
                if status.show_pace_alert {
                    notice.set(Some(lang().texts().pace_alert));
                } else if status.on_pace && *notice.peek() == Some(lang().texts().pace_alert) {
                    // Caught up: "behind" never stays beside "ahead of pace".
                    notice.set(None);
                }
                if before / 5 != s.elapsed_seconds / 5 {
                    save(s);
                }
                continue;
            }
            match message.as_str() {
                "k:Escape" if stage() == Stage::Confirm => close_confirm(stage),
                "away" => {
                    s.focus_lost();
                    away.set(Some(0));
                    save(s);
                }
                "back" => {
                    s.focus_back(away().unwrap_or(0));
                    away.set(None);
                    // Said on return, so leaving is never a silent mystery on the copy.
                    if stage() == Stage::Exam && s.focus_losses > 0 {
                        away_note.set(Some(s.focus_losses));
                    }
                    save(s);
                }
                key if stage() == Stage::Exam => {
                    let key = key.trim_start_matches("k:");
                    key_hint.set(None);
                    match key {
                        "ArrowRight" | "PageDown" | "Enter" => s.next(),
                        "ArrowLeft" | "PageUp" => s.previous(),
                        // WHY not Space: it also scrolls, and flagged questions by accident.
                        "m" | "M" => s.toggle_flag(),
                        other => {
                            // A to Z as printed next to the options, or their numbers.
                            let letter = match other.as_bytes() {
                                [c] if c.is_ascii_alphabetic() => {
                                    Some(usize::from(c.to_ascii_uppercase() - b'A'))
                                }
                                _ => None,
                            };
                            let index = letter.or_else(|| {
                                other.parse::<usize>().ok().and_then(|n| n.checked_sub(1))
                            });
                            let count = s.current_item().map_or(0, |item| item.option_order.len());
                            let option = index.and_then(|i| {
                                s.current_item()
                                    .and_then(|item| item.option_order.get(i).cloned())
                            });
                            if let Some(option) = option {
                                s.toggle(&paper.paper, &option);
                            } else if index.is_some() {
                                // Ticking nothing in silence left the student wondering.
                                key_hint.set(render::missing_answer(other, count, lang().texts()));
                            }
                        }
                    }
                    save(s);
                }
                _ => {}
            }
        }
    });

    let t: &'static Texts = lang().texts();
    // The switch shows only when there is more than one language to go to.
    let next_lang = {
        let list = choices.read();
        let at = list.iter().position(|l| *l == lang()).unwrap_or(0);
        (list.len() > 1).then(|| list[(at + 1) % list.len()])
    };
    let theme = if dark() { "dark" } else { "light" };
    // The paper's own language, for its text read aloud (WCAG 3.1.2).
    let paper_lang = opened
        .read()
        .as_ref()
        .map(|o| o.paper.lang.clone())
        .filter(|l| !l.is_empty());
    let header_title = opened
        .read()
        .as_ref()
        .map(|o| o.paper.title.clone())
        .unwrap_or_else(|| "MCQ Advanced".to_string());

    let content = match stage() {
        Stage::Welcome => rsx! {
            section { class: "welcome card",
                h1 { "MCQ Advanced" }
                p { "{t.app_tagline}" }
                label { class: "file primary",
                    "{t.open_file}"
                    input {
                        r#type: "file",
                        accept: ".mcqpack",
                        class: "sr-only",
                        onchange: move |evt: FormEvent| async move {
                            let Some(file) = evt.files().into_iter().next() else { return };
                            let file_name = file.name();
                            let Ok(bytes) = file.read_bytes().await else {
                                error.set(Some(lang().texts().not_a_package));
                                return;
                            };
                            open_package(bytes.to_vec(), None, Some(file_name));
                        },
                    }
                }
                p { class: "muted", "{t.open_hint}" }
                {render::unfinished_papers(
                    &unfinished.read().iter().map(|(_, p)| p.clone()).collect::<Vec<_>>(),
                    t,
                    EventHandler::new(move |(i, k): (usize, usize)| {
                        let Some((paper, who, title)) = unfinished.read().get(i).map(|(id, p)| {
                            (id.clone(), p.names.get(k).cloned().unwrap_or_default(), p.title.clone())
                        }) else { return };
                        name.set(who);
                        spawn(async move {
                            match platform::kept_paper(&paper).await {
                                Some(bytes) => open_package(bytes, Some(title), None),
                                None => error.set(Some(lang().texts().not_a_package)),
                            }
                        });
                    }),
                )}
                if let Some(message) = error() { p { class: "error", role: "alert", "{message}" } }
                p { class: "muted", "{t.privacy}" }
            }
        },
        Stage::Identify => {
            let Some(package) = loaded.read().as_ref().map(Rc::clone) else {
                return rsx! {};
            };
            let cover = render::package_cover(&package.cover, package.header.practice, t);
            let opening = package.header.opening;
            let code_label = if opening == OpeningKind::Passphrase {
                t.passphrase
            } else {
                t.opening_code
            };
            let resume_names: Vec<String> = resumable
                .read()
                .iter()
                .map(|s| s.student_name.clone())
                .collect();
            let question = similar().map(|(found, typed)| {
                let found_name = found.student_name.clone();
                let resume_package = Rc::clone(&package);
                let new_package = Rc::clone(&package);
                let typed_again = typed.clone();
                let shown_name = found.student_name.clone();
                render::similar_copy_question(
                    &shown_name,
                    &typed,
                    t,
                    EventHandler::new(move |()| {
                        name.set(found_name.clone());
                        let package = Rc::clone(&resume_package);
                        let who = found_name.clone();
                        spawn(async move { begin_copy(begin, package, who, Start::Ask).await });
                    }),
                    EventHandler::new(move |()| {
                        let package = Rc::clone(&new_package);
                        let who = typed_again.clone();
                        let earlier = Box::new(found.clone());
                        spawn(async move {
                            begin_copy(begin, package, who, Start::NewAfter(earlier)).await
                        });
                    }),
                )
            });
            rsx! {
                form { class: "identify card",
                    onsubmit: move |evt: FormEvent| {
                        evt.prevent_default();
                        let texts = lang().texts();
                        let typed_name = mcq_engine::normalize_name(&name());
                        if typed_name.is_empty() {
                            error.set(Some(texts.name_required));
                            return;
                        }
                        let Some(package) = loaded.read().as_ref().map(Rc::clone) else { return };
                        let Ok(paper) = Opened::from_package(&package.bytes, &code()) else {
                            error.set(Some(texts.wrong_code));
                            return;
                        };
                        let (chosen, offered) =
                            interface_for(&paper.paper.lang, &paper.paper.languages, asked());
                        lang.set(chosen);
                        choices.set(offered);
                        opened.set(Some(Rc::new(paper)));
                        error.set(None);
                        spawn(async move {
                            begin_copy(begin, package, typed_name, Start::Ask).await;
                        });
                    },
                    {cover}
                    if package.header.practice { p { class: "notice", "{t.practice_notice}" } }
                    if !resume_names.is_empty() {
                        {render::resume_notice(opening, &resume_names, t, EventHandler::new(move |i: usize| {
                            if let Some(who) = resumable.read().get(i).map(|s| s.student_name.clone()) {
                                name.set(who);
                                similar.set(None);
                            }
                        }))}
                    }
                    label { r#for: "name", "{t.your_name}" }
                    input {
                        id: "name", r#type: "text", autocomplete: "name", autofocus: true,
                        placeholder: "{t.name_placeholder}", value: "{name}",
                        oninput: move |e| name.set(e.value()),
                    }
                    if opening != OpeningKind::Open {
                        label { r#for: "code", "{code_label}" }
                        input {
                            id: "code", r#type: "text", autocomplete: "off", spellcheck: "false",
                            class: if opening == OpeningKind::Code { "mono" } else { "" },
                            placeholder: if opening == OpeningKind::Code { t.code_placeholder } else { "" },
                            value: "{code}",
                            oninput: move |e| code.set(e.value()),
                        }
                    }
                    if let Some(message) = error() { p { class: "error", role: "alert", "{message}" } }
                    {question}
                    button { class: "primary", r#type: "submit", "{t.open_paper}" }
                }
            }
        }
        Stage::Intro => {
            let Some(o) = opened.read().as_ref().map(Rc::clone) else {
                return rsx! {};
            };
            let (chosen, locked) = session
                .read()
                .as_ref()
                .map_or((TimeExtension::None, true), |s| {
                    (s.extension, s.elapsed_seconds > 0 || s.submitted)
                });
            // The student asked for a language the paper does not offer: said in theirs.
            let forced = (lang() != asked() && !choices.read().contains(&asked())).then(|| {
                let theirs = asked().texts();
                let at = Lang::ALL.iter().position(|l| *l == lang()).unwrap_or(0);
                (
                    asked().tag(),
                    crate::texts::fill(
                        theirs.lang_forced,
                        &[("lang", theirs.lang_names[at].to_string())],
                    ),
                )
            });
            let previous = previous_mark()
                .map(|mark| crate::texts::fill(t.previous_attempt, &[("mark", mark)]));
            let intro = render::intro(
                &o.paper,
                &o.formulas,
                &o.header,
                t,
                EventHandler::new(move |()| stage.set(Stage::Exam)),
                resumed(),
                render::ExtraTime {
                    chosen,
                    locked,
                    on_change: EventHandler::new(move |extension| {
                        let mut slot = session.write();
                        if let Some(s) = slot.as_mut()
                            && s.set_extension(extension)
                        {
                            save(s);
                        }
                    }),
                },
            );
            rsx! {
                if let Some((tag, text)) = forced {
                    p { class: "notice lang-forced", lang: tag, Glyph { icon: Icon::Info } " {text}" }
                }
                if let Some(line) = previous { p { class: "notice previous-attempt", "{line}" } }
                {intro}
            }
        }
        Stage::Exam | Stage::Confirm => {
            let Some(o) = opened.read().as_ref().map(Rc::clone) else {
                return rsx! {};
            };
            let snapshot = session.read().clone();
            let Some(mut s) = snapshot else {
                return rsx! {};
            };
            let status = s.time_status(&o.paper);
            let gauge = s.pace(&o.paper);
            let total = s.items.len();
            let answered = s.answered_count();
            let flagged = s.flagged_count();
            let current = s.current;
            let fewer = s.tick_gaps(&o.paper, TickGap::Fewer).len();
            let more = s.tick_gaps(&o.paper, TickGap::More).len();
            let mut progress = format!("{answered} / {total} {}", t.answered);
            for (n, template) in [(fewer, t.progress_fewer), (more, t.progress_more)] {
                if n > 0 {
                    progress = format!(
                        "{progress}, {}",
                        crate::texts::fill(template, &[("n", n.to_string())])
                    );
                }
            }
            let extension = render::extension_line(s.extension, s.limit_seconds(&o.paper), t);
            let exam = !o.header.practice;
            let question_element = s.current_item().and_then(|item| {
                let question = o.paper.question(&item.question_id)?;
                let paper = Rc::clone(&o);
                Some(render::question_view(
                    question,
                    item,
                    current,
                    total,
                    o.content(),
                    t,
                    EventHandler::new(move |option: String| {
                        key_hint.set(None);
                        if let Some(s) = session.write().as_mut() {
                            s.toggle(&paper.paper, &option);
                            save(s);
                        }
                    }),
                    EventHandler::new(move |()| {
                        key_hint.set(None);
                        if let Some(s) = session.write().as_mut() {
                            s.toggle_flag();
                            save(s);
                        }
                    }),
                    EventHandler::new(move |()| {
                        key_hint.set(None);
                        if let Some(s) = session.write().as_mut() {
                            s.toggle_report();
                            save(s);
                        }
                    }),
                ))
            });
            let mut go = move |f: fn(&mut Session)| {
                key_hint.set(None);
                if let Some(s) = session.write().as_mut() {
                    f(s);
                    save(s);
                }
            };
            rsx! {
                div { class: "exam",
                    h1 { class: "sr-only", "{o.paper.title}" }
                    div { class: "status-bar",
                        {render::clock(&status, s.elapsed_seconds, t)}
                        span { class: "progress", "{progress}" }
                        if let Some(extension) = extension { span { class: "extension-chip", "{extension}" } }
                    }
                    {render::segments(&s, &o.paper, gauge.map(|g| g.time_fraction), t, EventHandler::new(move |i: usize| { key_hint.set(None); go_to(session, i); }))}
                    if let Some(gauge) = gauge { {render::pace_view(&gauge, t)} }
                    // Always in the page, so screen readers announce what appears inside it.
                    div { class: "live", role: "status",
                        if in_room().is_some() && delivery() == Delivery::Offline {
                            p { class: "notice warn", Glyph { icon: Icon::Warning } " {t.room_offline_exam}" }
                        }
                        if status.overtime_seconds > 0 {
                            div { class: "notice urgent time-up",
                                p { Glyph { icon: Icon::Warning } " {t.time_up}" }
                                if stage() == Stage::Exam {
                                    button { class: "primary", onclick: move |_| open_confirm(stage), "{t.finish}" }
                                }
                            }
                        } else if status.last_minute {
                            p { class: "notice urgent", Glyph { icon: Icon::Warning } " {t.last_minute}" }
                        } else if status.final_warning {
                            p { class: "notice warn", Glyph { icon: Icon::Warning } " {t.final_warning}" }
                        }
                        if let Some(n) = away_note() {
                            p { class: "notice away-back",
                                {crate::texts::fill(t.away_back, &[("n", n.to_string())])}
                                " "
                                IconButton { class: "link", icon: Icon::Close, label: t.close, onclick: move |_| away_note.set(None) }
                            }
                        }
                        if let Some(message) = notice() {
                            p { class: "notice",
                                "{message} "
                                IconButton { class: "link", icon: Icon::Close, label: t.close, onclick: move |_| notice.set(None) }
                            }
                        }
                        if let Some(message) = key_hint() {
                            p { class: "notice key-hint", "{message}" }
                        }
                    }
                    if stage() == Stage::Confirm {
                        div { class: "confirm card", role: "dialog", "aria-labelledby": "confirm-title",
                            h2 { id: "confirm-title", tabindex: "-1", "{t.confirm_title}" }
                            {render::hand_in_summary(&s, &o.paper, &status, exam && in_room().is_none(), t, EventHandler::new(move |i: usize| { go_to(session, i); stage.set(Stage::Exam); }))}
                            div { class: "nav",
                                button { onclick: move |_| close_confirm(stage), "{t.keep_working}" }
                                button { class: "primary",
                                    onclick: move |_| hand_in(),
                                    "{t.confirm_submit}"
                                }
                            }
                        }
                    }
                    {question_element}
                    {render::exam_nav(current, total, flagged, t, render::ExamNav {
                        previous: EventHandler::new(move |()| go(Session::previous)),
                        next_flagged: EventHandler::new(move |()| go(|s| { s.next_flagged(); })),
                        finish: EventHandler::new(move |()| { key_hint.set(None); open_confirm(stage); }),
                        next: EventHandler::new(move |()| go(Session::next)),
                    })}
                }
            }
        }
        Stage::Submitted => {
            let Some(o) = opened.read().as_ref().map(Rc::clone) else {
                return rsx! {};
            };
            let practice = o.header.practice;
            let has_end_code = o.header.has_end_code;
            let file_name = copy_file_name(session);
            let mut show = move |()| {
                let texts = lang().texts();
                let typed = end_code();
                if !practice && typed.trim().is_empty() {
                    error.set(Some(texts.end_code_empty));
                    return;
                }
                let unlock = if practice {
                    KeyUnlock::Practice
                } else {
                    KeyUnlock::EndCode(&typed)
                };
                if open_correction(unlock) {
                    error.set(None);
                } else {
                    error.set(Some(if practice {
                        texts.wrong_code
                    } else {
                        texts.wrong_end_code
                    }));
                }
            };
            // An exam's copy reaches the teacher only as a file: saving it comes first.
            let has_copy = sealed.read().is_some();
            let ready = practice || !has_copy || copy_saved();
            // In a room the teacher opens the correction for everyone: no code to type.
            let waits_for_teacher = in_room().is_some() && !practice;
            let end_form = ready && !erased() && !practice && has_end_code && !waits_for_teacher;
            let handed = render::HandedIn {
                saved: copy_saved(),
                file: platform::file_name(&file_name),
                message: save_message(),
            };
            let on_save = EventHandler::new(move |()| {
                if let Some(message) = save_sealed(sealed, session, lang().texts()) {
                    copy_saved.set(true);
                    save_message.set(Some(message));
                }
            });
            let on_share = EventHandler::new(move |()| {
                let bytes = sealed.read().as_ref().map(|r| b64::encode(&r.bytes));
                let file = copy_file_name(session);
                spawn(async move {
                    let Some(bytes) = bytes else { return };
                    let texts = lang().texts();
                    let outcome = if can_share() {
                        platform::share_file(&file, &bytes).await
                    } else {
                        platform::Shared::Failed
                    };
                    match outcome {
                        platform::Shared::Sent => {
                            copy_saved.set(true);
                            save_message.set(Some(texts.share_done.to_string()));
                        }
                        platform::Shared::Cancelled => {}
                        // No share sheet here: the copy is saved instead, and said so.
                        _ => {
                            if platform::save_file(&file, &bytes) {
                                copy_saved.set(true);
                                let done = crate::texts::fill(
                                    texts.downloaded,
                                    &[("file", platform::file_name(&file))],
                                );
                                save_message.set(Some(format!("{} {done}", texts.share_fallback)));
                            }
                        }
                    }
                });
            });
            let on_copy_text = EventHandler::new(move |()| {
                let text = sealed
                    .read()
                    .as_ref()
                    .zip(session.read().as_ref())
                    .map(|(r, s)| crate::sealed_text::wrap(&s.student_name, &r.bytes));
                spawn(async move {
                    let Some(text) = text else { return };
                    let texts = lang().texts();
                    if platform::copy_text(&text).await {
                        copy_saved.set(true);
                        save_message.set(Some(texts.text_copied.to_string()));
                    }
                });
            });
            let delivered = in_room().map(|_| delivery());
            let by_file =
                has_copy && !matches!(delivered, Some(Delivery::Sending | Delivery::Received));
            rsx! {
                section { class: "submitted card",
                    h1 { "{t.submitted_title}" }
                    if let Some(delivered) = delivered { {render::delivery(delivered, room_over(), t)} }
                    if waits_for_teacher && copy_saved() && has_end_code && room_correction().is_none() {
                        p { class: "muted", "{t.room_correction_later}" }
                    }
                    if by_file {
                        if !copy_saved() { p { class: "notice warn", Glyph { icon: Icon::Warning } " {t.not_sent_yet}" } }
                        {render::handed_in_steps(&handed, t, on_save, on_share, on_copy_text)}
                    }
                    if ready && !erased() {
                        if practice {
                            button { class: "primary", onclick: move |_| show(()), "{t.show_correction}" }
                        } else if end_form {
                            form { class: "end-code",
                                onsubmit: move |evt: FormEvent| {
                                    evt.prevent_default();
                                    show(());
                                },
                                label { r#for: "end", "{t.end_code}" }
                                input { id: "end", r#type: "text", class: "mono", autocomplete: "off",
                                    placeholder: "{t.code_placeholder}", value: "{end_code}",
                                    "aria-describedby": "end-hint",
                                    oninput: move |e| end_code.set(e.value()),
                                }
                                p { id: "end-hint", class: "muted", "{t.end_code_hint}" }
                                if let Some(message) = error() { p { class: "error", role: "alert", "{message}" } }
                                button { r#type: "submit", "{t.show_correction}" }
                            }
                        }
                    }
                    if has_copy && copy_saved() {
                        if erased() {
                            p { class: "notice", role: "status", "{t.erased}" }
                        } else {
                            {render::erase_control(
                                erase_asking(),
                                t,
                                EventHandler::new(move |()| erase_asking.set(true)),
                                EventHandler::new(move |()| {
                                    if let Some(s) = session.read().as_ref() {
                                        let key = platform::save_key(&s.paper_id, &s.student_name);
                                        let paper = platform::hex(&s.paper_id);
                                        spawn(async move {
                                            erase_copy(&key, &paper).await;
                                            unfinished.set(unfinished_copies().await);
                                        });
                                    }
                                    erase_asking.set(false);
                                    erased.set(true);
                                }),
                                EventHandler::new(move |()| erase_asking.set(false)),
                            )}
                        }
                    }
                    if !end_form {
                        if let Some(message) = error() { p { class: "error", role: "alert", "{message}" } }
                    }
                }
                {render::editor_link(&source.read(), t)}
            }
        }
        Stage::Review => {
            let (Some(o), Some(g), Some(s)) = (
                opened.read().as_ref().map(Rc::clone),
                graded.read().as_ref().map(Rc::clone),
                session.read().clone(),
            ) else {
                return rsx! {};
            };
            let content = render::Content {
                formulas: &g.formulas,
                ..o.content()
            };
            let state = review.read().clone();
            let on = {
                let g = Rc::clone(&g);
                let s = s.clone();
                EventHandler::new(move |action: ReviewAction| match action {
                    ReviewAction::PrintSheet => {
                        // Printed in the light theme whatever the screen's: paper is white.
                        let _ = document::eval(
                            "const a = document.querySelector('.app'); const was = a.dataset.theme; \
                             a.dataset.theme = 'light'; \
                             setTimeout(() => { window.print(); a.dataset.theme = was; }, 0);",
                        );
                    }
                    ReviewAction::DownloadSheet => {
                        let texts = lang().texts();
                        let page = crate::review::revision_page(
                            &g.full,
                            &s,
                            &g.result,
                            texts,
                            &g.formulas,
                        );
                        let name = format!("{} - {}.html", s.student_name, texts.sheet_title);
                        if platform::save_file(&name, &b64::encode(page.as_bytes())) {
                            save_message.set(Some(crate::texts::fill(
                                texts.downloaded,
                                &[("file", platform::file_name(&name))],
                            )));
                        }
                    }
                    other => {
                        review.write().apply(other, &s, &g.result);
                        keep_review_in_view();
                    }
                })
            };
            let actions = crate::review::ResultActions {
                has_copy: sealed.read().is_some() && in_room().is_none(),
                copy_saved: copy_saved(),
                can_share: shareable() && in_room().is_none(),
                shared: shared(),
                practice: o.header.practice,
                saved: save_message(),
            };
            let act = EventHandler::new(move |action: ResultAction| match action {
                ResultAction::SaveCopy => {
                    if let Some(message) = save_sealed(sealed, session, lang().texts()) {
                        copy_saved.set(true);
                        save_message.set(Some(message));
                    }
                }
                ResultAction::Retry => {
                    let Some(o) = opened.read().as_ref().map(Rc::clone) else {
                        return;
                    };
                    let Some(old) = session.read().clone() else {
                        return;
                    };
                    previous_mark.set(graded.read().as_ref().map(|g| {
                        crate::review::mark_text(
                            crate::review::mark_on_20(&g.result),
                            lang().texts(),
                        )
                    }));
                    let fresh = Session::new(&o.paper, old.paper_id, &old.student_name);
                    save(&fresh);
                    let key = platform::save_key(&old.paper_id, &old.student_name);
                    // The new attempt is not saved yet, whatever the last one was.
                    platform::remember_copy_out(&key, false);
                    let title = o.paper.title.clone();
                    spawn(async move {
                        platform::remember_in_progress(&key, &title).await;
                        unfinished.set(unfinished_copies().await);
                    });
                    // The first try is the one that says what the class knew.
                    room_attempt.set(false);
                    session.set(Some(fresh));
                    sealed.set(None);
                    graded.set(None);
                    copy_saved.set(false);
                    save_message.set(None);
                    resumed.set(false);
                    review.set(ReviewState::default());
                    stage.set(Stage::Intro);
                }
                ResultAction::Share => {
                    spawn(async move {
                        let texts = lang().texts();
                        shared.set(match platform::share_link().await {
                            platform::Shared::Sent => Some(texts.share_sent),
                            platform::Shared::Cancelled => None,
                            platform::Shared::Copied => Some(texts.share_copied),
                            platform::Shared::Failed => Some(texts.share_failed),
                        });
                    });
                }
            });
            let sheet_message = if state.sheet { save_message() } else { None };
            rsx! {
                if let Some(message) = sheet_message {
                    p { class: "notice saved-message", role: "status", Glyph { icon: Icon::Check } " {message}" }
                }
                {crate::review::review_screen_with(&g.full, &s, &g.result, &state, t, content, on,
                    crate::review::result_actions(&actions, t, act))}
                {render::editor_link(&source.read(), t)}
            }
        }
    };

    rsx! {
        style { {STYLE} }
        div { class: "app", "data-theme": "{theme}", "data-shortcuts": if shortcuts() { "on" } else { "off" },
            style: "font-size: {text_scale}%",
            if stage() == Stage::Exam {
                button { class: "skip-link", onclick: move |_| skip_to_question(), "{t.skip_to_question}" }
            }
            header { class: "top",
                span { class: "brand", "{header_title}" }
                div { class: "prefs",
                    {render::theme_switch(dark(), [t.dark_short, t.light_short], [t.theme_dark, t.theme_light],
                        EventHandler::new(move |pick| { dark.set(pick); platform::remember_dark(pick); }))}
                    IconButton { icon: Icon::TextSmaller, label: t.smaller_short, tip: t.text_smaller,
                        onclick: move |_| text_scale.set(text_scale().saturating_sub(10).max(80)) }
                    IconButton { icon: Icon::TextLarger, label: t.larger_short, tip: t.text_larger,
                        onclick: move |_| text_scale.set((text_scale() + 10).min(160)) }
                    IconButton { class: "shortcuts", icon: Icon::Keyboard, label: t.shortcuts_short,
                        tip: if shortcuts() { t.shortcuts_on_tip } else { t.shortcuts_off_tip }, aria_pressed: "{shortcuts()}",
                        onclick: move |_| shortcuts.set(!shortcuts()) }
                    if let Some(next) = next_lang {
                        button { "aria-label": "{t.language_name}", title: "{t.language_name}",
                            lang: next.tag(),
                            // The student's pick is kept when the next paper offers it.
                            onclick: move |_| {
                                lang.set(next);
                                asked.set(next);
                                platform::remember_lang(next.tag());
                            },
                            {next.tag().to_ascii_uppercase()}
                        }
                    }
                }
            }
            main { lang: paper_lang, {content} }
        }
    }
}

/// The papers with a copy noted unfinished on this device, while that copy is still there and
/// not handed in; the notes of the others are dropped.
async fn unfinished_copies() -> Vec<(String, render::UnfinishedPaper)> {
    let noted = platform::in_progress().await;
    let mut still = Vec::new();
    let mut names: Vec<(String, String)> = Vec::new();
    for entry in &noted {
        let open = platform::storage_get(&entry.key)
            .await
            .and_then(|text| b64::decode(&text))
            .and_then(|bytes| decode_session(&bytes).ok())
            .filter(|s| !s.submitted);
        if let Some(s) = open {
            still.push(entry.clone());
            names.push((entry.paper().to_string(), s.student_name));
        }
    }
    if still != noted {
        platform::note_in_progress(&still);
    }
    let kept = platform::kept_papers().await;
    crate::unfinished::papers(&still)
        .into_iter()
        .map(|(paper, title)| {
            let kept = kept.contains(&paper);
            let names = names
                .iter()
                .filter(|(p, _)| *p == paper)
                .map(|(_, n)| n.clone())
                .collect();
            (paper, render::UnfinishedPaper { title, kept, names })
        })
        .collect()
}

/// The session saved under `key` for this paper, if it fits the paper.
async fn load_session(key: &str, paper_id: &[u8; 16], items: usize) -> Option<Session> {
    platform::storage_get(key)
        .await
        .and_then(|text| b64::decode(&text))
        .and_then(|bytes| decode_session(&bytes).ok())
        .filter(|s| s.paper_id == *paper_id && s.items.len() == items)
}

/// Once `session`, found under the legacy key `legacy`, reads back from its new key, the legacy
/// copy and its note go: two copies of one student would keep the resume notice up for ever.
async fn move_legacy_copy(session: &Session, legacy: &str) {
    let key = platform::save_key(&session.paper_id, &session.student_name);
    let written = platform::storage_get(&key).await;
    if written.as_deref() == Some(b64::encode(&encode_session(session)).as_str()) {
        platform::storage_remove(legacy);
        platform::forget_in_progress(legacy).await;
    }
}

/// "Erase my answers": the copy, its note, and the kept paper unless another copy of it is
/// still unfinished here.
async fn erase_copy(key: &str, paper: &str) {
    platform::storage_remove(key);
    platform::forget_in_progress(key).await;
    let others = platform::in_progress().await;
    if !others.iter().any(|e| e.paper() == paper) {
        platform::drop_paper(paper).await;
    }
}

/// The sessions saved for `paper_id` (as stored, base 64) not handed in yet.
pub fn unfinished_sessions(saved: &[String], paper_id: &[u8; 16]) -> Vec<Session> {
    saved
        .iter()
        .filter_map(|text| b64::decode(text))
        .filter_map(|bytes| decode_session(&bytes).ok())
        .filter(|s| s.paper_id == *paper_id && !s.submitted)
        .collect()
}

/// True when one of the sessions saved for `paper_id` (as stored, base 64) is not handed in.
pub fn unfinished_among(saved: &[String], paper_id: &[u8; 16]) -> bool {
    !unfinished_sessions(saved, paper_id).is_empty()
}

/// The signals a copy is opened with, from the name form or the close-name question.
#[derive(Clone, Copy)]
struct Begin {
    opened: Signal<Option<Rc<Opened>>>,
    session: Signal<Option<Session>>,
    sealed: Signal<Option<SealedResult>>,
    stage: Signal<Stage>,
    resumed: Signal<bool>,
    copy_saved: Signal<bool>,
    erased: Signal<bool>,
    similar: Signal<Option<(Session, String)>>,
    save_message: Signal<Option<String>>,
    erase_asking: Signal<bool>,
}

/// How a name with no copy of its own starts.
enum Start {
    /// Asks first when an unfinished copy bears a close name.
    Ask,
    /// A new copy, chosen over the unfinished one given: its time comes along.
    NewAfter(Box<Session>),
}

/// Opens the copy of `typed_name` on the opened paper: the saved one if any (its closed time
/// counted), else a new one, unless a copy under a close name waits for the student's answer.
/// WHY ask: a name retyped with a slip silently started a blank copy, with the time back.
async fn begin_copy(mut b: Begin, package: Rc<Loaded>, typed_name: String, start: Start) {
    let Some(paper) = b.opened.peek().as_ref().map(Rc::clone) else {
        return;
    };
    let paper_id = paper.header.paper_id;
    let mut fresh = Session::new(&paper.paper, paper_id, &typed_name);
    let key = platform::save_key(&paper_id, &fresh.student_name);
    let legacy = platform::legacy_save_key(&paper_id, &fresh.student_name);
    let count = fresh.items.len();
    let mut found = load_session(&key, &paper_id, count)
        .await
        .map(|s| (s, key.clone()));
    // A copy saved before accents were ignored, under its name in capitals.
    if found.is_none() && legacy != key {
        found = load_session(&legacy, &paper_id, count)
            .await
            .map(|s| (s, legacy.clone()));
    }
    let restored = match found {
        Some((mut s, at)) => {
            // The time the page stayed closed counts, and shows on the copy.
            s.reopened_after(platform::seconds_since_stamp(&at).await);
            save(&s);
            if at != key {
                move_legacy_copy(&s, &at).await;
            }
            Some(s)
        }
        None => None,
    };
    if restored.is_none() {
        match start {
            Start::Ask => {
                let saved = platform::saved_sessions(&paper_id).await;
                let close = unfinished_sessions(&saved, &paper_id)
                    .into_iter()
                    .find(|s| similar_names(&s.student_name, &fresh.student_name));
                if let Some(other) = close {
                    b.similar.set(Some((other, fresh.student_name.clone())));
                    return;
                }
            }
            Start::NewAfter(earlier) => {
                fresh.take_time_from(&earlier);
                save(&fresh);
            }
        }
    }
    b.similar.set(None);
    b.resumed.set(restored.is_some());
    b.copy_saved.set(false);
    b.erased.set(false);
    b.save_message.set(None);
    b.erase_asking.set(false);
    let current = restored.unwrap_or(fresh);
    let done = current.submitted;
    // A copy already saved before the reload is not asked for again (V2-08); a new attempt
    // under the same name starts unsaved.
    if done && platform::copy_out(&key).await {
        b.copy_saved.set(true);
    } else if !done {
        platform::remember_copy_out(&key, false);
    }
    if done {
        // Reopened after handing in: sealed again, so the copy can be saved again.
        let copy = current.clone().submit();
        b.sealed
            .set(mcq_crypto::seal_result(&paper.header, &copy, &mut platform::rng()).ok());
    } else {
        platform::remember_in_progress(&key, &paper.paper.title).await;
    }
    b.session.set(Some(current));
    b.stage
        .set(if done { Stage::Submitted } else { Stage::Intro });
    // Kept until the answers are erased or a newer copy of the paper replaces it: an
    // unfinished copy resumes from the welcome screen.
    platform::keep_paper(&paper_id, &package.bytes).await;
}

/// Saves the sealed copy as a file; the words to say it, or nothing when it did not go out.
fn save_sealed(
    sealed: Signal<Option<SealedResult>>,
    session: Signal<Option<Session>>,
    t: &Texts,
) -> Option<String> {
    let bytes = sealed.read().as_ref().map(|r| b64::encode(&r.bytes))?;
    let file = copy_file_name(session);
    platform::save_file(&file, &bytes)
        .then(|| crate::texts::fill(t.downloaded, &[("file", platform::file_name(&file))]))
}

/// The seconds a `tick:<n>` message of the page carries; `None` for any other message.
pub fn tick_seconds(message: &str) -> Option<u32> {
    message.strip_prefix("tick:")?.parse().ok()
}

/// The sealed copy's file name, after the student.
fn copy_file_name(session: Signal<Option<Session>>) -> String {
    session
        .read()
        .as_ref()
        .map(|s| format!("{}.mcqres", s.student_name))
        .unwrap_or_else(|| "copy.mcqres".to_string())
}

fn go_to(mut session: Signal<Option<Session>>, index: usize) {
    if let Some(s) = session.write().as_mut() {
        s.go_to(index);
        save(s);
    }
}

/// After moving in the correction, brings the question back up if the student had scrolled
/// past its start.
fn keep_review_in_view() {
    let _ = document::eval(
        "setTimeout(() => { const g = document.querySelector('.review-guide');          if (g && g.getBoundingClientRect().top < 0) g.scrollIntoView(); }, 0);",
    );
}

/// Back to the exam, the focus on the button that opened the hand-in question.
fn close_confirm(mut stage: Signal<Stage>) {
    stage.set(Stage::Exam);
    let _ = document::eval(
        "setTimeout(() => { const b = document.getElementById('finish'); if (b) b.focus(); }, 0);",
    );
}

/// After moving to another question, whatever moved it (the next button, a key, an option, the
/// overview), the focus goes to its title: a screen reader says "Question n of N", and the keys
/// keep working from there.
fn focus_question() {
    let _ = document::eval(
        "setTimeout(() => { const h = document.getElementById('q-title'); if (h) h.focus({ preventScroll: true }); }, 0);",
    );
}

/// The focus on the new screen's title (the question's during the exam), unless a field of the
/// screen took it already (the name, on the identification screen).
fn focus_screen() {
    let _ = document::eval(
        "setTimeout(() => { const a = document.activeElement; \
         if (a && a !== document.body && document.querySelector('main').contains(a)) return; \
         const h = document.getElementById('q-title') || document.getElementById('name') || document.querySelector('main h1, main h2'); \
         if (!h) return; if (h.tagName !== 'INPUT' && !h.hasAttribute('tabindex')) h.setAttribute('tabindex', '-1'); \
         h.focus({ preventScroll: true }); }, 0);",
    );
}

/// Takes the keyboard straight to the question, past the header and the overview.
fn skip_to_question() {
    let _ = document::eval(
        "setTimeout(() => { const h = document.getElementById('q-title'); if (h) h.focus(); }, 0);",
    );
}

/// Shows the hand-in question at the top of the page, with the focus on it.
fn open_confirm(mut stage: Signal<Stage>) {
    stage.set(Stage::Confirm);
    let _ = document::eval(
        "setTimeout(() => { window.scrollTo(0, 0);          const h = document.getElementById('confirm-title'); if (h) h.focus(); }, 0);",
    );
}
