//! The exam room on the teacher's screen: the door the class scans, who is writing and who handed
//! in, then ending the exam, collecting the copies and showing the correction.
//!
//! `Live` is owned by the app, which visits the room every second whatever the space shown, so
//! copies reach the correction even while the teacher writes another paper.

use std::rc::Rc;

use dioxus::prelude::*;
use mcq_crypto::Identity;
use mcq_player::icon::{Glyph, Icon, IconButton};

use crate::correction::Correction;
use crate::host::{self, Collected, Host, OpenError, Row, Step};
use crate::platform;
use crate::state::{Space, Studio};
use crate::texts::{Texts, fill};

/// How often the app visits the room, in milliseconds.
const VISIT_MS: u32 = 1000;

/// The room as shown: `None` when no room is open.
#[derive(Clone)]
pub struct Live {
    pub host: Rc<Host>,
    pub title: String,
    pub step: Step,
    /// Just ended: the last pages are handing in.
    pub collecting: bool,
    pub rows: Vec<Row>,
    /// Asked when the room opened and again while it has none: a laptop joins the Wi-Fi late.
    pub links: Vec<String>,
}

impl PartialEq for Live {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.host, &other.host)
            && self.step == other.step
            && self.collecting == other.collecting
            && self.rows == other.rows
            && self.links == other.links
    }
}

/// Opens the room of a published package. The correction is then about this paper.
pub fn open(
    package: &[u8],
    title: &str,
    teacher: &Identity,
    mut live: Signal<Option<Live>>,
    mut correction: Signal<Correction>,
    t: &Texts,
) -> Result<(), String> {
    // The former room frees its port first, so the address stays the same.
    close(live, correction, Some(teacher));
    let host = Host::open(package, teacher, title).map_err(|e| t.room_error(&e))?;
    {
        let mut c = correction.write();
        c.add_file(&format!("{title}.mcqpack"), package.to_vec(), Some(teacher));
        c.focus(host.paper_id());
    }
    live.set(Some(Live {
        title: title.to_string(),
        step: host.step(),
        collecting: false,
        rows: Vec::new(),
        links: host.links(),
        host: Rc::new(host),
    }));
    Ok(())
}

/// Closes the open room, if any: what it received goes to the correction first.
fn close(
    mut live: Signal<Option<Live>>,
    correction: Signal<Correction>,
    teacher: Option<&Identity>,
) {
    let open = live.peek().as_ref().map(|l| Rc::clone(&l.host));
    if let Some(host) = open {
        hand_over(correction, host.close().copies, teacher);
        live.set(None);
    }
}

fn hand_over(
    mut correction: Signal<Correction>,
    copies: Vec<Collected>,
    teacher: Option<&Identity>,
) {
    if copies.is_empty() {
        return;
    }
    let mut c = correction.write();
    for copy in copies {
        c.collect(copy, teacher);
    }
}

impl Texts {
    fn room_error(&self, error: &OpenError) -> String {
        match error {
            OpenError::InBrowser | OpenError::NoPlayer => self.room_not_here.to_string(),
            OpenError::NoPort => self.room_no_port.to_string(),
            OpenError::Folder(why) => fill(self.room_no_folder, &[("why", why.clone())]),
            OpenError::Package => self.room_bad_package.to_string(),
        }
    }
}

/// Follows the open room for as long as the app runs.
pub async fn follow(
    mut live: Signal<Option<Live>>,
    correction: Signal<Correction>,
    identity: Signal<Option<Rc<Identity>>>,
) {
    loop {
        platform::wait(VISIT_MS).await;
        let Some(now) = live.peek().clone() else {
            continue;
        };
        let visit = now.host.visit();
        let id = identity.peek().clone();
        hand_over(correction, visit.copies, id.as_deref());
        let next = Live {
            step: now.host.step(),
            collecting: now.host.collecting(),
            rows: visit.rows,
            links: if now.links.is_empty() {
                now.host.links()
            } else {
                now.links.clone()
            },
            ..now.clone()
        };
        // The screen redraws only when something changed; a room closed meanwhile stays closed.
        if next != now && live.peek().is_some() {
            live.set(Some(next));
        }
    }
}

#[component]
pub fn RoomPanel(
    live: Signal<Option<Live>>,
    correction: Signal<Correction>,
    identity: Signal<Option<Rc<Identity>>>,
    studio: Signal<Studio>,
    question_count: usize,
    t: &'static Texts,
) -> Element {
    let mut live = live;
    let mut studio = studio;
    // Which of the computer's addresses the door shows.
    let mut shown_link = use_signal(|| 0_usize);
    let Some(now) = live() else {
        return rsx! {};
    };
    let handed_in = now.rows.iter().filter(|r| r.handed_in).count();
    let writing = now.rows.len() - handed_in;
    let host = Rc::clone(&now.host);
    let link = now
        .links
        .get(shown_link())
        .or(now.links.first())
        .cloned()
        .unwrap_or_default();
    // What the class types: the address without its "http://", which browsers add.
    let typed = link.trim_start_matches("http://").to_string();
    let others = now.links.len() > 1;
    let end = {
        let host = Rc::clone(&host);
        move |_| {
            let host = Rc::clone(&host);
            async move {
                let question = if writing == 0 {
                    t.room_confirm_end.to_string()
                } else {
                    fill(t.room_confirm_end_writing, &[("n", writing.to_string())])
                };
                if platform::confirm(&question).await {
                    host.end();
                }
            }
        }
    };
    rsx! {
        section { id: "room", class: "card room",
            div { class: "room-head",
                h2 { "{t.room_title}" }
                span { class: "muted", "{now.title}" }
            }
            if now.step == Step::Open {
                if link.is_empty() {
                    p { class: "notice warn", role: "alert", Glyph { icon: Icon::Warning } " {t.room_no_network}" }
                } else {
                    div { id: "room-door", class: "room-door",
                        div { class: "room-qr", role: "img", "aria-label": "{t.room_qr} {link}", dangerous_inner_html: host::qr_svg(&link) }
                        div { class: "room-way",
                            p { class: "room-step", "{t.room_scan}" }
                            p { class: "mono room-address", "{typed}" }
                            p { class: "muted", "{t.room_same_wifi}" }
                        }
                    }
                    div { class: "actions",
                        IconButton { icon: Icon::Open, label: t.room_full_screen, tip: t.room_full_screen_tip, shown: true,
                            onclick: move |_| platform::show_full_screen("room-door") }
                    }
                    details { class: "room-help",
                        summary { "{t.room_help}" }
                        ul { for (k, line) in t.room_help_lines.iter().enumerate() { li { key: "{k}", "{line}" } } }
                        if others {
                            p { "{t.room_other_address}" }
                            div { class: "actions",
                                for (k, other) in now.links.iter().enumerate() {
                                    button { key: "{k}", class: "small mono", "aria-pressed": "{k == shown_link()}",
                                        onclick: move |_| shown_link.set(k), "{other}" }
                                }
                            }
                        }
                    }
                }
            }
            p { class: "room-count", role: "status",
                strong { {fill(t.room_handed_in, &[("n", handed_in.to_string())])} }
                if writing > 0 {
                    span { " · " }
                    span {
                        if now.step == Step::Open || now.collecting {
                            {fill(t.room_writing, &[("n", writing.to_string())])}
                        } else {
                            {fill(t.room_collected, &[("n", writing.to_string())])}
                        }
                    }
                }
            }
            if now.rows.is_empty() {
                p { class: "muted", "{t.room_empty}" }
            } else {
                ul { class: "room-rows",
                    for (k, row) in now.rows.iter().enumerate() {
                        li { key: "{k}", class: if row.handed_in { "in" } else if row.silent { "silent" } else { "writing" },
                            span { class: "room-name", "{row.name}" }
                            span { class: "room-state",
                                if row.handed_in {
                                    Glyph { icon: Icon::Check } " {t.room_row_in}"
                                } else if row.silent && now.step == Step::Open {
                                    "{row.answered}/{question_count} · {t.room_row_silent}"
                                } else {
                                    "{row.answered}/{question_count}"
                                }
                            }
                        }
                    }
                }
            }
            match now.step {
                Step::Open => rsx! {
                    div { class: "actions",
                        button { class: "primary", disabled: now.rows.is_empty(), onclick: end, "{t.room_end}" }
                        // Once someone writes, one way out: the one that collects the copies.
                        if now.rows.is_empty() { {close_button(live, correction, identity, 0, t)} }
                    }
                    p { class: "muted small-text", "{t.room_safe}" }
                },
                Step::Over | Step::Correction => rsx! {
                    if now.step == Step::Correction {
                        p { class: "notice", Glyph { icon: Icon::Check } " {t.room_correction_shown}" }
                    }
                    div { class: "actions",
                        button { class: "primary",
                            onclick: move |_| {
                                studio.write().space = Space::Correct;
                                crate::editor::to_top();
                            },
                            "{t.room_see_results}"
                        }
                        if now.step == Step::Over && host.has_correction() {
                            button {
                                onclick: {
                                    let host = Rc::clone(&host);
                                    move |_| {
                                        host.show_correction();
                                        live.with_mut(|l| if let Some(l) = l { l.step = Step::Correction });
                                    }
                                },
                                "{t.room_show_correction}"
                            }
                        }
                        {close_button(live, correction, identity, if now.collecting { writing } else { 0 }, t)}
                    }
                },
            }
            p { class: "muted small-text", {fill(t.room_folder, &[("folder", host.folder())])} }
        }
    }
}

/// Closes the room; asked first while students are still writing.
fn close_button(
    live: Signal<Option<Live>>,
    correction: Signal<Correction>,
    identity: Signal<Option<Rc<Identity>>>,
    writing: usize,
    t: &'static Texts,
) -> Element {
    rsx! {
        button { class: "link",
            onclick: move |_| async move {
                if writing == 0 || platform::confirm(t.room_confirm_close).await {
                    let teacher = identity.peek().clone();
                    close(live, correction, teacher.as_deref());
                }
            },
            "{t.room_close}"
        }
    }
}
