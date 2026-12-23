//! ROLE:    the exam room: serves the paper and the player on the local network, receives every
//!          student's copy while it is written, and keeps it on disk before saying so.
//! OWNER:   owns its port, its threads and its folder; it never opens a copy itself: the caller
//!          says whether bytes are a copy of this paper (`Setup::accept`).
//! INVARIANTS: a copy is acknowledged only once it is on disk; a copy handed in is never replaced
//!             by a draft; nothing about one student is ever served to another.
//!
//! What the player asks for, all under the room's address:
//! - `GET /` and the player's files; `GET /paper.mcqpack`, the published paper;
//! - `GET /state?<token>`: what the teacher decided (`State`), and "this student is still here";
//! - `POST /draft/<token>` and `POST /copy/<token>`: a sealed copy, unfinished or handed in. The
//!   answer is the state. `<token>`, 32 hex digits drawn by the player, names one attempt.

mod address;
mod qr;
mod store;

use std::collections::BTreeMap;
use std::io::Read;
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::Instant;

use tiny_http::{Header, Method, Request, Response, Server};

pub use address::addresses;
pub use qr::qr_svg;

/// Tried in order: the first free one serves the room, so the address stays the same from one
/// exam to the next and after a restart.
pub const PORTS: std::ops::RangeInclusive<u16> = 8484..=8499;
/// A sealed copy weighs a few kilobytes; more than this is not one.
pub const MAX_COPY_BYTES: usize = 512 * 1024;
/// More attempts than this is not a class.
pub const MAX_DESKS: usize = 1000;
const WORKERS: usize = 8;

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

struct Shared {
    files: BTreeMap<String, File>,
    store: store::Store,
    accept: Accept,
    seats: Mutex<BTreeMap<String, Seat>>,
    state: Mutex<State>,
    /// Goes up with every copy received.
    revision: AtomicU64,
}

struct File {
    mime: &'static str,
    gzip: bool,
    bytes: Vec<u8>,
}

/// An open room; dropping it stops the server and frees the port. The copies stay on disk.
pub struct Room {
    server: Arc<Server>,
    shared: Arc<Shared>,
    workers: Vec<JoinHandle<()>>,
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
        let server =
            Arc::new(Server::from_listener(listener, None).map_err(|_| OpenError::NoPort)?);
        let shared = Arc::new(Shared {
            files: files(setup.player, setup.package),
            store,
            accept: setup.accept,
            seats: Mutex::new(seats),
            state: Mutex::default(),
            revision: AtomicU64::new(1),
        });
        let workers = (0..WORKERS)
            .map(|_| {
                let (server, shared) = (Arc::clone(&server), Arc::clone(&shared));
                std::thread::spawn(move || {
                    while let Ok(request) = server.recv() {
                        shared.answer(request);
                    }
                })
            })
            .collect();
        Ok(Room {
            server,
            shared,
            workers,
            port,
        })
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
        for _ in &self.workers {
            self.server.unblock();
        }
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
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
                bytes: gzip(&bytes),
            },
        );
    }
    let package = File {
        mime: "application/octet-stream",
        gzip: false,
        bytes: package,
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
    fn answer(&self, mut request: Request) {
        let url = request.url().to_string();
        let (path, query) = url.split_once('?').unwrap_or((&url, ""));
        let path = path.trim_start_matches('/');
        let reply = match request.method() {
            Method::Get if path == "state" => {
                if let Some(seat) = lock(&self.seats).get_mut(query) {
                    seat.seen = Instant::now();
                }
                text(200, &lock(&self.state).line())
            }
            Method::Get => {
                let path = if path.is_empty() { "index.html" } else { path };
                match self.files.get(path) {
                    Some(file) => serve(file),
                    None => text(404, "not found"),
                }
            }
            Method::Post => match path.split_once('/') {
                Some(("draft", token)) if is_token(token) => {
                    self.receive(token, Stage::Draft, &mut request)
                }
                Some(("copy", token)) if is_token(token) => {
                    self.receive(token, Stage::HandedIn, &mut request)
                }
                _ => text(404, "not found"),
            },
            _ => text(405, "not allowed"),
        };
        // A phone gone meanwhile is not an error of the room's.
        let _ = request.respond(reply);
    }

    /// Takes a copy: checked, written, then acknowledged with the room's state.
    fn receive(&self, token: &str, stage: Stage, request: &mut Request) -> Reply {
        let mut bytes = Vec::new();
        let limit = MAX_COPY_BYTES as u64 + 1;
        if request
            .as_reader()
            .take(limit)
            .read_to_end(&mut bytes)
            .is_err()
        {
            return text(400, "unreadable");
        }
        if bytes.len() > MAX_COPY_BYTES {
            return text(413, "too large");
        }
        if !(self.accept)(&bytes) {
            return text(422, "not a copy of this paper");
        }
        // Held while writing: the file and the seat always agree.
        let mut seats = lock(&self.seats);
        let before = seats.get(token).map(|seat| seat.stage);
        if before.is_none() && seats.len() >= MAX_DESKS {
            return text(503, "the room is full");
        }
        // A draft late on the network never undoes a copy handed in.
        if !(stage == Stage::Draft && before == Some(Stage::HandedIn)) {
            if self.store.write(token, stage, &bytes).is_err() {
                return text(507, "not written");
            }
            let seat = Seat {
                stage,
                sealed: Arc::from(bytes),
                seen: Instant::now(),
            };
            seats.insert(token.to_string(), seat);
            self.revision.fetch_add(1, Ordering::Release);
        }
        drop(seats);
        text(200, &lock(&self.state).line())
    }
}

type Reply = Response<std::io::Cursor<Vec<u8>>>;

fn header(name: &str, value: &str) -> Option<Header> {
    Header::from_bytes(name, value).ok()
}

fn text(status: u16, body: &str) -> Reply {
    with_headers(
        Response::from_data(body.as_bytes().to_vec()).with_status_code(status),
        &[
            ("Content-Type", "text/plain; charset=utf-8"),
            ("Cache-Control", "no-store"),
        ],
    )
}

fn serve(file: &File) -> Reply {
    let reply = Response::from_data(file.bytes.clone());
    // Asked again at every visit: the same address may serve another version next week.
    let mut headers = vec![("Content-Type", file.mime), ("Cache-Control", "no-store")];
    if file.gzip {
        headers.push(("Content-Encoding", "gzip"));
    }
    with_headers(reply, &headers)
}

fn with_headers(mut reply: Reply, headers: &[(&str, &str)]) -> Reply {
    for (name, value) in headers {
        if let Some(header) = header(name, value) {
            reply.add_header(header);
        }
    }
    reply
}
