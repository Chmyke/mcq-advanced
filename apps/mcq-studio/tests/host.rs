//! The exam room as the Studio drives it, over real sockets.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Read, Write};
use std::net::TcpStream;

use mcq_crypto::{Identity, KdfParams};
use mcq_engine::Session;
use mcq_publish::Mode;
use mcq_room::{Asset, Reach};
use mcq_studio::host::Host;

const PAPER: &str = "---\ntitle: Fruit\n---\n\n# THEME t | T\n\n## Q one | level 1 | 20s\nWhich is yellow?\n\n- [x] Banana\n- [ ] Plum\n";

#[test]
fn closing_right_after_the_end_loses_no_unfinished_copy() {
    let mut rng = mcq_player::platform::rng();
    let teacher = Identity::generate(&mut rng);
    let (paper, _) = mcq_format::read(PAPER);
    let published = mcq_publish::publish(
        &teacher,
        &paper,
        |_: &str| Err("none".to_string()),
        Mode::Practice,
        KdfParams::CODE,
        &mut rng,
    )
    .expect("published");
    let header = mcq_crypto::inspect(&published.package).expect("header");
    let mut session = Session::new(&paper, header.paper_id, "Léa Fictive");
    let choice = session.items[0].option_order[0].clone();
    session.toggle(&paper, &choice);
    let draft = mcq_crypto::seal_result(&header, &session.draft(), &mut rng).expect("sealed");

    let base = std::env::temp_dir().join(format!("mcq-host-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let player = vec![Asset {
        path: "index.html".to_string(),
        bytes: b"<head>".as_slice().into(),
    }];
    let host = Host::open_in(
        &published.package,
        &teacher,
        "Fruit",
        &base,
        player,
        Reach::ThisComputer,
    )
    .expect("open");
    let address = host.links()[0].replace("http://", "");
    let mut stream = TcpStream::connect(address).expect("the room listens");
    let head = format!(
        "POST /draft/{:032x} HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
        1,
        draft.bytes.len()
    );
    stream.write_all(head.as_bytes()).expect("sent");
    stream.write_all(&draft.bytes).expect("sent");
    let mut reply = String::new();
    stream.read_to_string(&mut reply).expect("answered");
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");

    host.end();
    assert!(host.collecting());
    assert!(host.visit().copies.is_empty(), "left time to hand in");
    let last = host.close();
    assert_eq!(last.copies.len(), 1);
    assert_eq!(last.copies[0].file_name, "Léa Fictive.mcqres");
    drop(host);
    let _ = std::fs::remove_dir_all(base);
}
