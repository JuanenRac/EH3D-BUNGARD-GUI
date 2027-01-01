// =============================================================================
// EH3D-BUNGARD-GUI - tests/voices.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The folder of the spoken notices: every voice is a complete set of four recordings, only the languages of the program have a folder, and each
//! voice is named, with its licence, in the files that say where it comes from.

use eh3d_drillpro::protocol::sound::{available_voices, voice_file, Cue};
use eh3d_view::texts::Lang;
use std::path::{Path, PathBuf};

fn voices() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("voices")
}

/// The folders of the languages: not the cache Python leaves there when the script that makes the voices is imported (git ignores it).
fn languages() -> impl Iterator<Item = std::fs::DirEntry> {
    std::fs::read_dir(voices())
        .unwrap()
        .flatten()
        .filter(|e| e.path().is_dir() && e.file_name() != "__pycache__")
}

/// The length in seconds of a WAV file of 16 bits and one channel, read from its header.
fn seconds(path: &Path) -> f64 {
    let b = std::fs::read(path).unwrap();
    assert!(
        b.len() > 44 && &b[0..4] == b"RIFF" && &b[8..12] == b"WAVE",
        "{path:?}"
    );
    let channels = u16::from_le_bytes([b[22], b[23]]);
    let rate = u32::from_le_bytes([b[24], b[25], b[26], b[27]]);
    let bits = u16::from_le_bytes([b[34], b[35]]);
    assert_eq!(
        (channels, bits),
        (1, 16),
        "{path:?} is not 16 bits and mono"
    );
    (b.len() - 44) as f64 / (rate as f64 * 2.0)
}

#[test]
fn every_voice_has_its_four_recordings_of_a_sensible_length() {
    let mut found = 0;
    for lang in languages() {
        let code = lang.file_name().to_string_lossy().to_string();
        assert!(
            Lang::ALL.iter().any(|l| l.code() == code),
            "{code} is not a language of the program"
        );
        for gender in std::fs::read_dir(lang.path()).unwrap().flatten() {
            let female = match gender.file_name().to_string_lossy().as_ref() {
                "f" => true,
                "m" => false,
                other => panic!("{code}/{other} is not f or m"),
            };
            for cue in [
                Cue::Finished,
                Cue::ToolChange,
                Cue::CheckOk,
                Cue::CheckNotOk,
            ] {
                let file = voice_file(&voices(), &code, female, cue).unwrap_or_else(|| {
                    panic!(
                        "{code}/{} lacks a recording",
                        gender.file_name().to_string_lossy()
                    )
                });
                let s = seconds(&file);
                assert!((1.0..=6.0).contains(&s), "{file:?} lasts {s} seconds");
                assert!(
                    std::fs::metadata(&file).unwrap().len() < 400_000,
                    "{file:?} is too big"
                );
            }
            found += 1;
        }
    }
    assert_eq!(found, 12, "{found} voices");
}

#[test]
fn the_recorded_voices_of_the_languages_are_offered() {
    let offered = available_voices(&voices());
    for voice in [("en", true), ("es", false), ("pt", false), ("zh", false)] {
        assert!(offered.contains(&voice), "{voice:?}: {offered:?}");
    }
    assert_eq!(offered.len(), 12, "{offered:?}");
    // Japanese has no recording, so it is not in the list and falls to the tone
    assert!(!offered.iter().any(|(l, _)| *l == "ja"));
}

#[test]
fn every_voice_is_named_with_its_licence_in_the_files_that_say_where_it_comes_from() {
    let readme = std::fs::read_to_string(voices().join("README.txt")).unwrap();
    let sources = std::fs::read_to_string(voices().join("SOURCES.txt")).unwrap();
    for lang in languages() {
        let code = lang.file_name().to_string_lossy().to_string();
        for gender in std::fs::read_dir(lang.path()).unwrap().flatten() {
            let line = format!("{code}/{}", gender.file_name().to_string_lossy());
            assert!(readme.contains(&line), "{line} is not in README.txt");
            assert!(sources.contains(&line), "{line} is not in SOURCES.txt");
        }
    }
}

#[test]
fn the_text_and_the_script_of_the_voices_agree() {
    let script = std::fs::read_to_string(voices().join("make_stage.py")).unwrap();
    let text = std::fs::read_to_string(voices().join("README.txt")).unwrap();
    let speed = script
        .lines()
        .find_map(|l| l.strip_prefix("LENGTH_SCALE = "))
        .unwrap()
        .trim();
    assert!(text.contains(&format!("--length-scale {speed}")), "{speed}");
    // a missing voice does not end as a success
    assert!(script.contains("return 1 if failed or missing else 0"));
}
