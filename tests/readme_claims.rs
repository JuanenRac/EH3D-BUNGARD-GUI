// =============================================================================
// EH3D-BUNGARD-GUI - tests/readme_claims.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================

//! What the eight READMEs promise against what the repository builds and declares: no package for a system the release workflow does not build, and the maturity
//! of the manifest.

use std::fs;
use std::path::Path;

fn read(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name))
        .expect("a file of the repository")
}

#[test]
fn the_readmes_promise_only_the_packages_that_are_built_and_the_maturity_of_the_manifest() {
    let workflow = read(".github/workflows/release-binaries.yml");
    assert!(
        !workflow.contains("os: macos"),
        "a macOS build appeared: the READMEs may name it again"
    );
    for name in [
        "README.md",
        "README_spa.md",
        "README_deu.md",
        "README_fra.md",
        "README_ita.md",
        "README_por.md",
        "README_jpn.md",
        "README_zho.md",
    ] {
        for line in read(name)
            .lines()
            .filter(|l| l.contains("Release binaries") || l.contains("Windows (64"))
        {
            assert!(!line.contains("macOS"), "{name} offers a macOS package");
        }
    }
    assert!(read("eh3d.project.json").contains("\"maturity\": \"functional\""));
    assert!(read("README.md")
        .lines()
        .any(|l| l.trim_end() == "| Maturity | Functional |"));
}

#[test]
fn the_build_panel_is_headed_with_the_name_of_this_family() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/pretty_run.py"))
        .unwrap();
    assert!(!text.lines().take(6).any(|l| l.contains("A.R.M.O.R.")));
}
