//! Gives the Windows program its icon and its name, as Explorer, the taskbar and the shortcuts
//! show them. Resource 32512 is the one the desktop window takes its own icon from.
//!
//! Also embeds the player's web build, which the exam room serves to the students' phones, when
//! `MCQ_PLAYER_WEB` names its folder (tools/build-web.ps1). Without it the program says it cannot
//! open a room: right for a check, never for a release, which this script refuses to build.

use std::fmt::Write;
use std::path::{Path, PathBuf};

fn main() {
    embed_player();
    let icon = "../../packaging/icons/mcq-studio.ico";
    println!("cargo:rerun-if-changed={icon}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon_with_id(icon, "32512")
        .set("ProductName", "MCQ Advanced")
        .set("FileDescription", "MCQ Advanced Studio");
    if let Err(error) = resource.compile() {
        panic!("Cannot embed the Windows icon: {error}");
    }
}

fn embed_player() {
    println!("cargo:rerun-if-env-changed=MCQ_PLAYER_WEB");
    let set = |name: &str| std::env::var_os(name).is_some();
    assert!(
        set("MCQ_PLAYER_WEB")
            || !set("CARGO_FEATURE_DESKTOP")
            || std::env::var("PROFILE").as_deref() != Ok("release"),
        "A desktop release needs the player it serves: set MCQ_PLAYER_WEB (tools/package-windows.ps1)"
    );
    let mut list = String::from("&[\n");
    if let Some(folder) = std::env::var_os("MCQ_PLAYER_WEB").map(PathBuf::from) {
        assert!(
            folder.join("index.html").is_file(),
            "MCQ_PLAYER_WEB names no player build: {}",
            folder.display()
        );
        let mut files = Vec::new();
        walk(&folder, &mut files);
        files.sort();
        for file in files {
            println!("cargo:rerun-if-changed={}", file.display());
            let name = file.strip_prefix(&folder).unwrap_or(&file);
            let name = name.to_string_lossy().replace('\\', "/");
            let path = file.display().to_string();
            let _ = writeln!(list, "({name:?}, include_bytes!({path:?})),");
        }
    }
    list.push(']');
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default());
    if let Err(error) = std::fs::write(out.join("player_files.rs"), list) {
        panic!("Cannot write the player's file list: {error}");
    }
}

fn walk(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, files);
        } else {
            files.push(path);
        }
    }
}
