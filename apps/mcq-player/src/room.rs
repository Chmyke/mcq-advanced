//! The exam room, seen by the student's page: when the teacher's Studio serves the player on the
//! school's network (`mcq-room`), the paper opens by itself, the copy is sent while it is written
//! and handed in without any file, and the teacher's decisions (over, correction) come back.
//!
//! The page keeps the network part, so it goes on by itself: only the newest copy waits, sent
//! again until the room says it is written. Copies are sealed before they reach the page.

use std::cell::RefCell;
use std::collections::BTreeMap;

use dioxus::prelude::*;
use mcq_engine::Session;

use crate::{b64, platform};

/// Where the room serves the paper.
pub const PAPER: &str = "paper.mcqpack";
/// The clock and the log of a copy reach the teacher at least this often, answers at once.
const REFRESH_SECONDS: u32 = 30;

/// Receives `[token, "draft" | "copy", base 64]`; sends `none` outside a room, then a message per
/// change: `sent draft`, `sent copy`, `offline`, `refused`, `open`, `over`, `correction <code>`.
const SCRIPT: &str = r#"
if (!document.querySelector('meta[name=mcq-room]')) { dioxus.send('none'); return; }
dioxus.send('room');
const base = new URL('.', location.href).href;
let token = '', next = null, state = '', wake = () => {}, failures = 0;
const bytes = (b) => Uint8Array.from(atob(b), (c) => c.charCodeAt(0));
const ask = async (path, options = {}) => {
  const stop = new AbortController();
  const timer = setTimeout(() => stop.abort(), 8000);
  try {
    const reply = await fetch(base + path, { ...options, cache: 'no-store', signal: stop.signal });
    return { status: reply.status, text: await reply.text() };
  } finally { clearTimeout(timer); }
};
(async () => {
  while (true) {
    const [t, kind, data] = await dioxus.recv();
    token = t;
    next = { kind, data };
    wake();
  }
})();
// Leaving with something unsent: one last try, which outlives the page.
window.addEventListener('pagehide', () => {
  if (next) navigator.sendBeacon(base + next.kind + '/' + token, new Blob([bytes(next.data)]));
});
while (true) {
  const sent = next;
  let pause = 4000;
  try {
    const reply = sent
      ? await ask(sent.kind + '/' + token, { method: 'POST', body: bytes(sent.data) })
      : await ask('state?' + token);
    if (sent && reply.status === 422) {
      if (next === sent) next = null;
      dioxus.send('refused');
    } else if (reply.status !== 200) {
      throw new Error(reply.status);
    } else {
      failures = 0;
      if (sent) {
        if (next === sent) next = null;
        dioxus.send('sent ' + sent.kind);
      } else dioxus.send('online');
      if (reply.text !== state) { state = reply.text; dioxus.send(state); }
    }
  } catch (e) {
    failures += 1;
    pause = 1500;
    // Said again at each try: a copy handed in meanwhile must not look on its way.
    if (failures >= 2) dioxus.send('offline');
  }
  // A copy handed in goes at once; answers a few seconds apart are one message.
  if (next && next !== sent && next.kind === 'copy') continue;
  await new Promise((r) => {
    const timer = setTimeout(r, next && next !== sent ? 1500 : pause);
    wake = () => { if (next && next.kind === 'copy') { clearTimeout(timer); r(); } };
  });
}
"#;

/// Where the student's copy stands, as the room last said it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Delivery {
    #[default]
    Sending,
    /// Written on the teacher's computer.
    Received,
    /// The room does not answer; the page keeps trying.
    Offline,
    /// The room says this is no copy of its paper: only the file is left.
    Refused,
}

/// What the room says to the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum News {
    Sent { handed_in: bool },
    Online,
    Offline,
    Refused,
    Open,
    Over,
    Correction(String),
}

impl News {
    pub fn read(message: &str) -> Option<News> {
        Some(match message {
            "sent draft" => News::Sent { handed_in: false },
            "sent copy" => News::Sent { handed_in: true },
            "online" => News::Online,
            "offline" => News::Offline,
            "refused" => News::Refused,
            "open" => News::Open,
            "over" => News::Over,
            other => News::Correction(other.strip_prefix("correction ")?.to_string()),
        })
    }
}

/// The page's line to the room; `None` outside one.
#[derive(Clone, Copy)]
pub struct Room {
    line: document::Eval,
}

impl Room {
    pub async fn join() -> Option<Room> {
        let mut line = document::eval(SCRIPT);
        (line.recv::<String>().await.ok()? == "room").then_some(Room { line })
    }

    /// The room's next message; `None` once the page's side is gone.
    pub async fn news(&mut self) -> Option<News> {
        loop {
            let message = self.line.recv::<String>().await.ok()?;
            if let Some(news) = News::read(&message) {
                return Some(news);
            }
        }
    }

    pub fn send(&self, token: &str, handed_in: bool, sealed: &[u8]) {
        let kind = if handed_in { "copy" } else { "draft" };
        let _ = self.line.send((token, kind, b64::encode(sealed)));
    }
}

thread_local! {
    /// Attempts' names on a device that keeps nothing (a private window, a locked down browser):
    /// without it every message would come from a new student.
    static UNKEPT: RefCell<BTreeMap<String, String>> = const { RefCell::new(BTreeMap::new()) };
}

/// The copy saved under `save_key` was erased: a new one is another attempt.
pub fn forget_token(save_key: &str) {
    UNKEPT.with_borrow_mut(|kept| kept.remove(save_key));
}

/// The name of this device's attempt in the room, drawn once and kept with the copy, so a page
/// reloaded goes on as the same attempt.
pub async fn token(save_key: &str) -> String {
    let key = format!("{save_key}{}", platform::TOKEN_SUFFIX);
    if let Some(token) = platform::storage_get(&key).await {
        return token;
    }
    if let Some(token) = UNKEPT.with_borrow(|kept| kept.get(save_key).cloned()) {
        return token;
    }
    let mut bytes = [0_u8; 16];
    mcq_crypto::rand_core::Rng::fill_bytes(&mut platform::rng(), &mut bytes);
    let token = platform::hex(&bytes);
    platform::storage_set(&key, &token);
    if platform::storage_get(&key).await.is_none() {
        // The first name drawn stays, should two messages have asked at once.
        return UNKEPT
            .with_borrow_mut(|kept| kept.entry(save_key.to_string()).or_insert(token).clone());
    }
    token
}

/// What a draft says: when it changes, the teacher's copy is out of date.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Mark {
    log: usize,
    reported: usize,
    clock: u32,
}

impl Mark {
    pub fn of(session: &Session) -> Mark {
        Mark {
            log: session.log.len(),
            reported: session.reported_count(),
            clock: session.elapsed_seconds / REFRESH_SECONDS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rooms_messages_read_back() {
        assert_eq!(
            News::read("sent copy"),
            Some(News::Sent { handed_in: true })
        );
        assert_eq!(
            News::read("correction AB-CD"),
            Some(News::Correction("AB-CD".to_string()))
        );
        assert_eq!(News::read("something new"), None);
    }

    #[test]
    fn a_draft_is_sent_again_when_an_answer_changes_or_time_goes_by() {
        let mut session = Session::default();
        let first = Mark::of(&session);
        session.elapsed_seconds = 12;
        assert_eq!(Mark::of(&session), first);
        session.elapsed_seconds = 31;
        assert_ne!(Mark::of(&session), first);
        session.elapsed_seconds = 12;
        session.focus_lost();
        assert_ne!(Mark::of(&session), first);
    }
}
