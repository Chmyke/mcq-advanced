//! ROLE:    the little of HTTP/1.1 a room needs: short requests, whole replies, one per connection.
//! OWNER:   owns the listening port and a thread per connection; knows nothing of copies.
//! INVARIANTS: nothing a device sends holds the room for long: every request has a deadline, a
//!             size limit checked before its body is read, and a share of the connections.
//!
//! WHY not a library: the small thread-based servers have no time limits, and thirty phones on a
//! failing Wi-Fi leave connections half open. An asynchronous one is a hundred crates for this.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{IpAddr, Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::lock;

const MAX_HEAD_BYTES: usize = 16 * 1024;
/// A whole request arrives within this.
const RECEIVE: Duration = Duration::from_secs(20);
/// A whole reply leaves within this: the program is a few megabytes on a crowded Wi-Fi.
const SEND: Duration = Duration::from_secs(120);
/// A device that takes nothing for this long is gone.
const STALLED: Duration = Duration::from_secs(15);
const MAX_CONNECTIONS: usize = 512;
/// Above a whole class seen as one address by its network, below what would shut others out.
const MAX_PER_ADDRESS: usize = 256;
/// How often the port is looked at. Polled so that closing the room never waits for a visitor.
const POLL: Duration = Duration::from_millis(15);

pub(crate) struct Request {
    pub method: String,
    /// Without its leading slash.
    pub path: String,
    pub query: String,
    pub body: Vec<u8>,
    pub from: IpAddr,
}

pub(crate) struct Reply {
    pub status: u16,
    pub headers: Vec<(&'static str, &'static str)>,
    pub body: Arc<[u8]>,
}

impl Reply {
    pub(crate) fn text(status: u16, body: &str) -> Reply {
        Reply {
            status,
            headers: vec![
                ("Content-Type", "text/plain; charset=utf-8"),
                ("Cache-Control", "no-store"),
            ],
            body: Arc::from(body.as_bytes()),
        }
    }
}

type Connections = Arc<Mutex<BTreeMap<IpAddr, usize>>>;

pub(crate) struct Server {
    stopping: Arc<AtomicBool>,
    accepting: Mutex<Option<JoinHandle<()>>>,
}

impl Server {
    pub(crate) fn start(
        listener: TcpListener,
        max_body: usize,
        answer: impl Fn(&Request) -> Reply + Send + Sync + 'static,
    ) -> std::io::Result<Server> {
        listener.set_nonblocking(true)?;
        let stopping = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&stopping);
        let answer = Arc::new(answer);
        let accepting = std::thread::Builder::new().spawn(move || {
            let connections = Connections::default();
            while !stop.load(Ordering::Acquire) {
                let Ok((stream, peer)) = listener.accept() else {
                    std::thread::sleep(POLL);
                    continue;
                };
                // Over its share: closed at once, the page tries again.
                let Some(place) = Place::take(&connections, peer.ip()) else {
                    continue;
                };
                let answer = Arc::clone(&answer);
                // No thread left is a connection lost, never the room.
                let _ = std::thread::Builder::new().spawn(move || {
                    let _ = converse(stream, place.address, max_body, &*answer);
                });
            }
        })?;
        Ok(Server {
            stopping,
            accepting: Mutex::new(Some(accepting)),
        })
    }

    /// Frees the port before returning.
    pub(crate) fn stop(&self) {
        self.stopping.store(true, Ordering::Release);
        if let Some(thread) = lock(&self.accepting).take() {
            let _ = thread.join();
        }
    }
}

/// One of the connections allowed, given back when dropped.
struct Place {
    connections: Connections,
    address: IpAddr,
}

impl Place {
    fn take(connections: &Connections, address: IpAddr) -> Option<Place> {
        let mut open = lock(connections);
        if open.values().sum::<usize>() >= MAX_CONNECTIONS
            || open.get(&address).is_some_and(|n| *n >= MAX_PER_ADDRESS)
        {
            return None;
        }
        *open.entry(address).or_default() += 1;
        Some(Place {
            connections: Arc::clone(connections),
            address,
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut open = lock(&self.connections);
        if let Some(n) = open.get_mut(&self.address) {
            *n -= 1;
            if *n == 0 {
                open.remove(&self.address);
            }
        }
    }
}

fn converse(
    mut stream: TcpStream,
    from: IpAddr,
    max_body: usize,
    answer: &dyn Fn(&Request) -> Reply,
) -> std::io::Result<()> {
    // Windows hands the listener's mode down to the connection.
    stream.set_nonblocking(false)?;
    stream.set_write_timeout(Some(STALLED))?;
    let (reply, refused) = match receive(&mut stream, from, max_body)? {
        Ok(request) => (answer(&request), false),
        Err(refusal) => (refusal, true),
    };
    send(&mut stream, &reply)?;
    stream.shutdown(Shutdown::Write)?;
    if refused {
        // Closing on unread bytes would cut the answer: a little is let through first.
        let until = Instant::now() + Duration::from_secs(1);
        let mut rest = [0_u8; 8192];
        while read_before(&mut stream, &mut rest, until)? > 0 {}
    }
    Ok(())
}

/// Reads what is there, or fails once `until` has passed.
fn read_before(stream: &mut TcpStream, into: &mut [u8], until: Instant) -> std::io::Result<usize> {
    let left = until.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(std::io::ErrorKind::TimedOut.into());
    }
    stream.set_read_timeout(Some(left))?;
    stream.read(into)
}

/// The request, or the reply that refuses it; an error when the device is gone.
fn receive(
    stream: &mut TcpStream,
    from: IpAddr,
    max_body: usize,
) -> std::io::Result<Result<Request, Reply>> {
    let until = Instant::now() + RECEIVE;
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 8192];
    let head_end = loop {
        if let Some(at) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
        if bytes.len() > MAX_HEAD_BYTES {
            return Ok(Err(Reply::text(431, "too large")));
        }
        let n = read_before(stream, &mut chunk, until)?;
        if n == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        bytes.extend_from_slice(&chunk[..n]);
    };
    let mut body = bytes.split_off(head_end + 4);
    let head = match read_head(&bytes) {
        Ok(head) => head,
        Err(status) => return Ok(Err(Reply::text(status, "not understood"))),
    };
    if head.length > max_body {
        return Ok(Err(Reply::text(413, "too large")));
    }
    while body.len() < head.length {
        let n = read_before(stream, &mut chunk, until)?;
        if n == 0 {
            // Cut on the way: never taken for a whole copy.
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        body.extend_from_slice(&chunk[..n]);
    }
    body.truncate(head.length);
    let (path, query) = head.target.split_once('?').unwrap_or((&head.target, ""));
    Ok(Ok(Request {
        method: head.method,
        path: path.trim_start_matches('/').to_string(),
        query: query.to_string(),
        body,
        from,
    }))
}

#[derive(Debug, PartialEq)]
struct Head {
    method: String,
    target: String,
    length: usize,
}

/// Reads the request line and the body's length, or gives the status that refuses them.
fn read_head(bytes: &[u8]) -> Result<Head, u16> {
    let text = std::str::from_utf8(bytes).map_err(|_| 400_u16)?;
    let mut lines = text.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split(' ');
    let (Some(method), Some(target), Some(version)) = (first.next(), first.next(), first.next())
    else {
        return Err(400);
    };
    if !version.starts_with("HTTP/1.") {
        return Err(400);
    }
    let mut length = 0;
    for (name, value) in lines.filter_map(|l| l.split_once(':')) {
        if name.eq_ignore_ascii_case("content-length") {
            length = value.trim().parse().map_err(|_| 400_u16)?;
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            // Browsers give the length of what the player sends.
            return Err(411);
        }
    }
    Ok(Head {
        method: method.to_string(),
        target: target.to_string(),
        length,
    })
}

fn send(stream: &mut TcpStream, reply: &Reply) -> std::io::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {} {}\r\nContent-Length: {}\r\nConnection: close\r\n",
        reply.status,
        reason(reply.status),
        reply.body.len()
    );
    for (name, value) in &reply.headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes())?;
    let until = Instant::now() + SEND;
    for part in reply.body.chunks(64 * 1024) {
        if Instant::now() > until {
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        stream.write_all(part)?;
    }
    Ok(())
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Content Too Large",
        422 => "Unprocessable Content",
        503 => "Service Unavailable",
        507 => "Insufficient Storage",
        _ => "Bad Request",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_head_is_read_or_refused() {
        let head = read_head(b"POST /copy/1?x HTTP/1.1\r\nHost: a\r\ncontent-length: 12");
        let head = head.expect("a browser's request");
        assert_eq!(
            (&*head.method, &*head.target, head.length),
            ("POST", "/copy/1?x", 12)
        );
        assert_eq!(read_head(b"GET / HTTP/1.1").map(|h| h.length), Ok(0));
        for (bad, status) in [
            (b"nonsense".as_slice(), 400),
            (b"GET / HTTP/1.1\r\nContent-Length: -1", 400),
            (
                b"GET / HTTP/1.1\r\nContent-Length: 99999999999999999999999",
                400,
            ),
            (b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked", 411),
            (b"\xff\xfe / HTTP/1.1", 400),
        ] {
            assert_eq!(read_head(bad), Err(status));
        }
    }

    #[test]
    fn one_address_never_takes_every_connection() {
        let open = Connections::default();
        let [greedy, other] = [1, 2].map(|n| IpAddr::from([10, 0, 0, n]));
        let held: Vec<_> = (0..MAX_PER_ADDRESS + 5)
            .filter_map(|_| Place::take(&open, greedy))
            .collect();
        assert_eq!(held.len(), MAX_PER_ADDRESS);
        assert!(Place::take(&open, other).is_some());
        drop(held);
        assert!(lock(&open).is_empty());
    }
}
