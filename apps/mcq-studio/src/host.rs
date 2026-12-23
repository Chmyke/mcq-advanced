//! The exam room behind the screen (`crate::room`): opens it for a published package, follows the
//! students' copies, and hands them to the correction. Only the installed program can open a room;
//! in a browser `Host` has no value, and `open` says so.

/// Why no room opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    /// A browser cannot serve anything: the installed program can.
    InBrowser,
    /// This build carries no player to serve.
    NoPlayer,
    /// Every port the room tries is taken.
    NoPort,
    /// The folder of the copies cannot be written.
    Folder(String),
    /// The package is damaged, or another teacher's.
    Package,
}

/// One student as the teacher follows them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub handed_in: bool,
    pub answered: usize,
    /// Nothing heard from this student's page for a while: closed, asleep or off the network.
    pub silent: bool,
}

/// What a visit to the room brought: every student, and the copies the correction lacks.
#[derive(Debug, Default)]
pub struct Visit {
    pub rows: Vec<Row>,
    /// Each copy once, as last received.
    pub copies: Vec<Collected>,
}

/// A copy the room gives to the correction.
#[derive(Debug, Clone)]
pub struct Collected {
    /// The attempt it belongs to: a later version of the same one replaces it.
    pub desk: String,
    pub file_name: String,
    pub sealed: Vec<u8>,
}

/// What the teacher decided about the room.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Step {
    #[default]
    Open,
    /// Ended: pages still open hand in, and the answers of the others are collected as they are.
    Over,
    /// The students' pages show the correction.
    Correction,
}

/// True where a room can be opened.
pub const CAN_HOST: bool = cfg!(all(not(target_arch = "wasm32"), feature = "desktop"));

#[cfg(not(target_arch = "wasm32"))]
pub use native::{Host, qr_svg};
#[cfg(target_arch = "wasm32")]
pub use web::{Host, qr_svg};

#[cfg(target_arch = "wasm32")]
mod web {
    use super::{OpenError, Step, Visit};
    use mcq_crypto::Identity;

    pub enum Host {}

    impl Host {
        pub fn open(_: &[u8], _: &Identity, _: &str) -> Result<Host, OpenError> {
            Err(OpenError::InBrowser)
        }
        pub fn visit(&self) -> Visit {
            match *self {}
        }
        pub fn close(&self) -> Visit {
            match *self {}
        }
        pub fn collecting(&self) -> bool {
            match *self {}
        }
        pub fn step(&self) -> Step {
            match *self {}
        }
        pub fn end(&self) {
            match *self {}
        }
        pub fn show_correction(&self) {
            match *self {}
        }
        pub fn has_correction(&self) -> bool {
            match *self {}
        }
        pub fn links(&self) -> Vec<String> {
            match *self {}
        }
        pub fn folder(&self) -> String {
            match *self {}
        }
        pub fn paper_id(&self) -> [u8; 16] {
            match *self {}
        }
    }

    pub fn qr_svg(_: &str) -> String {
        String::new()
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::borrow::Cow;
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use mcq_crypto::{CodeRole, Identity, Recovered};
    use mcq_model::Submission;
    use mcq_room::{Asset, Reach, Room, Setup, Stage, State};

    use super::{Collected, OpenError, Row, Step, Visit};

    /// The player's page asks for news every few seconds: silent this long, it is gone.
    const SILENT_SECONDS: u64 = 20;
    /// Time left to the pages still open to hand in by themselves once the exam is over. The
    /// answers of the others are collected after it; a copy that comes later still replaces them.
    pub(super) const GRACE: Duration = Duration::from_secs(12);

    static PLAYER: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/player_files.rs"));

    struct Opened {
        sealed: Arc<[u8]>,
        copy: Submission,
        /// Given to the correction as it is now.
        collected: bool,
    }

    pub struct Host {
        room: Room,
        identity: Identity,
        end_code: Option<String>,
        paper_id: [u8; 16],
        reach: Reach,
        opened: RefCell<BTreeMap<String, Opened>>,
        over_since: Cell<Option<Instant>>,
        closed: Cell<bool>,
    }

    impl Host {
        /// Opens the room of a published package, or opens it again: its folder is found from the
        /// package, with the copies already received.
        pub fn open(package: &[u8], identity: &Identity, title: &str) -> Result<Host, OpenError> {
            let player = PLAYER
                .iter()
                .map(|(path, bytes)| Asset {
                    path: path.to_string(),
                    bytes: Cow::Borrowed(*bytes),
                })
                .collect();
            // Driven by a test, the program keeps to itself: no network, no teacher's folder.
            let (base, reach) = match std::env::var_os("MCQ_ROOM_TEST_FOLDER") {
                Some(folder) => (PathBuf::from(folder), Reach::ThisComputer),
                None => {
                    let documents = dirs::document_dir()
                        .or_else(dirs::home_dir)
                        .unwrap_or_else(|| PathBuf::from("."));
                    (documents.join("MCQ Advanced"), Reach::Network)
                }
            };
            Self::open_in(package, identity, title, &base, player, reach)
        }

        pub fn open_in(
            package: &[u8],
            identity: &Identity,
            title: &str,
            base: &Path,
            player: Vec<Asset>,
            reach: Reach,
        ) -> Result<Host, OpenError> {
            let header = mcq_crypto::inspect(package).map_err(|_| OpenError::Package)?;
            let end_code = match mcq_crypto::recover_code(package, identity, CodeRole::End) {
                Ok(Recovered::Code(code)) => Some(code),
                _ => None,
            };
            let paper_id = header.paper_id;
            let folder = base.join(folder_name(title, paper_id));
            let reader = identity.clone();
            let room = Room::open(Setup {
                player,
                package: package.to_vec(),
                folder: folder.clone(),
                reach,
                accept: Box::new(move |bytes| {
                    mcq_crypto::open_result(bytes, &reader)
                        .is_ok_and(|(copy, _)| copy.paper_id == paper_id)
                }),
            })
            .map_err(|e| match e {
                mcq_room::OpenError::NoPort => OpenError::NoPort,
                mcq_room::OpenError::NoPlayer => OpenError::NoPlayer,
                mcq_room::OpenError::Folder(why) => OpenError::Folder(why),
            })?;
            // The paper beside its copies: the folder alone is enough to correct them.
            let _ = std::fs::write(folder.join("paper.mcqpack"), package);
            Ok(Host {
                room,
                identity: identity.clone(),
                end_code,
                paper_id,
                reach,
                opened: RefCell::default(),
                over_since: Cell::new(None),
                closed: Cell::new(false),
            })
        }

        /// Reads what came in since the last visit.
        pub fn visit(&self) -> Visit {
            let mut opened = self.opened.borrow_mut();
            let collect_drafts =
                self.closed.get() || (self.over_since.get().is_some() && !self.collecting());
            let mut visit = Visit::default();
            for desk in self.room.desks() {
                let known = opened
                    .get(&desk.token)
                    .is_some_and(|o| Arc::ptr_eq(&o.sealed, &desk.sealed));
                if !known {
                    // The room took it, so it opens; skipped rather than trusted if it does not.
                    let Ok((copy, _)) = mcq_crypto::open_result(&desk.sealed, &self.identity)
                    else {
                        continue;
                    };
                    let entry = Opened {
                        sealed: Arc::clone(&desk.sealed),
                        copy,
                        collected: false,
                    };
                    opened.insert(desk.token.clone(), entry);
                }
                let Some(entry) = opened.get_mut(&desk.token) else {
                    continue;
                };
                let handed_in = desk.stage == Stage::HandedIn;
                visit.rows.push(Row {
                    name: entry.copy.student_name.clone(),
                    handed_in,
                    answered: answered(&entry.copy),
                    silent: !handed_in && desk.silent_seconds > SILENT_SECONDS,
                });
                if !entry.collected && (handed_in || collect_drafts) {
                    entry.collected = true;
                    visit.copies.push(Collected {
                        desk: desk.token,
                        file_name: format!("{}.mcqres", entry.copy.student_name),
                        sealed: entry.sealed.to_vec(),
                    });
                }
            }
            visit
                .rows
                .sort_by_key(|row| (row.handed_in, row.name.to_lowercase()));
            visit
        }

        /// Closes the room for good and gives what the correction still lacks: every copy
        /// acknowledged to a student, unfinished ones included.
        pub fn close(&self) -> Visit {
            self.room.close();
            self.closed.set(true);
            self.visit()
        }

        /// The exam is over and the pages still open are handing in by themselves.
        pub fn collecting(&self) -> bool {
            self.over_since
                .get()
                .is_some_and(|since| since.elapsed() < GRACE)
        }

        pub fn step(&self) -> Step {
            match self.room.state() {
                State::Open => Step::Open,
                State::Over => Step::Over,
                State::Correction(_) => Step::Correction,
            }
        }

        pub fn end(&self) {
            self.room.set_state(State::Over);
            self.over_since.set(Some(Instant::now()));
        }

        pub fn show_correction(&self) {
            if let Some(code) = &self.end_code {
                self.room.set_state(State::Correction(code.clone()));
            }
        }

        /// False for a practice paper: each student already reads the correction when done.
        pub fn has_correction(&self) -> bool {
            self.end_code.is_some()
        }

        /// The addresses to give the class, likeliest first; empty without a network.
        pub fn links(&self) -> Vec<String> {
            if self.reach == Reach::ThisComputer {
                return vec![format!("http://127.0.0.1:{}", self.room.port())];
            }
            mcq_room::addresses()
                .into_iter()
                .map(|ip| format!("http://{ip}:{}", self.room.port()))
                .collect()
        }

        pub fn folder(&self) -> String {
            self.room.folder().display().to_string()
        }

        pub fn paper_id(&self) -> [u8; 16] {
            self.paper_id
        }
    }

    pub fn qr_svg(text: &str) -> String {
        mcq_room::qr_svg(text).unwrap_or_default()
    }

    fn answered(copy: &Submission) -> usize {
        copy.answers
            .iter()
            .filter(|a| !a.selected.is_empty())
            .count()
    }

    /// A folder any system takes: the title without the characters some refuse, and the paper's
    /// first digits, so two publications of one paper never share their copies.
    fn folder_name(title: &str, paper_id: [u8; 16]) -> String {
        let kept: String = title
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || " -_'".contains(c) {
                    c
                } else {
                    ' '
                }
            })
            .take(60)
            .collect();
        let words: Vec<&str> = kept.split_whitespace().collect();
        let id = mcq_player::platform::hex(&paper_id[..3]);
        format!("{} {id}", words.join(" ")).trim().to_string()
    }

    #[cfg(test)]
    mod tests {
        use super::folder_name;

        #[test]
        fn a_folder_is_named_after_its_paper() {
            let id = [0xab; 16];
            assert_eq!(folder_name("Suites : 1re / 2", id), "Suites 1re 2 ababab");
            assert_eq!(folder_name("???", id), "ababab");
        }
    }
}
