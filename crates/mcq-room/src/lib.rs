//! ROLE:    the exam room: serves the paper and the player on the local network, receives every
//!          student's copy while it is written, and keeps it on disk before saying so.
//! OWNER:   owns its port, its threads and its folder; it never opens a copy itself: the caller
//!          says whether bytes are a copy of this paper (`Setup::accept`).
//! INVARIANTS: a copy is acknowledged only once it is on disk; a copy handed in is never replaced
//!             by a draft nor by another copy; nothing about one student is ever served to
//!             another; once closed, nothing more is acknowledged.
//!
//! What the player asks for, all under the room's address:
//! - `GET /` and the player's files; `GET /paper.mcqpack`, the published paper;
//! - `GET /state?<token>`: what the teacher decided (`State`), and "this student is still here";
//! - `POST /draft/<token>` and `POST /copy/<token>`: a sealed copy, unfinished or handed in. The
//!   answer is the state. `<token>`, 32 hex digits drawn by the player, names one attempt.

mod address;
mod http;
mod qr;
mod store;

use std::collections::BTreeMap;
use std::net::{IpAddr, TcpListener};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use http::{Reply, Request, Server};

pub use address::addresses;
pub use qr::qr_svg;

/// Tried in order: the first free one serves the room, so the address stays the same from one
/// exam to the next and after a restart.
pub const PORTS: std::ops::RangeInclusive<u16> = 8484..=8499;
/// A sealed copy weighs a few kilobytes; more than this is not one.
pub const MAX_COPY_BYTES: usize = 512 * 1024;
/// More attempts than this is not a class.
pub const MAX_DESKS: usize = 1000;
/// One device cannot take every seat; a whole year group behind one address still fits.
pub const MAX_DESKS_PER_ADDRESS: usize = 200;

/// One file of the player, by its path from the page.
#[derive(Debug, Clone)]
pub struct Asset {
    pub path: String,
    pub bytes: std::borrow::Cow<'static, [u8]>,
}

/// Says whether sealed bytes are a copy of this room's paper.
pub type Accept = Box<dyn Fn(&[u8]) -> bool + Send + Sync>;

pub struct Setup {
    /// The player's web build, `index.html` included.
    pub player: Vec<Asset>,
    pub package: Vec<u8>,
    /// Where copies are written; the copies already there come back into the room.
    pub folder: PathBuf,
    pub accept: Accept,
    pub reach: Reach,
}

/// Who can enter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// Every device of the networks this computer is on.
    Network,
    /// This computer alone: for tests, which then never make the system's firewall ask.
    ThisComputer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Still writing: what the student has answered so far.
    Draft,
    HandedIn,
}

/// One student's attempt, as last received.
#[derive(Debug, Clone)]
pub struct Desk {
    pub token: String,
    pub stage: Stage,
    pub sealed: Arc<[u8]>,
    /// Seconds since the student's page was last heard of.
    pub silent_seconds: u64,
}

/// What the teacher decided, as the player reads it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Open,
    /// The exam is over: pages still writing hand in.
    Over,
    /// The correction may be read, with the package's end code.
    Correction(String),
}

impl State {
    fn line(&self) -> String {
        match self {
            State::Open => "open".to_string(),
            State::Over => "over".to_string(),
            State::Correction(code) => format!("correction {code}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    /// No free port in `PORTS`.
    NoPort,
    /// The folder of the copies cannot be written.
    Folder(String),
    /// This build carries no player to serve.
    NoPlayer,
}

struct Seat {
    stage: Stage,
    sealed: Arc<[u8]>,
    seen: Instant,
}

#[derive(Default)]
struct Seats {
    by_token: BTreeMap<String, Seat>,
    /// Seats taken since the room opened, by address.
    taken: BTreeMap<IpAddr, usize>,
    closed: bool,
}

struct Shared {
    files: BTreeMap<String, File>,
    store: store::Store,
    accept: Accept,
    seats: Mutex<Seats>,
    state: Mutex<State>,
    /// Goes up with every copy received.
    revision: AtomicU64,
}

struct File {
    mime: &'static str,
    gzip: bool,
    bytes: Arc<[u8]>,
}

/// An open room; dropping it stops the server and frees the port. The copies stay on disk.
pub struct Room {
    server: Server,
    shared: Arc<Shared>,
    port: u16,
}

impl Room {
    pub fn open(setup: Setup) -> Result<Room, OpenError> {
        if !setup.player.iter().any(|a| a.path == "index.html") {
            return Err(OpenError::NoPlayer);
        }
        let store =
            store::Store::open(setup.folder).map_err(|e| OpenError::Folder(e.to_string()))?;
        let mut seats = BTreeMap::new();
        for (token, stage, bytes) in store.load() {
            if (setup.accept)(&bytes) {
                seats.insert(
                    token,
                    Seat {
                        stage,
                        sealed: Arc::from(bytes),
                        seen: Instant::now(),
                    },
                );
            }
        }
        // WHY every interface: the teacher's computer may be on Wi-Fi and on a cable at once.
        let interface = match setup.reach {
            Reach::Network => "0.0.0.0",
            Reach::ThisComputer => "127.0.0.1",
        };
        let listener = PORTS
            .clone()
            .find_map(|port| TcpListener::bind((interface, port)).ok())
            .ok_or(OpenError::NoPort)?;
        let port = listener.local_addr().map_err(|_| OpenError::NoPort)?.port();
        let shared = Arc::new(Shared {
            files: files(setup.player, setup.package),
            store,
            accept: setup.accept,
            seats: Mutex::new(Seats {
                by_token: seats,
                ..Seats::default()
            }),
            state: Mutex::default(),
            revision: AtomicU64::new(1),
        });
        let answering = Arc::clone(&shared);
        let server = Server::start(listener, MAX_COPY_BYTES, move |request| {
            answering.answer(request)
        })
        .map_err(|_| OpenError::NoPort)?;
        Ok(Room {
            server,
            shared,
            port,
        })
    }

    /// Closes for good: the port is free and no copy is acknowledged any more, so what `desks`
    /// says from now on is everything the room will ever have received.
    pub fn close(&self) {
        lock(&self.shared.seats).closed = true;
        self.server.stop();
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn folder(&self) -> &std::path::Path {
        self.shared.store.folder()
    }

    /// Changes whenever a copy came in, so the caller opens copies only when there is news.
    pub fn revision(&self) -> u64 {
        self.shared.revision.load(Ordering::Acquire)
    }

    /// Every attempt received, by token.
    pub fn desks(&self) -> Vec<Desk> {
        lock(&self.shared.seats)
            .by_token
            .iter()
            .map(|(token, seat)| Desk {
                token: token.clone(),
                stage: seat.stage,
                sealed: Arc::clone(&seat.sealed),
                silent_seconds: seat.seen.elapsed().as_secs(),
            })
            .collect()
    }

    pub fn state(&self) -> State {
        lock(&self.shared.state).clone()
    }

    pub fn set_state(&self, state: State) {
        *lock(&self.shared.state) = state;
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        self.close();
    }
}

/// A worker that panicked while holding the lock left whole values behind: go on with them.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the room serves, ready to send: the page marked as a room's, text and program compressed.
fn files(player: Vec<Asset>, package: Vec<u8>) -> BTreeMap<String, File> {
    let mut files = BTreeMap::new();
    for asset in player {
        let mut bytes = asset.bytes.into_owned();
        if asset.path == "index.html" {
            // The player looks for this mark: without it, it is the public web player.
            let page = String::from_utf8_lossy(&bytes);
            bytes = page
                .replacen(
                    "<head>",
                    "<head>\n  <meta name=\"mcq-room\" content=\"1\">",
                    1,
                )
                .into_bytes();
        }
        let mime = mime(&asset.path);
        files.insert(
            asset.path,
            File {
                mime,
                gzip: true,
                bytes: Arc::from(gzip(&bytes)),
            },
        );
    }
    let package = File {
        mime: "application/octet-stream",
        gzip: false,
        bytes: Arc::from(package),
    };
    files.insert("paper.mcqpack".to_string(), package);
    files
}

fn gzip(bytes: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    // Writing to memory cannot fail.
    let _ = encoder.write_all(bytes);
    encoder.finish().unwrap_or_default()
}

fn mime(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or_default() {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript",
        // Browsers compile the program while it downloads only under this type.
        "wasm" => "application/wasm",
        "css" => "text/css",
        "svg" => "image/svg+xml",
        _ => "text/plain; charset=utf-8",
    }
}

/// The name of one attempt: 32 hex digits, so it is safe as a file name.
fn is_token(text: &str) -> bool {
    text.len() == 32 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

impl Shared {
    fn answer(&self, request: &Request) -> Reply {
        let path = request.path.as_str();
        match request.method.as_str() {
            "GET" if path == "state" => {
                if let Some(seat) = lock(&self.seats).by_token.get_mut(&request.query) {
                    seat.seen = Instant::now();
                }
                self.say_state()
            }
            "GET" => {
                let path = if path.is_empty() { "index.html" } else { path };
                match self.files.get(path) {
                    Some(file) => serve(file),
                    None => Reply::text(404, "not found"),
                }
            }
            "POST" => match path.split_once('/') {
                Some(("draft", token)) if is_token(token) => {
                    self.receive(token, Stage::Draft, request)
                }
                Some(("copy", token)) if is_token(token) => {
                    self.receive(token, Stage::HandedIn, request)
                }
                _ => Reply::text(404, "not found"),
            },
            _ => Reply::text(405, "not allowed"),
        }
    }

    fn say_state(&self) -> Reply {
        Reply::text(200, &lock(&self.state).line())
    }

    /// Takes a copy: checked, written, then acknowledged with the room's state.
    fn receive(&self, token: &str, stage: Stage, request: &Request) -> Reply {
        let bytes = request.body.as_slice();
        if !(self.accept)(bytes) {
            return Reply::text(422, "not a copy of this paper");
        }
        // Held while writing: the file and the seat always agree.
        let mut guard = lock(&self.seats);
        let seats = &mut *guard;
        if seats.closed {
            return Reply::text(503, "the room is closed");
        }
        match seats.by_token.get(token).map(|seat| seat.stage) {
            // The first copy handed in is the one: a draft late on the network, a page reloaded
            // or a second try after the correction changes nothing.
            Some(Stage::HandedIn) => {
                drop(guard);
                return self.say_state();
            }
            Some(Stage::Draft) => {}
            None => {
                let from_there = seats.taken.get(&request.from).copied().unwrap_or(0);
                if seats.by_token.len() >= MAX_DESKS || from_there >= MAX_DESKS_PER_ADDRESS {
                    return Reply::text(503, "the room is full");
                }
            }
        }
        if self.store.write(token, stage, bytes).is_err() {
            return Reply::text(507, "not written");
        }
        let seat = Seat {
            stage,
            sealed: Arc::from(bytes),
            seen: Instant::now(),
        };
        if seats.by_token.insert(token.to_string(), seat).is_none() {
            *seats.taken.entry(request.from).or_default() += 1;
        }
        self.revision.fetch_add(1, Ordering::Release);
        drop(guard);
        self.say_state()
    }
}

fn serve(file: &File) -> Reply {
    // Asked again at every visit: the same address may serve another version next week.
    let mut headers = vec![("Content-Type", file.mime), ("Cache-Control", "no-store")];
    if file.gzip {
        headers.push(("Content-Encoding", "gzip"));
    }
    Reply {
        status: 200,
        headers,
        body: Arc::clone(&file.bytes),
    }
}
