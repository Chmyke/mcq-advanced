//! The Publish space: how students take the paper (in a room opened here, or from a file they
//! send back), what still deserves a look, the room or the package that comes of it, the paper to
//! print, and the teacher's key.
//!
//! The choices live in `Publishing`, owned by the app, so they survive a visit to another space;
//! a result made with other choices, or before the paper changed, is greyed and says so.

use std::rc::Rc;

use dioxus::prelude::*;
use mcq_crypto::{Identity, KdfParams};
use mcq_edit::qcmz;
use mcq_model::{Issue, Severity};
use mcq_player::b64;
use mcq_player::icon::{Glyph, Icon, IconButton};
use mcq_publish::{Mode, Published, RoomSheet, TeacherSheet};

use crate::correction::{Correction, KeptPaper};
use crate::identity::IdentityCard;
use crate::paper_sheet::{PAPER_KEY, PAPER_SHEET, paper_sheets};
use crate::platform;
use crate::room::{self, Live, RoomPanel};
use crate::sheets::{ROOM_SHEET, TEACHER_SHEET, mode_badge, room_sheet, teacher_sheet};
use crate::state::{self, Space, Studio};
use crate::texts::{Texts, fill};

/// How the paper reaches the students and their copies come back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// In class: this computer serves the paper, the copies arrive by themselves (`crate::room`).
    Room,
    /// At a distance: a link or a file to send, a copy to send back.
    File,
}

/// How students take the paper. The opening code is opt-in: it adds a step for everyone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choices {
    pub way: Way,
    pub practice: bool,
    pub opening_code: bool,
    pub end_code: bool,
}

impl Default for Choices {
    fn default() -> Self {
        Self {
            way: if crate::host::CAN_HOST {
                Way::Room
            } else {
                Way::File
            },
            practice: false,
            opening_code: false,
            // On, since a paper published without it can never show its correction to students.
            end_code: true,
        }
    }
}

impl Choices {
    pub fn mode(self) -> Mode {
        match (self.practice, self.way) {
            (true, _) => Mode::Practice,
            // The room opens the paper and the correction itself: no code to give anyone.
            (false, Way::Room) => Mode::Exam {
                opening_code: false,
                end_code: true,
            },
            (false, Way::File) => Mode::Exam {
                opening_code: self.opening_code,
                end_code: self.end_code,
            },
        }
    }
}

/// Where students open a paper sent by link or by file.
const PLAYER_URL: &str = "https://mickaelmancini.com/mcq-advanced/player/";

/// The Publish space's state, kept by the app across spaces.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Publishing {
    pub choices: Choices,
    /// The paper to print is unfolded.
    pub paper_shown: bool,
}

/// A publication of this session: what to show and what to download again.
pub struct Done {
    pub published: Published,
    pub sheet: RoomSheet,
    pub teacher: TeacherSheet,
    pub file_name: String,
    /// What it was published with, to tell when the screen no longer matches it.
    pub choices: Choices,
    pub revision: u64,
}

/// Why a shown result no longer matches what Publish would make now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stale {
    Choices,
    Paper,
}

impl Done {
    pub fn stale(&self, choices: Choices, revision: u64) -> Option<Stale> {
        if self.choices != choices {
            Some(Stale::Choices)
        } else if self.revision != revision {
            Some(Stale::Paper)
        } else {
            None
        }
    }
}

/// The package's file name in the interface language: `algebra-exam.mcqpack`.
pub fn package_file_name(studio: &Studio, practice: bool, t: &Texts) -> String {
    mcq_publish::package_file_name(&qcmz::file_stem(&studio.project), practice, t.package_words)
}

/// A warning to read before publishing, and where to read it: a question's number, or the
/// Settings space for the paper and its themes.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub message: String,
    /// The question's id and number, 1 for the first.
    pub question: Option<(String, usize)>,
}

/// The warnings left, advice aside, each once, in the order of the paper: the same findings
/// Write and Settings show.
pub fn findings(studio: &Studio, t: &Texts) -> Vec<Finding> {
    let paper = &studio.project.paper;
    let issues = studio.issues();
    let warning = |i: &&Issue| i.severity == Severity::Warning && !state::is_advice(i);
    let mut out: Vec<Finding> = paper
        .questions
        .iter()
        .enumerate()
        .flat_map(|(n, q)| {
            state::issues_for(paper, &issues, &q.id)
                .into_iter()
                .filter(warning)
                .map(move |i| Finding {
                    message: t.form_issue(i),
                    question: Some((q.id.clone(), n + 1)),
                })
        })
        .collect();
    out.extend(
        state::paper_issues(paper, &issues)
            .into_iter()
            .filter(warning)
            .map(|i| Finding {
                message: format!("{}{}", t.place(&i.location, paper), t.form_issue(i)),
                question: None,
            }),
    );
    out
}

#[component]
pub fn PublishSpace(
    studio: Signal<Studio>,
    identity: Signal<Option<Rc<Identity>>>,
    done: Signal<Option<Rc<Done>>>,
    live: Signal<Option<Live>>,
    correction: Signal<Correction>,
    publishing: Signal<Publishing>,
    t: &'static Texts,
) -> Element {
    let (mut studio, mut publishing) = (studio, publishing);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let choices = publishing.read().choices;
    let mut choose = move |change: fn(&mut Choices, bool), value: bool| {
        change(&mut publishing.write().choices, value);
    };

    let blocking = mcq_publish::blocking_issues(&studio.read().project.paper).len();
    let found = findings(&studio.read(), t);
    // Advice to enrich the correction is counted apart: dozens of "no rule to remember" would
    // drown what a candidate trips over.
    let advised = {
        let s = studio.read();
        state::questions_with_advice(&s.project.paper, &s.issues())
    };
    let mut needs_key = use_signal(|| false);
    let mut link_copied = use_signal(|| false);

    let publish = move |_| async move {
        busy.set(true);
        platform::next_frame().await;
        let Some(teacher) = crate::identity::for_publishing(identity).await else {
            needs_key.set(true);
            busy.set(false);
            platform::scroll_into_view("key");
            return;
        };
        needs_key.set(false);
        link_copied.set(false);
        let choices = publishing.peek().choices;
        let s = studio.read();
        let result = mcq_publish::publish(
            &teacher,
            &s.project.paper,
            |path: &str| {
                s.project
                    .media
                    .get(path)
                    .cloned()
                    .ok_or_else(|| "missing".to_string())
            },
            choices.mode(),
            KdfParams::CODE,
            &mut platform::rng(),
        );
        let mut kept = None;
        match result {
            Ok(published) if choices.way == Way::Room => {
                let title = s.project.paper.title.clone();
                match room::open(&published.package, &title, &teacher, live, correction, t) {
                    Ok(()) => {
                        kept = Some(KeptPaper {
                            file_name: package_file_name(&s, choices.practice, t),
                            title,
                            package: published.package,
                        });
                        done.set(None);
                        error.set(None);
                    }
                    Err(why) => error.set(Some(why)),
                }
            }
            Ok(published) => {
                let file_name = package_file_name(&s, choices.practice, t);
                platform::download(&file_name, &b64::encode(&published.package));
                let sheet = RoomSheet::new(&s.project.paper, &published);
                let teacher_sheet = TeacherSheet::new(&s.project.paper, &published, &file_name);
                kept = Some(KeptPaper {
                    file_name: file_name.clone(),
                    title: s.project.paper.title.clone(),
                    package: published.package.clone(),
                });
                done.set(Some(Rc::new(Done {
                    published,
                    sheet,
                    teacher: teacher_sheet,
                    file_name,
                    choices,
                    revision: s.revision,
                })));
                error.set(None);
            }
            Err(e) => error.set(Some(e.to_string())),
        }
        drop(s);
        busy.set(false);
        if kept.is_some() {
            // On a tablet the result is below the fold: bring it into view.
            platform::scroll_into_view(match choices.way {
                Way::Room => "room",
                Way::File => "publish-result",
            });
        }
        // Correct opens on it next time, even after the browser was closed.
        if let Some(kept) = kept {
            platform::keep_published(kept.encode()).await;
        }
    };

    // After a reload nothing was published in this session: the last publication kept in this
    // browser still gives back its end code, so the teacher does not have to look for it.
    let in_room = use_memo(move || live.read().is_some());
    let earlier = use_resource(move || async move {
        // Asked again when a room closes: its paper is the last one then.
        let _ = in_room();
        platform::kept_published()
            .await
            .and_then(|text| KeptPaper::decode(&text))
    });
    let last = done.read().clone();
    let earlier = if last.is_none() && !in_room() {
        earlier.read().clone().flatten()
    } else {
        None
    };
    let stale = last
        .as_ref()
        .and_then(|d| d.stale(choices, studio.read().revision));
    let paper_shown = publishing.read().paper_shown;
    rsx! {
        div { class: "publish",
            if blocking > 0 { p { class: "notice warn", role: "alert", "{t.publish_blocked} ({blocking})" } }
            if in_room() {
                RoomPanel { live, correction, identity, studio, question_count: studio.read().project.paper.questions.len(), t }
            }
            if !in_room() {
            section { class: "card",
                h2 { "{t.mode}" }
                div { class: "ways", role: "radiogroup", "aria-label": "{t.mode}",
                    for (way, icon, name, help) in [
                        (Way::Room, Icon::Phone, t.way_room, if crate::host::CAN_HOST { t.way_room_help } else { t.way_room_elsewhere }),
                        (Way::File, Icon::Send, t.way_file, t.way_file_help),
                    ] {
                        label { key: "{name}", class: if choices.way == way { "way chosen" } else { "way" },
                            input { r#type: "radio", name: "way", checked: choices.way == way,
                                disabled: way == Way::Room && !crate::host::CAN_HOST,
                                onchange: move |_| publishing.write().choices.way = way }
                            Glyph { icon }
                            span { class: "way-text", strong { "{name}" } span { class: "muted", "{help}" } }
                        }
                    }
                }
                label { class: "check",
                    input { r#type: "checkbox", checked: choices.practice, onchange: move |e: FormEvent| choose(|c, v| c.practice = v, e.checked()) }
                    "{t.mode_practice}"
                }
                if !choices.practice && choices.way == Way::File {
                    label { class: "check indent",
                        input { r#type: "checkbox", checked: choices.opening_code, onchange: move |e: FormEvent| choose(|c, v| c.opening_code = v, e.checked()) }
                        Glyph { icon: Icon::Key }
                        "{t.with_opening_code}"
                    }
                    p { class: "muted indent", "{t.opening_code_help}" }
                    label { class: "check indent",
                        input { r#type: "checkbox", checked: choices.end_code, onchange: move |e: FormEvent| choose(|c, v| c.end_code = v, e.checked()) }
                        Glyph { icon: Icon::Lock }
                        "{t.with_end_code}"
                    }
                    p { class: "muted indent", "{t.end_code_help}" }
                    if choices.opening_code || choices.end_code {
                        p { class: "muted indent", Glyph { icon: Icon::Info } " {t.code_on_publish}" }
                    }
                }
                if blocking == 0 && !found.is_empty() {
                    div { class: "publish-findings",
                        p { Glyph { icon: Icon::Warning } " " {fill(t.publish_findings, &[("n", found.len().to_string())])} }
                        ul {
                            for (k, finding) in found.into_iter().enumerate() {
                                li { key: "{k}",
                                    "{finding.message} "
                                    match finding.question {
                                        Some((id, number)) => rsx! {
                                            button { r#type: "button", class: "link",
                                                onclick: move |_| {
                                                    let mut s = studio.write();
                                                    s.select(&id);
                                                    s.space = Space::Write;
                                                },
                                                {fill(t.go_to_question, &[("n", number.to_string())])}
                                            }
                                        },
                                        None => rsx! {
                                            button { r#type: "button", class: "link",
                                                onclick: move |_| studio.write().space = Space::Settings,
                                                "{t.go_to_settings}"
                                            }
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
                if blocking == 0 && advised > 0 {
                    p { class: "muted", Glyph { icon: Icon::Info } " " {fill(t.publish_advice, &[("n", advised.to_string())])} }
                }
                // A decisive action: the word stays, the icon only echoes the Publish space.
                button {
                    class: "primary",
                    "data-icon": "text",
                    disabled: busy() || blocking > 0,
                    onclick: publish,
                    if choices.way == Way::Room {
                        Glyph { icon: Icon::Phone }
                        "{t.open_room}"
                    } else {
                        Glyph { icon: Icon::Send }
                        "{t.publish}"
                    }
                }
                if needs_key() { p { class: "error", role: "alert", "{t.publish_needs_identity}" } }
                if busy() { p { class: "muted", role: "status", "{t.working}" } }
                if let Some(message) = error() { p { class: "error", role: "alert", "{message}" } }
            }
            if let Some(kept) = earlier {
                section { id: "publish-earlier", class: "card",
                    h2 { "{t.earlier_title}" }
                    p { strong { "{kept.title}" } }
                    if crate::host::CAN_HOST {
                        div { class: "actions",
                            button { disabled: busy(),
                                onclick: {
                                    let kept = kept.clone();
                                    move |_| {
                                        let kept = kept.clone();
                                        async move {
                                            let Some(teacher) = crate::identity::for_publishing(identity).await else {
                                                needs_key.set(true);
                                                return;
                                            };
                                            match room::open(&kept.package, &kept.title, &teacher, live, correction, t) {
                                                Ok(()) => error.set(None),
                                                Err(why) => error.set(Some(why)),
                                            }
                                        }
                                    }
                                },
                                "{t.reopen_room}"
                            }
                        }
                        p { class: "muted", "{t.reopen_room_help}" }
                    }
                    crate::sheets::PackageCodes { package: Rc::<[u8]>::from(kept.package.as_slice()), identity, t }
                    p { class: "muted", "{t.earlier_hint}" }
                }
            }
            }
            if let Some(last) = last {
                section { id: "publish-result", class: if stale.is_some() { "card result stale" } else { "card result" },
                    if let Some(why) = stale {
                        p { class: "notice warn", role: "status",
                            Glyph { icon: Icon::Warning }
                            " "
                            if why == Stale::Choices { "{t.stale_choices}" } else { "{t.stale_paper}" }
                        }
                    }
                    div { class: "result-head",
                        {mode_badge(last.published.practice, t)}
                        p { "{t.published} " strong { class: "mono", "{last.file_name}" } }
                    }
                    if stale.is_none() {
                        if let Some(code) = &last.published.end_code {
                            div { class: "notice secret",
                                Glyph { icon: Icon::Lock }
                                strong { " {t.end_code}" } " " span { class: "mono big code-value", "{code}" }
                                p { "{t.end_code_hint}" }
                            }
                        }
                        div { class: "actions",
                            IconButton { class: "primary", icon: Icon::Print, label: t.print_sheet, shown: true, onclick: move |_| platform::print_sheet(ROOM_SHEET) }
                            if !last.published.practice {
                                IconButton { icon: Icon::Print, label: t.print_teacher_sheet, shown: true, onclick: move |_| platform::print_sheet(TEACHER_SHEET) }
                            }
                            IconButton { icon: Icon::Download, label: t.download_again, shown: true, onclick: {
                                let last = Rc::clone(&last);
                                move |_| platform::download(&last.file_name, &b64::encode(&last.published.package))
                            } }
                        }
                        h2 { "{t.distribute_title}" }
                        if let Some(link) = mcq_player::sealed_text::paper_link(PLAYER_URL, &last.published.package) {
                            div { class: "paper-link",
                                p { "{t.link_help}" }
                                button { class: "primary",
                                    onclick: move |_| {
                                        let link = link.clone();
                                        async move { link_copied.set(platform::copy_text(&link).await); }
                                    },
                                    Glyph { icon: Icon::Copy }
                                    "{t.copy_link}"
                                }
                                if link_copied() { span { class: "muted", role: "status", " {t.link_copied}" } }
                            }
                        }
                        ol {
                            for (k, step) in t.distribute_steps.iter().enumerate() {
                                if k != 2 || last.published.opening_code.is_some() {
                                    li { key: "{k}", {fill(step, &[("file", last.file_name.clone())])} }
                                }
                            }
                        }
                    }
                }
                if stale.is_none() {
                    {room_sheet(&last.sheet, t)}
                    {teacher_sheet(&last.teacher, t)}
                }
            }
            section { id: "paper-to-print", class: "card",
                h2 { Glyph { icon: Icon::Print } " {t.paper_title}" }
                p { class: "muted",
                    if studio.read().project.paper.shuffle_options { "{t.paper_help_shuffled}" } else { "{t.paper_help_in_order}" }
                }
                div { class: "actions",
                    IconButton { icon: Icon::Sheet, label: if paper_shown { t.hide_paper } else { t.show_paper }, shown: true,
                        aria_expanded: if paper_shown { "true" } else { "false" },
                        onclick: move |_| publishing.with_mut(|p| p.paper_shown = !p.paper_shown) }
                    if paper_shown {
                        IconButton { class: "primary", icon: Icon::Print, label: t.print_paper, shown: true, onclick: move |_| platform::print_sheet(PAPER_SHEET) }
                        IconButton { icon: Icon::Print, label: t.print_paper_key, shown: true, onclick: move |_| platform::print_sheet(PAPER_KEY) }
                    }
                }
            }
            if paper_shown {
                {paper_sheets(&studio.read(), t)}
            }
            div { id: "key", IdentityCard { identity, needed: needs_key(), t } }
        }
    }
}
