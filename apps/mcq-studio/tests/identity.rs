//! The teacher's key on screen: nothing to ask a first-time teacher, a way to save a key only
//! this computer has, and the passphrase only for a key locked by one.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use mcq_crypto::Identity;
use mcq_player::platform::rng;
use mcq_studio::identity::{IdentityView, Kept, OpenKey};
use mcq_studio::texts::FR;

thread_local! {
    /// What this computer keeps, whether the key is open, whether something waits for it.
    static STATE: RefCell<(Kept, bool, bool)> = const { RefCell::new((Kept::Unknown, false, false)) };
}

#[allow(non_snake_case)]
fn Harness() -> Element {
    let (kept_now, open, needed) = STATE.with(|s| s.borrow().clone());
    let identity = use_signal(|| open.then(|| Rc::new(Identity::generate(&mut rng()))));
    let kept = use_signal(|| kept_now);
    rsx! { IdentityView { identity, kept, needed, t: &FR } }
}

fn render(kept: Kept, open: bool, needed: bool) -> String {
    STATE.with(|s| *s.borrow_mut() = (kept, open, needed));
    let mut dom = VirtualDom::new(Harness);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn attr(text: &str) -> String {
    text.replace('\'', "&#39;")
}

#[test]
fn a_first_time_teacher_is_asked_nothing() {
    let html = render(Kept::Nothing, false, false);
    assert!(html.contains("<details"), "{html}");
    assert!(html.contains(&attr(FR.key_have_one)), "{html}");
    assert!(!html.contains("type=\"password\""), "{html}");
}

#[test]
fn copies_waiting_for_a_key_ask_for_its_file() {
    let html = render(Kept::Nothing, false, true);
    assert!(html.contains(&attr(FR.key_needed)), "{html}");
    assert!(html.contains(&attr(FR.load_identity)), "{html}");
}

#[test]
fn a_key_only_here_offers_to_be_saved_and_never_to_be_set_aside() {
    let html = render(Kept::Open { saved: false }, true, false);
    assert!(html.contains(&attr(FR.key_only_here)), "{html}");
    assert!(html.contains(&attr(FR.key_save)), "{html}");
    assert!(!html.contains(&attr(FR.identity_lock)), "{html}");
    let html = render(Kept::Open { saved: true }, true, false);
    assert!(html.contains(&attr(FR.identity_lock)), "{html}");
}

#[test]
fn enter_in_the_passphrase_of_a_locked_key_unlocks_it() {
    let html = render(Kept::Locked(vec![1, 2, 3]), false, false);
    assert!(html.contains(&attr(FR.identity_kept)), "{html}");
    let at = html.find("id=\"id-pass\"").expect("the field");
    let form = html[..at].rfind("<form").expect("inside a form");
    assert!(!html[form..at].contains("</form>"), "{html}");
    let end = at + html[at..].find("</form>").expect("form closes");
    assert!(html[at..end].contains("type=\"submit\""), "{html}");
}

#[test]
fn a_damaged_record_is_no_key() {
    assert_eq!(OpenKey::decode(""), None);
    assert_eq!(OpenKey::decode("here\nabc"), None);
    assert_eq!(OpenKey::decode("here\nabc\n@@"), None);
    let empty = OpenKey::decode("here\nabc\nAAAA").expect("reads");
    assert!(empty.unlock().is_none());
}
