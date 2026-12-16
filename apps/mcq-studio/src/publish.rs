//! The Publish space: the teacher's key, how students take the paper, what still deserves a
//! look, the package and its sheets, and the paper to print.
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

use crate::correction::KeptPaper;
use crate::identity::IdentityCard;
use crate::paper_sheet::{PAPER_KEY, PAPER_SHEET, paper_sheets};
use crate::platform;
use crate::sheets::{ROOM_SHEET, TEACHER_SHEET, mode_badge, room_sheet, teacher_sheet};
use crate::state::{self, Space, Studio};
use crate::texts::{Texts, fill};

/// How students take the paper. Both codes are opt-in: each adds a step for the teacher and the
/// students.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Choices {
    pub practice: bool,
    pub opening_code: bool,
    pub end_code: bool,
}

impl Choices {
    pub fn mode(self) -> Mode {
        if self.practice {
            Mode::Practice
        } else {
            Mode::Exam {
                opening_code: self.opening_code,
                end_code: self.end_code,
            }
        }
    }

    /// "Exam · opening code · end code", as the recap above Publish says it.
    pub fn recap(self, t: &Texts) -> String {
        if self.practice {
            return format!("{} · {}", t.mode_practice_short, t.recap_no_code);
        }
        let mut parts = vec![t.mode_exam_short];
        if self.opening_code {
            parts.push(t.with_opening_code);
        }
        if self.end_code {
            parts.push(t.with_end_code);
        }
        if parts.len() == 1 {
            parts.push(t.recap_no_code);
        }
        parts.join(" · ")
    }
}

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
    let no_identity = identity.read().is_none();

    let publish = move |_| async move {
        let Some(teacher) = identity.read().clone() else {
            return;
        };
        busy.set(true);
        platform::next_frame().await;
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
            platform::scroll_into_view("publish-result");
        }
        // Correct opens on it next time, even after the browser was closed.
        if let Some(kept) = kept {
            platform::keep_published(kept.encode()).await;
        }
    };

    // After a reload nothing was published in this session: the last publication kept in this
    // browser still gives back its end code, so the teacher does not have to look for it.
    let earlier = use_resource(|| async {
        platform::kept_published()
            .await
            .and_then(|text| KeptPaper::decode(&text))
    });
    let last = done.read().clone();
    let earlier = if last.is_none() {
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
            IdentityCard { identity, t }
            section { class: "card",
                h2 { "{t.mode}" }
                label { class: "check",
                    input { r#type: "radio", name: "mode", checked: !choices.practice, onchange: move |_| choose(|c, v| c.practice = v, false) }
                    "{t.mode_exam}"
                }
                if !choices.practice {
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
                label { class: "check",
                    input { r#type: "radio", name: "mode", checked: choices.practice, onchange: move |_| choose(|c, v| c.practice = v, true) }
                    "{t.mode_practice}"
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
                p { class: "publish-recap", {fill(t.publish_recap, &[("what", choices.recap(t))])} }
                // A decisive action: the word stays, the icon only echoes the Publish space.
                button {
                    class: "primary",
                    "data-icon": "text",
                    disabled: busy() || blocking > 0 || no_identity,
                    "aria-describedby": if no_identity { "publish-why" } else { "" },
                    onclick: publish,
                    Glyph { icon: Icon::Send }
                    "{t.publish}"
                }
                if no_identity { p { id: "publish-why", class: "muted", "{t.publish_needs_identity}" } }
                if busy() { p { class: "muted", role: "status", "{t.working}" } }
                if let Some(message) = error() { p { class: "error", role: "alert", "{message}" } }
            }
            if let Some(kept) = earlier {
                section { id: "publish-earlier", class: "card",
                    h2 { "{t.earlier_title}" }
                    p { "{t.published} " strong { class: "mono", "{kept.file_name}" } }
                    crate::sheets::PackageCodes { package: Rc::<[u8]>::from(kept.package.as_slice()), identity, t }
                    p { class: "muted", "{t.earlier_hint}" }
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
        }
    }
}
