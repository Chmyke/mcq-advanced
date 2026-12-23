//! An exam room without the Studio's window, for tests: serves a player build and a package,
//! prints who is there, and obeys lines on standard input: `end`, `correction`, `quit`.
//! At the end it prints how the class's copies are read by the correction.
//!
//! `cargo run -p mcq-studio --example room -- <player folder> <paper.qcm.md> <copies folder>`

use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use mcq_crypto::{Identity, KdfParams};
use mcq_player::platform::rng;
use mcq_publish::Mode;
use mcq_room::{Asset, Reach};
use mcq_studio::correction::Correction;
use mcq_studio::host::Host;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [player, paper, base] = args.as_slice() else {
        return Err("usage: room <player folder> <paper.qcm.md> <copies folder>".into());
    };
    let (player, paper, base) = (Path::new(player), Path::new(paper), Path::new(base));
    let source = std::fs::read_to_string(paper).map_err(|e| e.to_string())?;
    let (paper_read, _) = mcq_format::read(&source);
    let media = paper.parent().unwrap_or(Path::new("."));
    // A teacher drawn for this run alone: nothing it seals outlives the test.
    let teacher = Identity::generate(&mut rng());
    let published = mcq_publish::publish(
        &teacher,
        &paper_read,
        |path: &str| std::fs::read(media.join(path)).map_err(|e| e.to_string()),
        Mode::Exam {
            opening_code: false,
            end_code: true,
        },
        KdfParams::CODE,
        &mut rng(),
    )
    .map_err(|e| e.to_string())?;
    let mut assets = Vec::new();
    collect(player, player, &mut assets).map_err(|e| e.to_string())?;
    let host = Host::open_in(
        &published.package,
        &teacher,
        &paper_read.title,
        base,
        assets,
        Reach::ThisComputer,
    )
    .map_err(|e| format!("{e:?}"))?;
    let mut correction = Correction::default();
    correction.add_file("paper.mcqpack", published.package, Some(&teacher));
    correction.focus(host.paper_id());
    println!("room {}", host.links().first().cloned().unwrap_or_default());

    let (say, hear) = mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            if say.send(line).is_err() {
                return;
            }
        }
    });
    let mut shown = String::new();
    loop {
        let visit = host.visit();
        for (name, sealed) in visit.copies {
            correction.collect(&name, sealed, Some(&teacher));
        }
        let handed_in = visit.rows.iter().filter(|r| r.handed_in).count();
        let silent = visit.rows.iter().filter(|r| r.silent).count();
        let now = format!(
            "students {} in {handed_in} silent {silent} collected {}",
            visit.rows.len(),
            correction.copies.len()
        );
        if now != shown {
            println!("{now}");
            shown = now;
        }
        match hear.recv_timeout(Duration::from_millis(300)).as_deref() {
            Ok("end") => host.end(),
            Ok("correction") => host.show_correction(),
            Ok(_) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
    let report = correction.report().ok_or("no copy")?;
    for student in &report.students {
        println!("copy {} {:.1}", student.name, student.mark);
    }
    println!(
        "refused {} left out {} anomalies {:?}",
        correction.refused.len(),
        report.left_out(),
        report.anomalies
    );
    Ok(())
}

fn collect(root: &Path, folder: &Path, assets: &mut Vec<Asset>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(root, &path, assets)?;
        } else {
            let name = path.strip_prefix(root).unwrap_or(&path);
            assets.push(Asset {
                path: name.to_string_lossy().replace('\\', "/"),
                bytes: std::fs::read(&path)?.into(),
            });
        }
    }
    Ok(())
}
