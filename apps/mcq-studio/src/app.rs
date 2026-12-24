//! The Studio: three spaces (Write, Settings, Publish), files dropped or pasted anywhere, and the
//! draft kept in the browser after every change.

use std::rc::Rc;

use dioxus::prelude::*;
use mcq_crypto::Identity;
use mcq_edit::{Project, qcmz};
use mcq_player::icon::{Glyph, Icon, IconButton, IconFile, IconMenu};
use mcq_player::{b64, render};

use crate::actions;
use crate::class_stats::ClassResults;
use crate::correct::CorrectSpace;
use crate::correction::{Correction, is_correction_file};
use crate::demo::{self, Tour};
use crate::editor::write_space;
use crate::platform::{self, DROP_AND_PASTE_SCRIPT};
use crate::publish::{Done, PublishSpace, Publishing};
use crate::room::Live;
use crate::settings::settings_space;
use crate::state::{Space, Studio};
use crate::texts::{Lang, texts};
use crate::{STUDIO_STYLE, STYLE};

/// How often the draft is saved when something changed, in milliseconds.
const AUTOSAVE_MS: u32 = 1500;

/// The page's keyboard and pointer habits, installed once:
/// - Ctrl+Z (Cmd+Z) undoes and Ctrl+Y or Ctrl+Shift+Z redoes, sent as "undo" and "redo",
///   except in a field, where the browser undoes the typing;
/// - a menu closes on a click outside it, and on Escape wherever the keyboard is (inside, the
///   menu closes itself);
/// - the field the caret leaves is remembered with its selection (`window.mcqLastField`), for
///   the formula palette to insert where the teacher was typing;
/// - the bar's height is kept in `--studio-bar`, for what sticks under it to start below it.
const KEYS_SCRIPT: &str = r#"
const measure = () => {
    const bar = document.querySelector('.studio-bar');
    if (!bar) { setTimeout(measure, 200); return; }
    const set = () => document.documentElement.style.setProperty('--studio-bar', bar.getBoundingClientRect().height + 'px');
    new ResizeObserver(set).observe(bar);
    set();
};
measure();
const editable = (el) => !!el && (el.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(el.tagName));
const menuOf = (el) => (el && el.closest) ? el.closest('.icon-menu') : null;
const closeMenus = (keep) => document.querySelectorAll('.icon-menu').forEach((menu) => {
    if (menu === keep) return;
    const open = menu.querySelector(':scope > [aria-expanded="true"]');
    if (open) open.click();
});
document.addEventListener('pointerdown', (e) => closeMenus(menuOf(e.target)), true);
document.addEventListener('focusout', (e) => {
    const el = e.target;
    if (!el || !el.dataset || !el.dataset.field) return;
    const end = el.value ? el.value.length : 0;
    window.mcqLastField = {
        question: el.dataset.question || '',
        field: el.dataset.field,
        start: el.selectionStart ?? end,
        end: el.selectionEnd ?? end,
    };
}, true);
document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') { closeMenus(menuOf(e.target)); return; }
    if (!(e.ctrlKey || e.metaKey) || e.altKey || editable(e.target)) return;
    const key = e.key.toLowerCase();
    if (key === 'z' && !e.shiftKey) { e.preventDefault(); dioxus.send('undo'); }
    else if (key === 'y' || (key === 'z' && e.shiftKey)) { e.preventDefault(); dioxus.send('redo'); }
});
await new Promise(() => {});
"#;

#[component]
pub fn App() -> Element {
    let mut lang = use_signal(Lang::default);
    let mut studio = use_signal(|| Studio::new(Project::starter("", "")));
    let mut ready = use_signal(|| false);
    let mut notice = use_signal(|| None::<String>);
    let mut saved = use_signal(|| false);
    let recording = use_signal(|| false);
    // Dark unless the teacher picks light, for the Studio (remembered on this device) and for its
    // student preview (not remembered).
    let mut dark = use_signal(|| true);
    // The student preview follows the Studio's theme until it is given its own.
    let preview = crate::preview::use_preview(dark);
    let identity = use_signal(|| None::<Rc<Identity>>);
    let done = use_signal(|| None::<Rc<Done>>);
    let publishing = use_signal(Publishing::default);
    let live = use_signal(|| None::<Live>);
    let mut correction = use_signal(Correction::default);
    let tour = use_signal(|| false);
    // Shown over a blank draft until the teacher picks a way to start.
    let mut welcome = use_signal(|| false);
    // Analysed again only when the copies or the decisions change, not at every keystroke.
    let class = use_memo(move || ClassResults::from_correction(&correction.read()));
    // The key locked or changed: the correction it opened is sealed again, until a key opens it.
    use_effect(move || {
        if identity.read().is_none() {
            let open = correction.peek().is_open() && !correction.peek().sample;
            if open {
                correction.write().lock();
            }
        }
    });

    // The exam room goes on whatever the space shown.
    use_future(move || crate::room::follow(live, correction, identity));

    use_effect(move || {
        let tag = if lang() == Lang::Fr { "fr" } else { "en" };
        let _ = document::eval(&format!("document.documentElement.lang = '{tag}';"));
    });

    // Restores the draft, then saves it whenever it changed.
    use_future(move || async move {
        let language = Lang::from_tag(&platform::interface_language().await);
        lang.set(language);
        dark.set(platform::remembered_dark().await);
        crate::identity::restore(identity).await;
        let t = texts(language);
        let restored = platform::load_draft()
            .await
            .and_then(|text| b64::decode(&text))
            .and_then(|bytes| qcmz::import(&bytes).ok());
        match restored {
            Some((project, issues)) => {
                studio.set(Studio::with_issues(project, issues));
                // An empty draft restored is nothing to announce.
                if !studio.read().is_blank() {
                    notice.set(Some(t.restored.to_string()));
                }
            }
            None => {
                let code = if language == Lang::Fr { "fr" } else { "en" };
                studio.set(Studio::new(Project::starter(t.new_paper_title, code)));
            }
        }
        welcome.set(studio.read().is_blank());
        ready.set(true);
        let mut last_saved = studio.read().revision;
        // A paper given by link (`?open=...`, such as the website demo) opens over the draft,
        // after the usual question when the draft would be lost, and becomes the draft.
        match platform::paper_from_link().await {
            Some(Some((name, bytes))) => actions::open_paper(studio, notice, t, &name, bytes).await,
            Some(None) => notice.set(Some(t.link_failed.to_string())),
            None => {}
        }
        // A visit left without its button (a reload, a closed tab) resumes: the draft set aside
        // stays reachable through the tour's way out.
        if platform::teacher_demo_from_link().await || platform::aside_draft().await.is_some() {
            demo::open(studio, correction, notice, tour, t, language).await;
        }
        loop {
            let _ = document::eval(&format!(
                "await new Promise((r) => setTimeout(r, {AUTOSAVE_MS})); return 0;"
            ))
            .join::<u32>()
            .await;
            let revision = studio.read().revision;
            if revision == last_saved {
                continue;
            }
            // A refused paste is a hint for the moment: once the teacher writes again, it goes.
            if notice.peek().as_deref() == Some(t.paste_refused) {
                notice.set(None);
            }
            let bytes = qcmz::export(&studio.read().project);
            if let Ok(bytes) = bytes
                && platform::save_draft(b64::encode(&bytes)).await
            {
                last_saved = revision;
                saved.set(true);
            }
        }
    });

    mcq_player::icon::use_keep_in_view();
    // Ctrl+Z and Ctrl+Y outside the fields, which keep the browser's own undo for their text.
    use_future(move || async move {
        let mut keys = document::eval(KEYS_SCRIPT);
        while let Ok(key) = keys.recv::<String>().await {
            match key.as_str() {
                "undo" => {
                    studio.write().undo();
                }
                "redo" => {
                    studio.write().redo();
                }
                _ => {}
            }
        }
    });
    // Files dropped on the page or pasted: papers open, media join the selected question. Text
    // pasted outside a field opens as a paper when it holds one.
    use_future(move || async move {
        let mut events = document::eval(DROP_AND_PASTE_SCRIPT);
        while let Ok((name, data)) = events.recv::<(String, String)>().await {
            let t = texts(lang());
            // Copies pasted from messages go to Correct, as the files do.
            if name == platform::PASTED_TEXT && mcq_player::sealed_text::holds(&data) {
                let id = identity.read().clone();
                correction
                    .write()
                    .add_file(t.pasted_title, data.into_bytes(), id.as_deref());
                studio.write().space = Space::Correct;
                continue;
            }
            if name == platform::PASTED_TEXT {
                actions::open_pasted(studio, notice, t, &data).await;
                continue;
            }
            let Some(bytes) = b64::decode(&data) else {
                continue;
            };
            // Packages and copies go to the Correct space.
            if is_correction_file(&name, &bytes) {
                let id = identity.read().clone();
                correction.write().add_file(&name, bytes, id.as_deref());
                studio.write().space = Space::Correct;
                continue;
            }
            if actions::is_paper_file(&name) {
                actions::open_paper(studio, notice, t, &name, bytes).await;
                continue;
            }
            let selected = studio.read().selected.clone();
            match selected {
                Some(id) => actions::add_media(studio, notice, t, &id, &name, bytes),
                None => notice.set(Some(t.no_question_for_media.to_string())),
            }
        }
    });

    let t = texts(lang());
    let theme = if dark() { "dark" } else { "light" };
    let space = studio.read().space;
    // In Correct the bar names the paper being corrected, not the draft in the editor.
    let title = match (space, correction.read().package.as_ref()) {
        (Space::Correct, Some(package)) => package.key.title.clone(),
        _ => studio.read().project.paper.title.clone(),
    };
    // What takes something away is announced with its way back, and stays told through later
    // steps; Ctrl+Z undoes the rest, and the banner names what it undid.
    let announced = studio
        .read()
        .announce
        .clone()
        .filter(|a| a.undone || a.gesture.is_announced());
    let can_redo = studio.read().can_redo();
    let tabs = [
        (Space::Write, Icon::Pen, t.space_write, t.tip_space_write),
        (
            Space::Settings,
            Icon::Sliders,
            t.space_settings,
            t.tip_space_settings,
        ),
        (
            Space::Publish,
            Icon::Send,
            t.space_publish,
            t.tip_space_publish,
        ),
        (
            Space::Correct,
            Icon::Correct,
            t.space_correct,
            t.tip_space_correct,
        ),
    ];
    rsx! {
        style { {STYLE} }
        style { {STUDIO_STYLE} }
        div { class: "app studio", "data-theme": "{theme}",
            div { class: "studio-bar",
                header { class: "top studio-top",
                    // The title is cut to its room, whole in its tip: the bar keeps its layout.
                    div { class: "brand", title: "{title}", span { class: "brand-name", "{t.brand}" } span { class: "muted paper-title", "· {title}" } }
                    nav { class: "spaces segmented", "aria-label": "{t.brand}",
                        for (s, icon, label, tip) in tabs {
                            IconButton {
                                key: "{label}",
                                icon, label, tip, shown: true,
                                aria_pressed: "{space == s}",
                                onclick: move |_| {
                                    // A notice belongs to the space it came from.
                                    if studio.peek().space != s {
                                        notice.set(None);
                                        crate::editor::to_top();
                                    }
                                    studio.write().space = s;
                                },
                            }
                        }
                    }
                    div { class: "prefs",
                        IconButton { icon: Icon::FileNew, label: t.new_paper, tip: t.tip_new, shown: true,
                            onclick: move |_| async move {
                                let blank = studio.read().is_blank();
                                if blank || platform::confirm(t.confirm_replace).await {
                                    let code = if lang() == Lang::Fr { "fr" } else { "en" };
                                    studio.write().replace(Project::starter(t.new_paper_title, code), Vec::new());
                                }
                            },
                        }
                        IconFile { icon: Icon::Open, label: t.import, tip: t.tip_import, accept: actions::PAPER_FILES, shown: true,
                            onchange: move |e: FormEvent| async move {
                                if let Some(file) = e.files().into_iter().next()
                                    && let Ok(bytes) = file.read_bytes().await
                                {
                                    let name = file.name();
                                    // A package or a copy picked here belongs to Correct: it goes
                                    // there, as when dropped, and the notice says so.
                                    if is_correction_file(&name, &bytes) {
                                        let id = identity.read().clone();
                                        correction.write().add_file(&name, bytes.to_vec(), id.as_deref());
                                        studio.write().space = Space::Correct;
                                        notice.set(Some(t.opened_in_correct.to_string()));
                                    } else {
                                        actions::open_paper(studio, notice, t, &name, bytes.to_vec()).await;
                                    }
                                }
                            },
                        }
                        IconButton { icon: Icon::Paste, label: t.paste, tip: t.tip_paste, shown: true,
                            onclick: move |_| async move {
                                match platform::read_clipboard().await {
                                    Some(text) => actions::open_pasted(studio, notice, t, &text).await,
                                    None => notice.set(Some(t.paste_refused.to_string())),
                                }
                            },
                        }
                        IconMenu { icon: Icon::Download, label: t.export, tip: t.tip_export, shown: true,
                            {actions::export_item(t.export_qcmz, t.export_qcmz_help, Some(t.export_has_answers), move |_| actions::export_qcmz(studio, notice, t))}
                            {actions::export_item(t.export_source, t.export_source_help, Some(t.export_has_answers), move |_| actions::export_source(studio, notice, t))}
                            {actions::export_item(t.export_student, t.export_student_help, None, move |_| actions::show_paper_to_print(studio, publishing, notice))}
                            {actions::export_item(t.export_moodle, t.export_moodle_help, Some(t.export_has_answers), move |_| actions::export_moodle(studio, notice, t))}
                        }
                        // Always within reach, unlike the welcome screen that offers the prompt first.
                        IconMenu { icon: Icon::Help, label: t.help, tip: t.tip_help, shown: true,
                            a { href: crate::editor::tutorial_link(t.lang), target: "_blank", rel: "noopener", "{t.help_tutorial}" }
                            a { href: crate::editor::guide_link(t.lang), target: "_blank", rel: "noopener", "{t.help_guide}" }
                            button { onclick: move |_| notice.set(Some(t.shortcuts.to_string())), "{t.help_shortcuts}" }
                            button { onclick: move |_| notice.set(Some(crate::settings::scoring_sentence(&studio.read().project.paper, t))), "{t.help_scoring}" }
                            button { onclick: move |_| async move { crate::welcome::copy_ai_prompt(notice, t).await }, "{t.copy_prompt}" }
                            button { onclick: move |_| async move { demo::open(studio, correction, notice, tour, t, lang()).await }, "{t.welcome_demo}" }
                        }
                        {render::theme_switch(dark(), [t.theme_dark, t.theme_light], [t.tip_theme_dark, t.tip_theme_light],
                            EventHandler::new(move |pick| { dark.set(pick); platform::remember_dark(pick); }))}
                    }
                }
                div { class: "status-line",
                    // Only the notices are announced, not the "saved" mark after every keystroke.
                    span { role: "status",
                        if let Some(message) = notice() {
                            span { "{message}" }
                            IconButton { class: "link", icon: Icon::Close, label: t.close, onclick: move |_| notice.set(None) }
                        }
                    }
                    if let Some(announce) = announced {
                        span { class: if announce.gesture.is_destructive() && !announce.undone { "announce loss" } else { "announce" }, role: "status",
                            if announce.gesture.is_destructive() && !announce.undone { Glyph { icon: Icon::Warning } }
                            span { "{t.announce(&announce)}" }
                            if announce.undone {
                                if can_redo {
                                    button { class: "link", title: t.tip_redo, onclick: move |_| { studio.write().redo(); }, "{t.redo}" }
                                }
                            } else {
                                button { class: "link", title: t.tip_undo, onclick: move |_| { studio.write().take_back(); }, "{t.undo}" }
                            }
                            IconButton { class: "link", icon: Icon::Close, label: t.close, onclick: move |_| studio.write().dismiss_announce() }
                        }
                    }
                    if saved() { span { class: "muted saved", "{t.saved_locally}" } }
                }
            }
            if tour() { Tour { studio, correction, notice, tour, lang: lang(), t } }
            if ready() && welcome() && space == Space::Write && studio.read().is_blank() {
                crate::welcome::Welcome { studio, correction, notice, tour, welcome, lang: lang(), t }
            }
            if ready() {
                div { class: "studio-main",
                    match space {
                        Space::Write => write_space(studio, t, recording, notice, preview, class.read().as_ref()),
                        Space::Settings => settings_space(studio, t),
                        Space::Publish => rsx! { PublishSpace { studio, identity, done, live, correction, publishing, t } },
                        Space::Correct => rsx! { CorrectSpace { correction, identity, done, studio, lang: lang(), t } },
                    }
                }
            }
        }
    }
}
