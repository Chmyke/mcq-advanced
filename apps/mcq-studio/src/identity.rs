//! The teacher's key: signs what is published, and alone opens the students' copies.
//!
//! The first publication creates it without a question and this computer keeps it open, so a
//! teacher meets no key before needing one elsewhere. From then on the card says what is at stake
//! (this computer alone opens the copies) and offers one way out: save the key in a file, locked
//! by a passphrase. A saved key can be locked here too, for a computer shared by several teachers;
//! a key never saved cannot be set aside, since nothing would open its copies again.

use std::rc::Rc;

use dioxus::prelude::*;
use mcq_crypto::{Identity, KdfParams, MIN_PASSPHRASE_CHARS};
use mcq_player::b64;
use mcq_player::icon::{Glyph, Icon, IconButton};

use crate::platform;
use crate::texts::{Texts, fill};

/// The key this computer opens by itself: its file, locked as any other, and what unlocks it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenKey {
    passphrase: String,
    file: Vec<u8>,
    /// The teacher has a file of it, locked by a passphrase of theirs.
    pub saved: bool,
}

impl OpenKey {
    pub fn encode(&self) -> String {
        let saved = if self.saved { "saved" } else { "here" };
        format!("{saved}\n{}\n{}", self.passphrase, b64::encode(&self.file))
    }

    pub fn decode(text: &str) -> Option<Self> {
        let mut lines = text.split('\n');
        Some(Self {
            saved: lines.next()? == "saved",
            passphrase: lines.next()?.to_string(),
            file: b64::decode(lines.next()?)?,
        })
    }

    pub fn unlock(&self) -> Option<Identity> {
        Identity::unlock(&self.file, &self.passphrase).ok()
    }
}

/// What this computer keeps of the teacher's key.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Kept {
    #[default]
    Unknown,
    Nothing,
    /// The key's file, which asks for its passphrase.
    Locked(Vec<u8>),
    Open {
        saved: bool,
    },
}

pub async fn kept() -> Kept {
    if let Some(open) = kept_open().await {
        return Kept::Open { saved: open.saved };
    }
    let file = platform::kept_identity().await;
    match file.and_then(|text| b64::decode(&text)) {
        Some(file) => Kept::Locked(file),
        None => Kept::Nothing,
    }
}

async fn kept_open() -> Option<OpenKey> {
    let text = platform::kept_open_key().await?;
    OpenKey::decode(&text)
}

/// Opens the key this computer opens by itself, if there is one: called once at the start.
pub async fn restore(mut identity: Signal<Option<Rc<Identity>>>) {
    if let Some(teacher) = kept_open().await.and_then(|open| open.unlock())
        && identity.peek().is_none()
    {
        identity.set(Some(Rc::new(teacher)));
    }
}

/// The key to publish with: the open one, or a new one when this computer never had any. `None`
/// when a key waits for its passphrase.
pub async fn for_publishing(mut identity: Signal<Option<Rc<Identity>>>) -> Option<Rc<Identity>> {
    if let Some(teacher) = identity.peek().clone() {
        return Some(teacher);
    }
    restore(identity).await;
    if let Some(teacher) = identity.peek().clone() {
        return Some(teacher);
    }
    if kept().await != Kept::Nothing {
        return None;
    }
    let teacher = Rc::new(create().await?);
    identity.set(Some(Rc::clone(&teacher)));
    Some(teacher)
}

/// A new key, kept open here; `None` when this computer cannot keep it, since the copies of what
/// it would publish could never be opened.
async fn create() -> Option<Identity> {
    let mut rng = platform::rng();
    let teacher = Identity::generate(&mut rng);
    let mut secret = [0_u8; 32];
    mcq_crypto::rand_core::Rng::fill_bytes(&mut rng, &mut secret);
    let passphrase = mcq_player::platform::hex(&secret);
    // The passphrase is random: a costly derivation would protect nothing more.
    let file = teacher.lock(&passphrase, KdfParams::CODE, &mut rng).ok()?;
    let open = OpenKey {
        passphrase,
        file,
        saved: false,
    };
    platform::keep_open_key(open.encode())
        .await
        .then_some(teacher)
}

/// The key on screen. `needed`: something waits for it (copies to open, a paper to publish), so
/// the ways to it are unfolded.
#[component]
pub fn IdentityCard(
    identity: Signal<Option<Rc<Identity>>>,
    needed: bool,
    t: &'static Texts,
) -> Element {
    let mut state = use_signal(Kept::default);
    use_effect(move || {
        // Asked again whenever the key changes hands.
        let _ = identity.read();
        spawn(async move { state.set(kept().await) });
    });
    rsx! { IdentityView { identity, kept: state, needed, t } }
}

#[component]
pub fn IdentityView(
    identity: Signal<Option<Rc<Identity>>>,
    kept: Signal<Kept>,
    needed: bool,
    t: &'static Texts,
) -> Element {
    let unlocked = identity.read().is_some();
    let state = kept.read().clone();
    if state == Kept::Unknown {
        return rsx! {};
    }
    let locked = matches!(state, Kept::Locked(_));
    if !unlocked && !locked && !needed {
        // Nothing to ask of a first-time teacher: only the one who has a key already.
        return rsx! {
            details { class: "card key-card",
                summary { "{t.key_have_one}" }
                LoadKey { identity, kept, t }
            }
        };
    }
    rsx! {
        section { class: "card key-card",
            h2 { "{t.identity}" }
            if unlocked {
                match state {
                    Kept::Open { saved: false } => rsx! {
                        p { "{t.key_only_here}" }
                        SaveKey { identity, kept, t }
                    },
                    _ => rsx! {
                        p { class: "muted", Glyph { icon: Icon::Check } " {t.key_saved}" }
                        {set_aside(identity, kept, t)}
                    },
                }
            } else {
                p { class: "muted", if locked { "{t.identity_kept}" } else { "{t.key_needed}" } }
                LoadKey { identity, kept, t }
            }
        }
    }
}

/// Locks a saved key here: its passphrase is asked next time, or another teacher's file loaded.
fn set_aside(
    mut identity: Signal<Option<Rc<Identity>>>,
    mut state: Signal<Kept>,
    t: &'static Texts,
) -> Element {
    rsx! {
        div { class: "actions identity-actions",
            IconButton { class: "lock-key", icon: Icon::Lock, label: t.identity_lock, tip: t.identity_lock_tip, shown: true,
                onclick: move |_| async move {
                    platform::keep_open_key(String::new()).await;
                    state.set(kept().await);
                    identity.set(None);
                },
            }
        }
    }
}

/// Saves the key to a file under a passphrase of the teacher's choice; this computer goes on
/// opening it by itself.
#[component]
fn SaveKey(
    identity: Signal<Option<Rc<Identity>>>,
    kept: Signal<Kept>,
    t: &'static Texts,
) -> Element {
    let mut kept = kept;
    let mut unfolded = use_signal(|| false);
    let mut phrase = use_signal(String::new);
    let mut again = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<&'static str>);
    let visible = use_signal(|| false);
    let field = if visible() { "text" } else { "password" };
    let typed = phrase.read().trim().chars().count();
    let long_enough = typed >= MIN_PASSPHRASE_CHARS;
    // Enter in the first field, with the second still empty, only moves on to the second.
    let save = move |e: FormEvent| {
        e.prevent_default();
        async move {
            if again().is_empty() && !phrase().is_empty() {
                let _ = document::eval("document.getElementById('new-pass-2')?.focus();");
                return;
            }
            if phrase() != again() {
                error.set(Some(t.passphrases_differ));
                return;
            }
            if phrase().trim().chars().count() < MIN_PASSPHRASE_CHARS {
                error.set(Some(t.passphrase_too_short));
                return;
            }
            let Some(teacher) = identity.peek().clone() else {
                return;
            };
            busy.set(true);
            platform::next_frame().await;
            let mut rng = platform::rng();
            if let Ok(file) = teacher.lock(&phrase(), KdfParams::PASSPHRASE, &mut rng) {
                platform::download(t.identity_file, &b64::encode(&file));
                platform::keep_identity(b64::encode(&file)).await;
                if let Some(open) = kept_open().await {
                    let open = OpenKey {
                        saved: true,
                        ..open
                    };
                    platform::keep_open_key(open.encode()).await;
                }
                kept.set(Kept::Open { saved: true });
            }
            busy.set(false);
        }
    };
    if !unfolded() {
        return rsx! {
            button { onclick: move |_| unfolded.set(true), "{t.key_save}" }
        };
    }
    rsx! {
        form { class: "create", onsubmit: save,
            p { class: "muted", "{t.key_save_why}" }
            label { r#for: "new-pass", "{t.new_passphrase}" }
            div { class: "pass-row",
                input { id: "new-pass", r#type: "{field}", autocomplete: "new-password", value: "{phrase}",
                    "aria-describedby": "pass-count",
                    oninput: move |e| phrase.set(e.value()) }
                {eye(visible, t)}
            }
            p { id: "pass-count", class: if long_enough { "pass-count ok-note" } else { "pass-count muted" },
                if long_enough { Glyph { icon: Icon::Check } " " }
                {fill(t.passphrase_count, &[("n", typed.to_string()), ("min", MIN_PASSPHRASE_CHARS.to_string())])}
            }
            label { r#for: "new-pass-2", "{t.confirm_passphrase}" }
            input { id: "new-pass-2", r#type: "{field}", autocomplete: "new-password", value: "{again}",
                oninput: move |e| again.set(e.value()) }
            button { r#type: "submit", class: "primary", disabled: busy(), "{t.key_save}" }
        }
        if busy() { p { class: "muted", role: "status", "{t.working}" } }
        if let Some(message) = error() { p { class: "error", role: "alert", "{message}" } }
    }
}

/// The ways to a key made before: the one kept here under its passphrase, or a file.
#[component]
fn LoadKey(
    identity: Signal<Option<Rc<Identity>>>,
    kept: Signal<Kept>,
    t: &'static Texts,
) -> Element {
    let mut identity = identity;
    let mut kept = kept;
    let mut chosen = use_signal(|| None::<Vec<u8>>);
    let mut passphrase = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<&'static str>);
    let visible = use_signal(|| false);
    let field = if visible() { "text" } else { "password" };
    let here = match &*kept.read() {
        Kept::Locked(file) => Some(file.clone()),
        _ => None,
    };
    let locked_here = here.is_some();
    let file = use_memo(move || {
        chosen().or_else(|| match &*kept.read() {
            Kept::Locked(file) => Some(file.clone()),
            _ => None,
        })
    });
    let unlock = move |e: FormEvent| {
        e.prevent_default();
        async move {
            let Some(bytes) = file() else {
                return;
            };
            busy.set(true);
            platform::next_frame().await;
            match Identity::unlock(&bytes, &passphrase()) {
                Ok(unlocked) => {
                    platform::keep_identity(b64::encode(&bytes)).await;
                    identity.set(Some(Rc::new(unlocked)));
                    error.set(None);
                }
                Err(_) => error.set(Some(t.wrong_passphrase)),
            }
            passphrase.set(String::new());
            busy.set(false);
        }
    };
    rsx! {
        div { class: "identity-forms",
            if file().is_some() {
                form { class: "unlock", onsubmit: unlock,
                    label { r#for: "id-pass", "{t.passphrase}" }
                    div { class: "pass-row",
                        input { id: "id-pass", r#type: "{field}", autocomplete: "current-password", value: "{passphrase}",
                            oninput: move |e| passphrase.set(e.value()) }
                        {eye(visible, t)}
                    }
                    button { r#type: "submit", class: "primary", disabled: busy(), "{t.unlock}" }
                }
            }
            div { class: "actions",
                label { class: "file",
                    if locked_here { "{t.key_load_other}" } else { "{t.load_identity}" }
                    input { r#type: "file", accept: ".mcqid", class: "sr-only",
                        onchange: move |e: FormEvent| async move {
                            if let Some(file) = e.files().into_iter().next()
                                && let Ok(bytes) = file.read_bytes().await
                            {
                                chosen.set(Some(bytes.to_vec()));
                            }
                        },
                    }
                }
                if locked_here {
                    button { r#type: "button", class: "link",
                        onclick: move |_| async move {
                            if platform::confirm(t.key_confirm_forget).await {
                                platform::forget_identity().await;
                                chosen.set(None);
                                kept.set(Kept::Nothing);
                            }
                        },
                        "{t.identity_forget}"
                    }
                }
            }
        }
        if busy() { p { class: "muted", role: "status", "{t.working}" } }
        if let Some(message) = error() { p { class: "error", role: "alert", "{message}" } }
    }
}

/// The eye that shows or hides the passphrases as typed.
fn eye(mut visible: Signal<bool>, t: &'static Texts) -> Element {
    let label = if visible() {
        t.hide_passphrase
    } else {
        t.show_passphrase
    };
    rsx! {
        IconButton { r#type: "button", class: "eye", icon: Icon::Eye, label, shown: true,
            aria_pressed: if visible() { "true" } else { "false" },
            onclick: move |_| visible.toggle() }
    }
}
