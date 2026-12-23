//! The room over real sockets: a class handing in at once, and everything that goes wrong.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;

use mcq_room::{Asset, OpenError, Reach, Room, Setup, Stage, State, qr_svg};

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("mcq-room-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

fn setup(folder: PathBuf) -> Setup {
    Setup {
        player: vec![Asset {
            path: "index.html".to_string(),
            bytes: b"<html><head></head></html>".as_slice().into(),
        }],
        package: b"the package".to_vec(),
        folder,
        accept: Box::new(|bytes| bytes.starts_with(b"COPY")),
        reach: Reach::ThisComputer,
    }
}

fn ask(port: u16, method: &str, path: &str, body: &[u8]) -> (u16, Vec<u8>) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("the room listens");
    let head = format!(
        "{method} {path} HTTP/1.1\r\nHost: room\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).expect("sent");
    // The room may answer and close before the end of a body it refuses.
    let _ = stream.write_all(body);
    let mut reply = Vec::new();
    let _ = stream.read_to_end(&mut reply);
    let split = reply
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("an HTTP reply");
    let status = String::from_utf8_lossy(&reply[9..12])
        .parse()
        .expect("a status");
    (status, reply[split + 4..].to_vec())
}

fn token(n: usize) -> String {
    format!("{n:032x}")
}

#[test]
fn a_class_hands_in_at_once_and_every_copy_is_on_disk() {
    let at = folder("class");
    let room = Room::open(setup(at.clone())).expect("open");
    let port = room.port();
    std::thread::scope(|scope| {
        for n in 0..40 {
            scope.spawn(move || {
                let draft = format!("COPY draft {n}");
                assert_eq!(
                    ask(
                        port,
                        "POST",
                        &format!("/draft/{}", token(n)),
                        draft.as_bytes()
                    )
                    .0,
                    200
                );
                let copy = format!("COPY {n}");
                let (status, state) = ask(
                    port,
                    "POST",
                    &format!("/copy/{}", token(n)),
                    copy.as_bytes(),
                );
                assert_eq!((status, state.as_slice()), (200, b"open".as_slice()));
            });
        }
    });
    let desks = room.desks();
    assert_eq!(desks.len(), 40);
    assert!(desks.iter().all(|d| d.stage == Stage::HandedIn));
    for n in 0..40 {
        let written = std::fs::read(at.join(format!("{}.mcqres", token(n)))).expect("on disk");
        assert_eq!(written, format!("COPY {n}").into_bytes());
    }
    drop(room);
    let _ = std::fs::remove_dir_all(at);
}

#[test]
fn a_student_who_leaves_early_leaves_their_answers() {
    let at = folder("early");
    let room = Room::open(setup(at.clone())).expect("open");
    ask(
        room.port(),
        "POST",
        &format!("/draft/{}", token(1)),
        b"COPY 3 answers",
    );
    let desks = room.desks();
    assert_eq!(
        (desks[0].stage, &*desks[0].sealed),
        (Stage::Draft, b"COPY 3 answers".as_slice())
    );
    drop(room);
    let _ = std::fs::remove_dir_all(at);
}

#[test]
fn a_late_draft_never_undoes_a_copy_handed_in_and_a_copy_sent_twice_is_one() {
    let at = folder("late");
    let room = Room::open(setup(at.clone())).expect("open");
    let copy = format!("/copy/{}", token(7));
    ask(room.port(), "POST", &copy, b"COPY final");
    ask(room.port(), "POST", &copy, b"COPY final");
    assert_eq!(
        ask(
            room.port(),
            "POST",
            &format!("/draft/{}", token(7)),
            b"COPY old"
        )
        .0,
        200
    );
    let desks = room.desks();
    assert_eq!(desks.len(), 1);
    assert_eq!(
        (desks[0].stage, &*desks[0].sealed),
        (Stage::HandedIn, b"COPY final".as_slice())
    );
    drop(room);
    let _ = std::fs::remove_dir_all(at);
}

#[test]
fn a_room_opened_again_finds_its_copies_and_ignores_damaged_files() {
    let at = folder("again");
    let room = Room::open(setup(at.clone())).expect("open");
    ask(
        room.port(),
        "POST",
        &format!("/copy/{}", token(1)),
        b"COPY one",
    );
    ask(
        room.port(),
        "POST",
        &format!("/draft/{}", token(2)),
        b"COPY two",
    );
    drop(room);
    std::fs::write(at.join(format!("{}.mcqres", token(3))), b"cut sh").expect("written");
    std::fs::write(at.join("notes.txt"), b"mine").expect("written");
    let room = Room::open(setup(at.clone())).expect("open again");
    let stages: Vec<Stage> = room.desks().iter().map(|d| d.stage).collect();
    assert_eq!(stages, [Stage::HandedIn, Stage::Draft]);
    drop(room);
    let _ = std::fs::remove_dir_all(at);
}

#[test]
fn what_is_not_a_copy_is_refused_and_said_so() {
    let at = folder("refused");
    let room = Room::open(setup(at.clone())).expect("open");
    let port = room.port();
    let copy = format!("/copy/{}", token(1));
    assert_eq!(ask(port, "POST", &copy, b"garbage").0, 422);
    let mut huge = b"COPY".to_vec();
    huge.resize(mcq_room::MAX_COPY_BYTES + 1, 0);
    assert_eq!(ask(port, "POST", &copy, &huge).0, 413);
    // The size announced is enough to refuse: nothing is set aside for it.
    let mut liar = TcpStream::connect(("127.0.0.1", port)).expect("the room listens");
    let head = format!("POST {copy} HTTP/1.1\r\nContent-Length: 1000000000000000\r\n\r\n");
    liar.write_all(head.as_bytes()).expect("sent");
    let mut reply = [0_u8; 12];
    liar.read_exact(&mut reply).expect("answered");
    assert_eq!(&reply, b"HTTP/1.1 413");
    // A token is a file name: nothing but hex digits gets near the disk.
    for bad in [
        "../../evil",
        "ABCDEF",
        "",
        "0000000000000000000000000000000g",
    ] {
        assert_eq!(
            ask(port, "POST", &format!("/copy/{bad}"), b"COPY").0,
            404,
            "{bad}"
        );
    }
    assert_eq!(ask(port, "GET", "/../Cargo.toml", b"").0, 404);
    assert!(room.desks().is_empty());
    drop(room);
    let _ = std::fs::remove_dir_all(at);
}

#[test]
fn the_page_knows_it_is_in_a_room_and_reads_what_the_teacher_decides() {
    let at = folder("state");
    let room = Room::open(setup(at.clone())).expect("open");
    let port = room.port();
    let (status, page) = ask(port, "GET", "/", b"");
    let mut html = String::new();
    flate2::read::GzDecoder::new(page.as_slice())
        .read_to_string(&mut html)
        .expect("gzip");
    assert!(status == 200 && html.contains("mcq-room"), "{html}");
    assert_eq!(ask(port, "GET", "/paper.mcqpack", b"").1, b"the package");
    for (state, line) in [
        (State::Over, "over"),
        (State::Correction("ABCD".to_string()), "correction ABCD"),
    ] {
        room.set_state(state);
        assert_eq!(ask(port, "GET", "/state", b"").1, line.as_bytes());
    }
    drop(room);
    let _ = std::fs::remove_dir_all(at);
}

#[test]
fn phones_that_stop_midway_block_nobody() {
    let at = folder("stalled");
    let room = Room::open(setup(at.clone())).expect("open");
    let port = room.port();
    let stalled: Vec<TcpStream> = (0..60)
        .map(|n| {
            let mut s = TcpStream::connect(("127.0.0.1", port)).expect("the room listens");
            let head = format!(
                "POST /copy/{} HTTP/1.1\r\nContent-Length: 500\r\n\r\nCOPY cut",
                token(n)
            );
            s.write_all(head.as_bytes()).expect("sent");
            s
        })
        .collect();
    assert_eq!(
        ask(port, "POST", &format!("/copy/{}", token(99)), b"COPY").0,
        200
    );
    let before = std::time::Instant::now();
    drop(room);
    assert!(before.elapsed().as_secs() < 3, "closing waits for nobody");
    drop(stalled);
    let _ = std::fs::remove_dir_all(at);
}

#[test]
fn the_first_copy_handed_in_is_the_one() {
    let at = folder("first");
    let room = Room::open(setup(at.clone())).expect("open");
    let copy = format!("/copy/{}", token(7));
    ask(room.port(), "POST", &copy, b"COPY first");
    room.set_state(State::Correction("ABCD".to_string()));
    let after = ask(room.port(), "POST", &copy, b"COPY with the correction read");
    assert_eq!(after, (200, b"correction ABCD".to_vec()));
    assert_eq!(&*room.desks()[0].sealed, b"COPY first".as_slice());
    drop(room);
    let _ = std::fs::remove_dir_all(at);
}

#[test]
fn one_device_never_fills_the_room() {
    let at = folder("greedy");
    let room = Room::open(setup(at.clone())).expect("open");
    let status = |n| {
        ask(
            room.port(),
            "POST",
            &format!("/draft/{}", token(n)),
            b"COPY",
        )
        .0
    };
    let status = &status;
    std::thread::scope(|scope| {
        for lane in 0..20 {
            scope.spawn(move || {
                for n in (lane..mcq_room::MAX_DESKS_PER_ADDRESS).step_by(20) {
                    assert_eq!(status(n), 200);
                }
            });
        }
    });
    assert_eq!(status(5000), 503, "no seat left for this address");
    assert_eq!(status(3), 200, "those seated go on");
    drop(room);
    let _ = std::fs::remove_dir_all(at);
}

#[test]
fn a_room_closed_takes_nothing_more_and_gives_its_address_back() {
    let at = folder("closed");
    let room = Room::open(setup(at.clone())).expect("open");
    let port = room.port();
    ask(port, "POST", &format!("/draft/{}", token(1)), b"COPY");
    room.close();
    assert_eq!(room.desks().len(), 1);
    // Free while the closed room is still held somewhere.
    TcpListener::bind(("127.0.0.1", port)).expect("the port is free");
    drop(room);
    let _ = std::fs::remove_dir_all(at);
}

#[test]
fn a_build_without_the_player_says_so() {
    let mut setup = setup(folder("empty"));
    setup.player.clear();
    assert_eq!(Room::open(setup).err(), Some(OpenError::NoPlayer));
}

#[test]
fn an_address_gives_a_code_with_its_quiet_zone() {
    let svg = qr_svg("http://192.168.1.20:8484").expect("short enough");
    assert!(svg.contains("viewBox=\"0 0 33 33\""), "{}", &svg[..120]);
    assert!(qr_svg(&"x".repeat(5000)).is_none());
}
