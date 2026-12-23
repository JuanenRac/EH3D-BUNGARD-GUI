// =============================================================================
// EH3D-BUNGARD-GUI - src/configbundle.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The whole configuration as one file: the machine file, the machine and tool files of the drilling and routing programs and the settings files of this
//! program, saved together and brought back together. What is not configuration (the job to resume, the map of the table, the logs) stays out.
//!
//! The file is a header line, then `@@ NAME BYTES` followed by exactly that many bytes and a line end for each file, then `@@ end COUNT`. A file is brought
//! back only when the whole of it has been read and checked; each file it replaces is kept beside it as `.bak`, and a failure half way puts them back.

use std::path::{Path, PathBuf};

use crate::machinefile;

/// The first line of a configuration file.
pub const HEADER: &str = "eh3d-bungard-gui configuration 1";
/// The most one of the files may hold, in bytes.
pub const MAX_FILE: usize = 64 * 1024;
/// The most the whole configuration file may hold.
pub const MAX_BUNDLE: usize = 512 * 1024;

/// The name of the machine file inside the configuration file.
const MACHINE: &str = "machine.cfg";

/// A file to write: where, what and what was there.
type Change<'a> = (&'a Path, &'a [u8], Option<Vec<u8>>);

/// Where each file of the configuration lives, with its name inside the configuration file.
pub type Places = Vec<(&'static str, PathBuf)>;

/// The places of the files: the machine file, the folders of the drilling and routing programs and the settings file of this program.
pub fn places(machine: &Path, drill_dir: &Path, route_dir: &Path, settings: &Path) -> Places {
    vec![
        (MACHINE, machine.to_path_buf()),
        ("DRILLPRO.DCF", drill_dir.join("DRILLPRO.DCF")),
        ("DRILLPRO.DTD", drill_dir.join("DRILLPRO.DTD")),
        (
            eh3d_drillpro::drill_format::FILE,
            drill_dir.join(eh3d_drillpro::drill_format::FILE),
        ),
        ("ROUTEPRO.RCF", route_dir.join("ROUTEPRO.RCF")),
        ("ROUTEPRO.RTD", route_dir.join("ROUTEPRO.RTD")),
        ("program.cfg", settings.to_path_buf()),
        ("jog.cfg", settings.with_extension("jog.cfg")),
        ("report.cfg", settings.with_extension("report.cfg")),
        (
            "inspect_profile.json",
            settings.with_file_name("inspect_profile.json"),
        ),
    ]
}

fn same_file(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
}

fn read_limited(path: &Path, max: usize) -> Result<Vec<u8>, String> {
    let said = |e: std::io::Error| format!("{}: {e}", path.display());
    let size = std::fs::metadata(path).map_err(said)?.len();
    if size > max as u64 {
        return Err(format!(
            "{}: {size} bytes, over the {max} allowed",
            path.display()
        ));
    }
    std::fs::read(path).map_err(said)
}

fn check_one(name: &str, bytes: &[u8]) -> Result<(), String> {
    if bytes.len() > MAX_FILE {
        return Err(format!("{name}: over the {MAX_FILE} bytes allowed"));
    }
    if bytes.contains(&0) {
        return Err(format!("{name}: not a text file"));
    }
    if name == MACHINE {
        let text = std::str::from_utf8(bytes).map_err(|_| format!("{name}: not a text file"))?;
        machinefile::check(text).map_err(|p| {
            let first = p.first().map(ToString::to_string).unwrap_or_default();
            format!("{name}: {first}")
        })?;
    }
    Ok(())
}

fn line<'a>(data: &mut &'a [u8]) -> Option<&'a str> {
    let end = data.iter().position(|b| *b == b'\n')?;
    let (head, rest) = data.split_at(end);
    *data = &rest[1..];
    std::str::from_utf8(head).ok()
}

/// Reads the text of a configuration file into its files, or says why it is not one. Nothing is written.
pub fn parse(mut data: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let not = || "not a configuration file of this program".to_string();
    let cut = || "the configuration file is cut short or damaged".to_string();
    if data.len() > MAX_BUNDLE {
        return Err(format!("over the {MAX_BUNDLE} bytes allowed"));
    }
    if line(&mut data) != Some(HEADER) {
        return Err(not());
    }
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    loop {
        let mark = line(&mut data)
            .and_then(|l| l.strip_prefix("@@ "))
            .ok_or_else(cut)?;
        let (name, number) = mark.rsplit_once(' ').ok_or_else(cut)?;
        let number: usize = number.parse().map_err(|_| cut())?;
        if name == "end" {
            if number != files.len() || !data.is_empty() || files.is_empty() {
                return Err(cut());
            }
            return Ok(files);
        }
        if number >= data.len() || data[number] != b'\n' {
            return Err(cut());
        }
        if files.iter().any(|(n, _)| n == name) {
            return Err(format!("{name} comes twice"));
        }
        files.push((name.to_string(), data[..number].to_vec()));
        data = &data[number + 1..];
    }
}

/// Saves every file of the configuration that exists into `to`. A file already at `to` is replaced only when it is itself a configuration file, and `to`
/// may not be one of the files of the configuration. Returns how many files went in.
pub fn export(places: &Places, to: &Path) -> Result<usize, String> {
    if to.is_dir() {
        return Err(format!("{} is a folder", to.display()));
    }
    if places.iter().any(|(_, p)| same_file(p, to)) {
        return Err("the copy would replace a file of the configuration itself".into());
    }
    if to.exists() {
        parse(&read_limited(to, MAX_BUNDLE)?).map_err(|e| {
            format!(
                "{}: {e} (a file that is already there is replaced only when it is a configuration file)",
                to.display()
            )
        })?;
    }
    let mut out = format!("{HEADER}\n").into_bytes();
    let mut count = 0;
    for (name, path) in places {
        if !path.is_file() {
            continue;
        }
        let bytes = read_limited(path, MAX_FILE)?;
        check_one(name, &bytes)?;
        out.extend_from_slice(format!("@@ {name} {}\n", bytes.len()).as_bytes());
        out.extend_from_slice(&bytes);
        out.push(b'\n');
        count += 1;
    }
    if count == 0 {
        return Err("there is no configuration file to save".into());
    }
    out.extend_from_slice(format!("@@ end {count}\n").as_bytes());
    replace(to, &out)?;
    Ok(count)
}

fn replace(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let said = |e: std::io::Error| format!("{}: {e}", path.display());
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(said)?;
    }
    let mut name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(".tmp");
    let tmp = path.with_file_name(name);
    std::fs::write(&tmp, bytes).map_err(said)?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        said(e)
    })
}

/// Brings the configuration in `from` back. Everything is read and checked before anything is written; each file that changes is kept as `.bak`; a file that
/// is not in `from` is left as it is. Returns how many files `from` holds.
pub fn import(from: &Path, places: &Places) -> Result<usize, String> {
    if places.iter().any(|(_, p)| same_file(p, from)) {
        return Err("the copy is a file of the configuration itself".into());
    }
    let files = parse(&read_limited(from, MAX_BUNDLE)?)?;
    let mut work: Vec<Change> = Vec::new();
    for (name, bytes) in &files {
        let Some((_, path)) = places.iter().find(|(n, _)| n == name) else {
            return Err(format!("{name} is not a file of the configuration"));
        };
        check_one(name, bytes)?;
        let old = if path.exists() {
            Some(std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?)
        } else {
            None
        };
        work.push((path, bytes, old));
    }
    for (i, (path, bytes, old)) in work.iter().enumerate() {
        if old.as_deref() == Some(*bytes) {
            continue;
        }
        let kept = match old {
            Some(o) => replace(&machinefile::backup_path(path), o),
            None => Ok(()),
        };
        if let Err(e) = kept.and_then(|()| replace(path, bytes)) {
            // put back what was already changed
            for (path, _, old) in &work[..i] {
                let _ = match old {
                    Some(o) => replace(path, o),
                    None => std::fs::remove_file(path).map_err(|e| e.to_string()),
                };
            }
            return Err(e);
        }
    }
    Ok(files.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("eh3d_bg_bundle_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn set(d: &Path) -> Places {
        places(
            &d.join("machine.cfg"),
            &d.join("data"),
            &d.join("data"),
            &d.join("set").join("bungard-gui.cfg"),
        )
    }

    fn put(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn get(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn everything_is_saved_and_comes_back_and_what_was_there_is_kept() {
        let d = dir("round");
        let places = set(&d);
        for (i, (name, path)) in places.iter().enumerate() {
            put(path, &format!("key{i} = {name}\r\n@@ end 9\n"));
        }
        put(&places[0].1, "connection = usb\n");
        let copy = d.join("all.txt");
        assert_eq!(export(&places, &copy), Ok(places.len()));
        let before: Vec<String> = places.iter().map(|(_, p)| get(p)).collect();
        for (_, p) in &places {
            put(p, "connection = demo\n");
        }
        assert_eq!(import(&copy, &places), Ok(places.len()));
        for (i, (_, p)) in places.iter().enumerate() {
            assert_eq!(get(p), before[i]);
            assert_eq!(get(&machinefile::backup_path(p)), "connection = demo\n");
        }
        // a new place, with nothing there, gets the files too
        let other = set(&d.join("other"));
        assert_eq!(import(&copy, &other), Ok(places.len()));
        assert_eq!(get(&other[5].1), before[5]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_file_that_is_not_there_is_left_out_and_not_touched_when_brought_back() {
        let d = dir("some");
        let places = set(&d);
        put(&places[5].1, "one\n");
        let copy = d.join("all.txt");
        assert_eq!(export(&places, &copy), Ok(1));
        put(&places[0].1, "connection = demo\n");
        put(&places[5].1, "two\n");
        assert_eq!(import(&copy, &places), Ok(1));
        assert_eq!(get(&places[5].1), "one\n");
        assert_eq!(get(&places[0].1), "connection = demo\n");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_damaged_or_strange_file_changes_nothing() {
        let d = dir("bad");
        let places = set(&d);
        put(&places[0].1, "connection = demo\n");
        put(&places[5].1, "keep\n");
        let copy = d.join("all.txt");
        export(&places, &copy).unwrap();
        let good = get(&copy);
        put(&places[5].1, "now\n");
        let strange = [
            String::new(),
            "not this\n".to_string(),
            good[..good.len() - 6].to_string(),
            good.replace("@@ end 2", "@@ end 1"),
            good.replace("ROUTEPRO.RTD", "../escape.txt"),
            good.replace("ROUTEPRO.RTD", "machine.cfg"),
            good.replace("connection = demo", "connection  demo "),
            format!("{good}more\n"),
            format!("{HEADER}\n@@ end 0\n"),
            format!("{HEADER}\n@@ ROUTEPRO.RTD 99999999999\nx\n@@ end 1\n"),
        ];
        for text in strange {
            put(&d.join("strange.txt"), &text);
            assert!(import(&d.join("strange.txt"), &places).is_err(), "{text:?}");
            assert_eq!(get(&places[5].1), "now\n");
            assert!(!machinefile::backup_path(&places[5].1).exists());
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_copy_never_replaces_a_file_that_is_not_a_configuration_file() {
        let d = dir("over");
        let places = set(&d);
        assert!(
            export(&places, &d.join("all.txt")).is_err(),
            "nothing to save"
        );
        put(&places[0].1, "connection = demo\n");
        put(&d.join("notes.txt"), "my notes\n");
        assert!(export(&places, &d.join("notes.txt")).is_err());
        assert_eq!(get(&d.join("notes.txt")), "my notes\n");
        assert!(export(&places, &places[0].1).is_err());
        assert!(export(&places, &d).is_err());
        assert!(import(&places[0].1, &places).is_err());
        export(&places, &d.join("all.txt")).unwrap();
        assert_eq!(export(&places, &d.join("all.txt")), Ok(1));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
