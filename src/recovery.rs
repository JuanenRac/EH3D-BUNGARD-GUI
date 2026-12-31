// =============================================================================
// EH3D-BUNGARD-GUI - src/recovery.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The work that is saved while a job runs: if the computer, the window or the machine's link goes down in the middle of a job, the file that is left tells at the
//! next start what was being done (the files, the panel, the holes that were drilled), and the person chooses to go on from there or to leave it.

use std::path::{Path, PathBuf};

/// What a job that was running needs to go on.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Recovery {
    /// The program that was running: `drill` or `route`.
    pub program: String,
    pub drill: Option<PathBuf>,
    pub route: Option<PathBuf>,
    pub columns: u32,
    pub rows: u32,
    /// `gap`, `pitch` or `fit`.
    pub mode: String,
    pub spacing: (f64, f64),
    pub tabs_on: bool,
    pub tab_count: u32,
    pub tab_width: f64,
    /// `even`, `ends` or `middle`.
    pub tab_place: String,
    /// How many holes (or paths) the job had done, and how many it has in all.
    pub done: usize,
    pub total: usize,
    /// Where the holes that were drilled are, in mm on the table.
    pub drilled: Vec<(f64, f64)>,
    /// The programs of the job that wait their turn after the one that was running (`route` after `drill`).
    pub queue: Vec<String>,
    /// The tools that were switched off, as `(program, tool)`: the job goes on without them.
    pub off: Vec<(String, u8)>,
    /// The tool a program started at, as `(program, tool)`.
    pub start_at: Vec<(String, u8)>,
    /// The quarter turns of the work.
    pub rotation: u8,
    /// Where the board of a program was: `(program, x, y)` in mm.
    pub offsets: Vec<(String, f64, f64)>,
    /// The tools that earlier loads of the rack had already done, as `(program, tool)`.
    pub done_tools: Vec<(String, u8)>,
    /// What the work was made of: a fingerprint of the files of the job and of the settings that decide the order of the holes (the sorting, the offset, the scale, the
    /// unit and the area). The holes done are counted in that order, so a job goes on from the count only when the fingerprint is the same.
    pub fingerprint: String,
}

/// The most copies of a board in the panel of a job that is gone on from.
pub const MAX_COPIES: u64 = 10_000;

/// The most holes and points of paths that all the copies of a panel hold together: more would stop the window.
pub const MAX_PANEL_ITEMS: u64 = 1_000_000;

/// The columns and rows of a panel cut down to what can be made of a board of `items` holes and points: at most [`MAX_COPIES`] copies and
/// [`MAX_PANEL_ITEMS`] in all, never less than one copy. The columns are kept first.
pub fn capped_copies(columns: u32, rows: u32, items: usize) -> (u32, u32) {
    let most = MAX_COPIES
        .min(MAX_PANEL_ITEMS / (items as u64).max(1))
        .max(1);
    let (columns, rows) = (u64::from(columns.max(1)), u64::from(rows.max(1)));
    if columns.saturating_mul(rows) <= most {
        return (columns as u32, rows as u32);
    }
    let columns = columns.min(most);
    (columns as u32, rows.min(most / columns).max(1) as u32)
}

/// A fingerprint (FNV-1a, 64 bits) of the content of some files and of a text that describes the settings; empty files are read as nothing.
pub fn fingerprint(files: &[&Path], settings: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |bytes: &[u8]| {
        for b in bytes {
            h ^= *b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        // a separator, so that the end of one thing and the start of the next cannot be moved
        h ^= 0xff;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    };
    for f in files {
        eat(&std::fs::read(f).unwrap_or_default());
    }
    eat(settings.as_bytes());
    format!("{h:016x}")
}

impl Recovery {
    pub fn to_text(&self) -> String {
        let mut t = String::new();
        let mut put = |k: &str, v: String| {
            t.push_str(k);
            t.push('=');
            t.push_str(&v);
            t.push('\n');
        };
        put("program", self.program.clone());
        if let Some(p) = &self.drill {
            put("drill", p.display().to_string());
        }
        if let Some(p) = &self.route {
            put("route", p.display().to_string());
        }
        put("columns", self.columns.to_string());
        put("rows", self.rows.to_string());
        put("mode", self.mode.clone());
        put("spacing", format!("{},{}", self.spacing.0, self.spacing.1));
        put("tabs_on", self.tabs_on.to_string());
        put("tab_count", self.tab_count.to_string());
        put("tab_width", self.tab_width.to_string());
        put("tab_place", self.tab_place.clone());
        put("done", self.done.to_string());
        put("total", self.total.to_string());
        for (x, y) in &self.drilled {
            put("hole", format!("{x:.3},{y:.3}"));
        }
        for q in &self.queue {
            put("queue", q.clone());
        }
        for (p, t) in &self.off {
            put("off", format!("{p}:{t}"));
        }
        for (p, t) in &self.start_at {
            put("start", format!("{p}:{t}"));
        }
        if self.rotation != 0 {
            put("rotation", self.rotation.to_string());
        }
        for (p, x, y) in &self.offsets {
            put("offset", format!("{p}:{x},{y}"));
        }
        for (p, t) in &self.done_tools {
            put("made", format!("{p}:{t}"));
        }
        put("fingerprint", self.fingerprint.clone());
        t
    }

    /// Whether the panel and the places of the holes are ones a job can be made of: at most [`MAX_COPIES`] copies, and every measure a number. A damaged file with
    /// millions of copies would stop the window, and a hole at no place would mark a hole that was never drilled.
    pub fn panel_is_sane(&self) -> bool {
        let measure = |v: f64| v.is_finite() && v.abs() <= 100_000.0;
        u64::from(self.columns.max(1)) * u64::from(self.rows.max(1)) <= MAX_COPIES
            && u64::from(self.tab_count) <= MAX_COPIES
            && measure(self.spacing.0)
            && measure(self.spacing.1)
            && measure(self.tab_width)
            && self.drilled.iter().all(|&(x, y)| measure(x) && measure(y))
            && self
                .offsets
                .iter()
                .all(|&(_, x, y)| measure(x) && measure(y))
    }

    /// Reads the file back; `None` when it is not the file of a job, or when it was cut short: every line of the file ends with a line end, so a last line
    /// without one may have lost a part (a count of 41 holes done read as 4).
    pub fn from_text(text: &str) -> Option<Recovery> {
        if !text.ends_with('\n') {
            return None;
        }
        let mut r = Recovery::default();
        let pair = |v: &str| -> Option<(f64, f64)> {
            let (a, b) = v.split_once(',')?;
            Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
        };
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            match k {
                "program" => r.program = v.to_string(),
                "drill" => r.drill = Some(PathBuf::from(v)),
                "route" => r.route = Some(PathBuf::from(v)),
                "columns" => r.columns = v.parse().ok()?,
                "rows" => r.rows = v.parse().ok()?,
                "mode" => r.mode = v.to_string(),
                "spacing" => r.spacing = pair(v)?,
                "tabs_on" => r.tabs_on = v == "true",
                "tab_count" => r.tab_count = v.parse().ok()?,
                "tab_width" => r.tab_width = v.parse().ok()?,
                "tab_place" => r.tab_place = v.to_string(),
                "done" => r.done = v.parse().ok()?,
                "total" => r.total = v.parse().ok()?,
                "hole" => r.drilled.push(pair(v)?),
                "queue" if matches!(v, "drill" | "route") => r.queue.push(v.to_string()),
                "fingerprint" => r.fingerprint = v.to_string(),
                "rotation" => r.rotation = v.parse::<u8>().ok()? % 4,
                "offset" => {
                    let (p, at) = v.split_once(':')?;
                    let (x, y) = pair(at)?;
                    if matches!(p, "drill" | "route") {
                        r.offsets.push((p.to_string(), x, y));
                    }
                }
                "start" | "made" => {
                    let (p, t) = v.split_once(':')?;
                    if matches!(p, "drill" | "route") {
                        let list = if k == "start" {
                            &mut r.start_at
                        } else {
                            &mut r.done_tools
                        };
                        list.push((p.to_string(), t.parse().ok()?));
                    }
                }
                "off" => {
                    let (p, t) = v.split_once(':')?;
                    if matches!(p, "drill" | "route") {
                        r.off.push((p.to_string(), t.parse().ok()?));
                    }
                }
                _ => {}
            }
        }
        (matches!(r.program.as_str(), "drill" | "route")
            && (r.drill.is_some() || r.route.is_some()))
        .then_some(r)
    }

    pub fn save(&self, path: &Path) {
        // written whole to a side file and renamed over the other, so a crash in the middle of the writing leaves the last good one
        let tmp = path.with_extension("tmp");
        if std::fs::write(&tmp, self.to_text()).is_ok() {
            let _ = std::fs::rename(&tmp, path);
        }
    }

    pub fn load(path: &Path) -> Option<Recovery> {
        Recovery::from_text(&std::fs::read_to_string(path).ok()?)
    }

    pub fn clear(path: &Path) {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(path.with_extension("tmp"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panel_is_cut_down_to_what_can_be_made() {
        assert_eq!(capped_copies(3, 2, 100), (3, 2));
        assert_eq!(capped_copies(0, 0, 0), (1, 1));
        assert_eq!(capped_copies(u32::MAX, u32::MAX, 1), (10_000, 1));
        assert_eq!(capped_copies(99, 99, 1_000), (99, 10));
        assert_eq!(capped_copies(5, 5, 5_000_000), (1, 1));
    }

    fn sample() -> Recovery {
        Recovery {
            program: "drill".into(),
            drill: Some(PathBuf::from("C:/jobs/board.ncd")),
            route: Some(PathBuf::from("C:/jobs/board.plt")),
            columns: 3,
            rows: 2,
            mode: "gap".into(),
            spacing: (5.0, 7.5),
            tabs_on: true,
            tab_count: 2,
            tab_width: 3.0,
            tab_place: "ends".into(),
            done: 41,
            total: 120,
            drilled: vec![(10.0, 20.5), (12.25, 20.5)],
            queue: vec!["route".into()],
            off: vec![("drill".into(), 2), ("route".into(), 3)],
            fingerprint: "00ff00ff00ff00ff".into(),
            ..Recovery::default()
        }
    }

    #[test]
    fn a_file_from_before_the_queue_and_the_tools_off_still_reads_with_none_of_them() {
        let text = "program=drill
drill=C:/jobs/board.ncd
columns=1
rows=1
done=3
total=9
";
        let r = Recovery::from_text(text).expect("an old file");
        assert!(r.queue.is_empty() && r.off.is_empty());
        assert_eq!((r.done, r.total), (3, 9));
    }

    #[test]
    fn the_fingerprint_changes_with_a_file_or_with_a_setting_and_with_nothing_else() {
        let dir = std::env::temp_dir().join(format!("eh3d-fingerprint-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("a.ncd");
        std::fs::write(
            &file,
            "T01
X100Y100
",
        )
        .unwrap();
        let same = fingerprint(&[file.as_path()], "mils|special");
        assert_eq!(same, fingerprint(&[file.as_path()], "mils|special"));
        assert_ne!(same, fingerprint(&[file.as_path()], "mils|x first"));
        std::fs::write(
            &file,
            "T01
X100Y101
",
        )
        .unwrap();
        assert_ne!(same, fingerprint(&[file.as_path()], "mils|special"));
        let _ = std::fs::remove_dir_all(&dir);
        // a file that is gone reads as nothing, and the fingerprint is still there to be different
        assert_eq!(fingerprint(&[], "").len(), 16);
    }

    #[test]
    fn what_is_saved_comes_back_the_same() {
        let r = sample();
        assert_eq!(Recovery::from_text(&r.to_text()), Some(r));
    }

    #[test]
    fn a_file_that_is_not_a_job_is_not_taken_for_one() {
        assert!(Recovery::from_text("").is_none());
        assert!(Recovery::from_text("program=drill\ncolumns=x\n").is_none());
        assert!(Recovery::from_text("program=other\ndrill=a\n").is_none());
        assert!(Recovery::from_text("program=drill\n").is_none());
    }

    #[test]
    fn it_is_written_read_and_cleared_on_disk() {
        let dir = std::env::temp_dir().join(format!("eh3d-recovery-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("recovery.cfg");
        let r = sample();
        r.save(&path);
        assert_eq!(Recovery::load(&path), Some(r));
        Recovery::clear(&path);
        assert!(Recovery::load(&path).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
