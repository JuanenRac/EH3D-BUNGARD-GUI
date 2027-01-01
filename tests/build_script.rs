// =============================================================================
// EH3D-BUNGARD-GUI - tests/build_script.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! `build.bat` says whether the build failed: a stand-in `cargo` that fails is put before the real one.
#![cfg(windows)]

use std::process::{Command, Stdio};

#[test]
fn build_bat_hands_on_the_failure_of_cargo() {
    let dir = std::env::temp_dir().join(format!("eh3d-bg-buildbat-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(
        concat!(env!("CARGO_MANIFEST_DIR"), "/build.bat"),
        dir.join("build.bat"),
    )
    .unwrap();
    std::fs::write(dir.join("fake.rs"), "fn main() { std::process::exit(7); }").unwrap();
    let made = Command::new("rustc")
        .args(["fake.rs", "-o", "cargo.exe"])
        .current_dir(&dir)
        .status()
        .unwrap();
    assert!(made.success());
    let mut path = dir.clone().into_os_string();
    path.push(";");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    let status = Command::new("cmd")
        .args(["/d", "/c", "build.bat"])
        .current_dir(&dir)
        .env("PATH", path)
        .env("PRETTY_RUN", "1")
        .env_remove("NOPAUSE")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(7));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_launchers_run_the_example_on_the_simulator() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for script in ["run.bat", "run.sh"] {
        let text = std::fs::read_to_string(root.join(script)).unwrap();
        assert!(text.contains("connection = demo"), "{script}");
        let line = text
            .lines()
            .find(|l| l.contains("05_small_board.ncd"))
            .unwrap();
        assert!(
            line.contains("--connection") && line.contains("demo-machine.cfg"),
            "{script}: {line}"
        );
    }
}
