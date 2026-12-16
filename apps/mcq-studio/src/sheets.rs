//! The sheets around a published package: its mode pill, the room sheet handed to the class,
//! the teacher sheet kept apart with every code, and the end code found again in Correct.

use std::rc::Rc;

use dioxus::prelude::*;
use mcq_crypto::{CodeRole, Identity, Recovered};
use mcq_player::icon::{Glyph, Icon};
use mcq_publish::{RoomSheet, TeacherSheet};

use crate::platform;
use crate::texts::{Texts, fill};

/// The `data-sheet` names `platform::print_sheet` prints by.
pub const ROOM_SHEET: &str = "room";
pub const TEACHER_SHEET: &str = "teacher";

/// The mode of a package, the same pill wherever a package is named: a lock and "EXAM" in
/// amber, a book and "PRACTICE" in blue.
pub fn mode_badge(practice: bool, t: &'static Texts) -> Element {
    let (class, icon, word) = if practice {
        ("mode-badge practice", Icon::Book, t.mode_practice_short)
    } else {
        ("mode-badge exam", Icon::Lock, t.mode_exam_short)
    };
    rsx! {
        span { class: "{class}", Glyph { icon } "{word}" }
    }
}

fn duration(minutes: u32, t: &'static Texts) -> String {
    if minutes == 0 {
        t.no_limit.to_string()
    } else {
        format!("{minutes} {}", t.minutes)
    }
}

pub fn room_sheet(sheet: &RoomSheet, t: &'static Texts) -> Element {
    let last = if sheet.practice {
        t.sheet_practice
    } else if sheet.correction_later {
        t.sheet_correction_later
    } else {
        ""
    };
    let mode = if sheet.practice {
        t.mode_practice_short
    } else {
        t.mode_exam_short
    };
    let title = fill(t.sheet_title, &[("title", sheet.title.clone())]);
    rsx! {
        section { class: "room-sheet card printable", "data-sheet": ROOM_SHEET, "aria-label": "{t.print_sheet}",
            div { class: "sheet-head",
                h1 { "{title} ({mode})" }
                {mode_badge(sheet.practice, t)}
            }
            if sheet.opening_code.is_some() {
                p { class: "sheet-warning", Glyph { icon: Icon::Key } " {t.sheet_has_code}" }
            }
            dl { class: "facts",
                dt { "{t.sheet_questions}" } dd { "{sheet.question_count}" }
                dt { "{t.sheet_duration}" } dd { "{duration(sheet.duration_minutes, t)}" }
                if let Some(code) = &sheet.opening_code {
                    dt { "{t.opening_code}" } dd { class: "mono big code-value", "{code}" }
                }
                dt { title: "{t.fingerprint_hint}", "{t.fingerprint}" } dd { class: "mono", "{sheet.fingerprint}" }
            }
            ol {
                for (k, step) in t.sheet_steps.iter().enumerate() {
                    li { key: "{k}",
                        if k == 2 && sheet.opening_code.is_none() { "{t.sheet_name_only}" } else { "{step}" }
                    }
                }
            }
            if !last.is_empty() { p { "{last}" } }
        }
    }
}

/// Every code of the package, for the teacher alone: never on screen, only printed.
pub fn teacher_sheet(sheet: &TeacherSheet, t: &'static Texts) -> Element {
    let title = fill(t.teacher_sheet_title, &[("title", sheet.title.clone())]);
    let code_row = |code: &Option<String>, when: &str| match code {
        Some(code) => {
            rsx! { span { class: "mono big code-value", "{code}" } span { class: "muted", " ({when})" } }
        }
        None => rsx! { "{t.teacher_sheet_none}" },
    };
    rsx! {
        section { class: "teacher-sheet card printable screen-hidden", "data-sheet": TEACHER_SHEET,
            div { class: "sheet-head",
                h1 { "{title}" }
                {mode_badge(sheet.practice, t)}
            }
            p { class: "sheet-warning", Glyph { icon: Icon::Lock } " {t.teacher_sheet_keep}" }
            dl { class: "facts",
                dt { "{t.teacher_sheet_package}" } dd { class: "mono", "{sheet.file_name}" }
                if !sheet.practice {
                    dt { "{t.opening_code}" } dd { {code_row(&sheet.opening_code, t.teacher_sheet_opening_when)} }
                    dt { "{t.end_code}" } dd { {code_row(&sheet.end_code, t.teacher_sheet_end_when)} }
                }
                dt { "{t.fingerprint}" } dd { class: "mono", "{sheet.fingerprint}" }
            }
        }
    }
}

/// What the end code line of Correct shows.
#[derive(Clone, PartialEq)]
enum EndCode {
    Hidden,
    Finding,
    Found(String),
    Unknown,
}

/// A package published from this browser or loaded in Correct: its mode, and for an exam with
/// an end code, that code found again from the package as soon as the teacher's key is unlocked,
/// with what to do with it.
#[component]
pub fn PackageCodes(
    package: Rc<[u8]>,
    identity: Signal<Option<Rc<Identity>>>,
    t: &'static Texts,
) -> Element {
    let mut shown = use_signal(|| EndCode::Hidden);
    let header = mcq_crypto::inspect(&package).ok();
    let has_end_code = header.as_ref().is_some_and(|h| h.has_end_code);
    // Found again once the key is there: the teacher looking for it should not have to ask.
    let mut found_for = use_signal(|| None::<Rc<[u8]>>);
    let find = Rc::clone(&package);
    use_effect(move || {
        let Some(teacher) = identity.read().clone() else {
            return;
        };
        if !has_end_code || found_for.peek().as_deref() == Some(&*find) {
            return;
        }
        found_for.set(Some(Rc::clone(&find)));
        let package = Rc::clone(&find);
        spawn(async move {
            shown.set(EndCode::Finding);
            platform::next_frame().await;
            shown.set(
                match mcq_crypto::recover_code(&package, &teacher, CodeRole::End) {
                    Ok(Recovered::Code(code)) => EndCode::Found(code),
                    _ => EndCode::Unknown,
                },
            );
        });
    });
    let Some(header) = header else {
        return rsx! {};
    };
    rsx! {
        div { class: "package-codes",
            {mode_badge(header.practice, t)}
            if header.has_end_code {
                span { class: "end-code-line",
                    Glyph { icon: Icon::Lock }
                    " {t.end_code_line} "
                    match shown() {
                        EndCode::Hidden => rsx! { span { class: "muted", "{t.end_code_needs_key}" } },
                        EndCode::Finding => rsx! { span { class: "muted", role: "status", "{t.finding_end_code}" } },
                        EndCode::Found(code) => rsx! { strong { class: "mono big code-value", "{code}" } },
                        EndCode::Unknown => rsx! { span { class: "muted", "{t.end_code_unknown}" } },
                    }
                }
                p { class: "muted", "{t.end_code_help}" }
            }
        }
    }
}
