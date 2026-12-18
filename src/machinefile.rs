// =============================================================================
// EH3D-BUNGARD-GUI - src/machinefile.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The whole machine file (`machine.cfg`) as a unit: read it, check it, save a copy of it somewhere else and bring a copy back, with the file that was there kept as a
//! `.bak`. `link.rs` writes only the keys the Connection window owns and leaves the rest alone; this is for the person who wants to move the whole tuning of a machine to
//! another computer or go back to an earlier one. A copy is brought back only after every line has been checked, so a file that is not a machine file never replaces a good one.

use std::path::{Path, PathBuf};

/// The most a machine file may hold, in bytes (the real ones are a few kilobytes).
pub const MAX_BYTES: usize = 64 * 1024;
/// The longest key and the longest value.
pub const MAX_KEY: usize = 64;
pub const MAX_VALUE: usize = 1024;

/// What is wrong with one line (1-based) of a machine file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub line: usize,
    pub text: String,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.text)
    }
}

fn key_is_good(key: &str) -> bool {
    let mut chars = key.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_lowercase())
        && key.len() <= MAX_KEY
        && key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Checks the text of a machine file: blank lines and `#` or `;` comments are free, every other line is `key = value`, a key is lower case letters, digits and `_`, no key
/// comes twice, and nothing is a control character. Returns how many keys it has, or every problem found.
pub fn check(text: &str) -> Result<usize, Vec<Problem>> {
    let mut problems = Vec::new();
    if text.len() > MAX_BYTES {
        problems.push(Problem {
            line: 0,
            text: format!(
                "the file is {} bytes, over the {MAX_BYTES} allowed",
                text.len()
            ),
        });
        return Err(problems);
    }
    let mut keys: Vec<&str> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let n = i + 1;
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with(';') {
            continue;
        }
        if line.chars().any(|c| c.is_control() && c != '\t') {
            problems.push(Problem {
                line: n,
                text: "a control character".into(),
            });
            continue;
        }
        let Some((key, value)) = t.split_once('=') else {
            problems.push(Problem {
                line: n,
                text: "not a `key = value` line".into(),
            });
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        if !key_is_good(key) {
            problems.push(Problem {
                line: n,
                text: format!(
                    "the key `{}` is not allowed",
                    key.chars().take(MAX_KEY).collect::<String>()
                ),
            });
        } else if keys.contains(&key) {
            problems.push(Problem {
                line: n,
                text: format!("the key `{key}` comes twice"),
            });
        } else {
            keys.push(key);
        }
        if value.len() > MAX_VALUE {
            problems.push(Problem {
                line: n,
                text: format!("the value of `{key}` is over {MAX_VALUE} bytes"),
            });
        }
    }
    if problems.is_empty() {
        Ok(keys.len())
    } else {
        Err(problems)
    }
}

fn describe(problems: &[Problem]) -> String {
    problems
        .iter()
        .take(5)
        .map(Problem::to_string)
        .collect::<Vec<_>>()
        .join("; ")
}

/// Reads a machine file and checks it. A file that is not there, is too big, is not text or has a bad line gives the reason.
pub fn load(path: &Path) -> Result<String, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if meta.len() > MAX_BYTES as u64 {
        return Err(format!(
            "{}: {} bytes, over the {MAX_BYTES} allowed",
            path.display(),
            meta.len()
        ));
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    check(&text).map_err(|p| format!("{}: {}", path.display(), describe(&p)))?;
    Ok(text)
}

/// The place of the copy of the file that was there before it was replaced.
pub fn backup_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(".bak");
    path.with_file_name(name)
}

/// Writes the text as the machine file: checked first, written beside it and moved into place, and the file that was there kept as `.bak` when it differs.
pub fn save(path: &Path, text: &str) -> Result<(), String> {
    check(text).map_err(|p| describe(&p))?;
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    if let Ok(old) = std::fs::read(path) {
        if old != text.as_bytes() {
            let bak = backup_path(path);
            std::fs::write(&bak, &old).map_err(|e| format!("{}: {e}", bak.display()))?;
        }
    }
    let mut tmp_name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    tmp_name.push(".tmp");
    let tmp = path.with_file_name(tmp_name);
    std::fs::write(&tmp, text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{}: {e}", path.display())
    })
}

/// Saves a copy of the whole machine file at `to`. Returns how many keys it holds.
pub fn export(machine: &Path, to: &Path) -> Result<usize, String> {
    let text = load(machine)?;
    let keys = check(&text).map_err(|p| describe(&p))?;
    if to == machine {
        return Err("the copy would replace the machine file itself".into());
    }
    save(to, &text)?;
    Ok(keys)
}

/// Saves a copy at a place the person chose in the file browser. Like `export`, but a file that is already there is replaced only when it is itself a
/// machine file (the copy of an earlier day), never any other file, and a folder or the machine file itself under another spelling is refused.
pub fn export_chosen(machine: &Path, to: &Path) -> Result<usize, String> {
    if to.is_dir() {
        return Err(format!("{} is a folder", to.display()));
    }
    if to.exists() {
        if let (Ok(a), Ok(b)) = (to.canonicalize(), machine.canonicalize()) {
            if a == b {
                return Err("the copy would replace the machine file itself".into());
            }
        }
        load(to).map_err(|e| {
            format!("{e} (a file that is already there is replaced only when it is a machine file)")
        })?;
    }
    export(machine, to)
}

/// Brings a copy back as the machine file. The copy is read and checked first; the file that was there is kept as `.bak`. Returns how many keys it holds.
pub fn import(from: &Path, machine: &Path) -> Result<usize, String> {
    let text = load(from)?;
    let keys = check(&text).map_err(|p| describe(&p))?;
    if from == machine {
        return Err("the copy is the machine file itself".into());
    }
    save(machine, &text)?;
    Ok(keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("eh3d_bg_machinefile_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    const GOOD: &str =
        "# my machine\nconnection = demo\nx_search_hz = 2700\n; note\n\nusb_port = COM3\n";

    #[test]
    fn a_copy_at_a_chosen_place_replaces_only_a_machine_file_and_never_a_folder_or_the_file_itself()
    {
        let d = dir("chosen");
        let machine = d.join("machine.cfg");
        std::fs::write(&machine, GOOD).unwrap();
        // a new name in a folder that is there
        let to = d.join("elsewhere.cfg");
        assert_eq!(export_chosen(&machine, &to), Ok(3));
        assert_eq!(std::fs::read_to_string(&to).unwrap(), GOOD);
        // an earlier copy is replaced
        std::fs::write(&to, "connection = usb\n").unwrap();
        assert_eq!(export_chosen(&machine, &to), Ok(3));
        assert_eq!(std::fs::read_to_string(&to).unwrap(), GOOD);
        // a file that is not a machine file is left as it is
        let other = d.join("notes.txt");
        std::fs::write(&other, "this is not a machine file\n").unwrap();
        let e = export_chosen(&machine, &other).unwrap_err();
        assert!(e.contains("only when it is a machine file"), "{e}");
        assert_eq!(
            std::fs::read_to_string(&other).unwrap(),
            "this is not a machine file\n"
        );
        // a folder, the machine file itself and a folder that is not there
        assert!(export_chosen(&machine, &d).unwrap_err().contains("folder"));
        assert!(export_chosen(&machine, &machine).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_machine_file_is_checked_line_by_line() {
        assert_eq!(check(GOOD), Ok(3));
        assert_eq!(check(""), Ok(0));
        let e =
            check("connection = demo\nnot a line\nBad_Key = 1\nconnection = usb\n").unwrap_err();
        assert_eq!(e.iter().map(|p| p.line).collect::<Vec<_>>(), vec![2, 3, 4]);
        assert!(e[2].text.contains("twice"), "{:?}", e);
        let e = check("a = b\u{7}c\n").unwrap_err();
        assert_eq!(e[0].text, "a control character");
        let long = format!("k = {}\n", "x".repeat(MAX_VALUE + 1));
        assert!(check(&long).is_err());
        let big = "# x\n".repeat(MAX_BYTES / 4 + 1);
        assert!(check(&big).unwrap_err()[0].text.contains("over"));
        assert!(check("9lives = 1\n").is_err());
        assert!(check(&format!("{} = 1\n", "k".repeat(MAX_KEY + 1))).is_err());
    }

    #[test]
    fn the_whole_file_goes_out_and_comes_back_and_the_old_one_is_kept() {
        let d = dir("roundtrip");
        let machine = d.join("machine.cfg");
        let copy = d.join("copies").join("workshop.cfg");
        std::fs::write(&machine, GOOD).unwrap();
        assert_eq!(export(&machine, &copy), Ok(3));
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), GOOD);
        // another tuning on the machine; the copy brings the first one back and the second is kept
        std::fs::write(&machine, "connection = usb\n").unwrap();
        assert_eq!(import(&copy, &machine), Ok(3));
        assert_eq!(std::fs::read_to_string(&machine).unwrap(), GOOD);
        assert_eq!(
            std::fs::read_to_string(backup_path(&machine)).unwrap(),
            "connection = usb\n"
        );
        assert!(!d.join("machine.cfg.tmp").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_copy_that_is_not_a_machine_file_never_replaces_a_good_one() {
        let d = dir("refused");
        let machine = d.join("machine.cfg");
        std::fs::write(&machine, GOOD).unwrap();
        let bad = d.join("bad.cfg");
        std::fs::write(&bad, "this is not\na machine file\n").unwrap();
        let e = import(&bad, &machine).unwrap_err();
        assert!(e.contains("line 1"), "{e}");
        assert_eq!(std::fs::read_to_string(&machine).unwrap(), GOOD);
        assert!(!backup_path(&machine).exists());
        // bytes that are not text
        let binary = d.join("binary.cfg");
        std::fs::write(&binary, [0xFFu8, 0xFE, 0x00, 0x01]).unwrap();
        assert!(import(&binary, &machine).is_err());
        // a file over the limit
        let big = d.join("big.cfg");
        std::fs::write(&big, vec![b'#'; MAX_BYTES + 1]).unwrap();
        assert!(import(&big, &machine).unwrap_err().contains("over"));
        // not there
        assert!(import(&d.join("nothing.cfg"), &machine).is_err());
        assert_eq!(std::fs::read_to_string(&machine).unwrap(), GOOD);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_copy_cannot_be_the_file_itself_and_an_equal_file_leaves_no_backup() {
        let d = dir("same");
        let machine = d.join("machine.cfg");
        std::fs::write(&machine, GOOD).unwrap();
        assert!(export(&machine, &machine).is_err());
        assert!(import(&machine, &machine).is_err());
        save(&machine, GOOD).unwrap();
        assert!(!backup_path(&machine).exists());
        assert!(save(&machine, "no good\n").is_err());
        assert_eq!(std::fs::read_to_string(&machine).unwrap(), GOOD);
        let _ = std::fs::remove_dir_all(&d);
    }
}
