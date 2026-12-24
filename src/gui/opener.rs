// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/opener.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The Open window, made like the one of any Windows program: the places on the left (the examples, the desktop, the documents, the
//! downloads and the drives), the path above, the list of the folder with its name, date, type and size (a click on a heading sorts by
//! it), the file name and the type of file below, and Open and Cancel.

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EntryKind {
    Folder,
    Drill,
    Route,
    Zip,
    Other,
}

#[derive(Debug, Clone)]
pub(crate) struct Entry {
    pub name: String,
    pub kind: EntryKind,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

/// The type of file the list shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Filter {
    Supported,
    Drill,
    Route,
    Zip,
    Any,
}

impl Filter {
    const ALL: [Filter; 5] = [
        Filter::Supported,
        Filter::Drill,
        Filter::Route,
        Filter::Zip,
        Filter::Any,
    ];

    fn next(self) -> Filter {
        let i = Filter::ALL.iter().position(|f| *f == self).unwrap_or(0);
        Filter::ALL[(i + 1) % Filter::ALL.len()]
    }

    fn shows(self, kind: EntryKind) -> bool {
        match self {
            Filter::Supported => kind != EntryKind::Other,
            Filter::Drill => kind == EntryKind::Drill,
            Filter::Route => kind == EntryKind::Route,
            Filter::Zip => kind == EntryKind::Zip,
            Filter::Any => true,
        }
    }

    fn text(self) -> Text {
        match self {
            Filter::Supported => Text::FilterSupported,
            Filter::Drill => Text::FilterDrill,
            Filter::Route => Text::FilterRoute,
            Filter::Zip => Text::FilterZip,
            Filter::Any => Text::FilterAny,
        }
    }
}

/// A place on the left of the window.
#[derive(Debug, Clone)]
pub(crate) struct Place {
    pub label: Option<Text>,
    pub name: String,
    pub path: PathBuf,
}

/// The folder being looked at and what is chosen in it.
pub(crate) struct Browser {
    /// `None` is the list of drives.
    pub dir: Option<PathBuf>,
    pub entries: Vec<Entry>,
    pub scroll: usize,
    pub sel: Option<usize>,
    /// The files chosen together with Ctrl or Shift (their names in this folder); they open together.
    pub picked: Vec<String>,
    /// The column sorted by (0 name, 1 date, 2 type, 3 size) and whether it goes up.
    pub sort: (usize, bool),
    pub filter: Filter,
    pub history: Vec<Option<PathBuf>>,
    pub path_text: String,
    pub name_text: String,
    pub places: Vec<Place>,
    /// The row and the moment of the last click, for the double click.
    pub last_click: Option<(usize, Instant)>,
    /// The plan of the file chosen, when the preview is on and the file is one that can be drawn.
    pub preview: Option<Preview>,
}

/// What is drawn of a file in the preview (in mm): the holes with their diameter, and the paths.
pub(crate) struct Preview {
    pub holes: Vec<(f64, f64, f64)>,
    pub paths: Vec<Vec<(f64, f64)>>,
    /// Corners of everything drawn: x0, y0, x1, y1.
    pub bounds: (f64, f64, f64, f64),
    /// Holes (drilling) or paths (routing), counted.
    pub count: usize,
    pub drill: bool,
}

/// The largest file the preview reads (a bigger one would make the window wait).
const PREVIEW_MAX_BYTES: u64 = 8_000_000;

/// Reads a drilling or routing file to draw it; `None` when it is neither, is too big or cannot be read whole. `unit_mm` is the unit of the coordinates of a drilling
/// file, the one of the settings (0.0254 for mils), so the preview shows the board as the job will have it.
pub(crate) fn preview_of(path: &Path, unit_mm: f64) -> Option<Preview> {
    let name = path.file_name()?.to_string_lossy().to_string();
    if std::fs::metadata(path).ok()?.len() > PREVIEW_MAX_BYTES {
        return None;
    }
    let (mut holes, mut paths) = (Vec::new(), Vec::new());
    let drill = match eh3d_archive::kind_of(&name) {
        Kind::Drill => {
            // a file that is not read whole is not drawn: the holes alone would show another job
            let file = crate::jobs::whole_drill(&crate::jobs::read_latin1(path).ok()?)?;
            for h in &file.holes {
                holes.push((
                    h.x_mil as f64 * unit_mm,
                    h.y_mil as f64 * unit_mm,
                    crate::jobs::tool_diameter(h.tool, &file.diameters, file.metric),
                ));
            }
            true
        }
        Kind::Route => {
            let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
            if ext == eh3d_bungard_formats::dxf::EXTENSION
                || eh3d_bungard_formats::gerber::OUTLINE_EXTENSIONS.contains(&ext.as_str())
            {
                return None;
            }
            let text = crate::jobs::read_latin1(path).ok()?;
            if crate::jobs::unread_plot(&text).is_some() {
                return None;
            }
            let plot =
                eh3d_routepro::hpgl::parse_with(&text, eh3d_routepro::hpgl::SEGMENTS_PER_CIRCLE);
            for p in &plot.paths {
                paths.push(
                    p.points
                        .iter()
                        .map(|&(x, y)| {
                            (
                                x as f64 * eh3d_routepro::hpgl::UNIT_MM,
                                y as f64 * eh3d_routepro::hpgl::UNIT_MM,
                            )
                        })
                        .collect::<Vec<_>>(),
                );
            }
            false
        }
        Kind::Other => return None,
    };
    let pts = holes
        .iter()
        .map(|h| (h.0, h.1))
        .chain(paths.iter().flatten().copied());
    let mut b = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for (x, y) in pts {
        b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
    }
    if b.0 > b.2 {
        return None;
    }
    let count = if drill { holes.len() } else { paths.len() };
    Some(Preview {
        holes,
        paths,
        bounds: b,
        count,
        drill,
    })
}

/// The rows the list shows at once.
pub(crate) const ROWS: usize = 16;

fn kind_of(name: &str, dir: bool) -> EntryKind {
    if dir {
        return EntryKind::Folder;
    }
    if name.to_ascii_lowercase().ends_with(".zip") {
        return EntryKind::Zip;
    }
    match eh3d_archive::kind_of(name) {
        Kind::Drill => EntryKind::Drill,
        Kind::Route => EntryKind::Route,
        Kind::Other => EntryKind::Other,
    }
}

/// A date as Windows writes it, in universal time (the standard library has no time zones).
pub(crate) fn date_text(t: SystemTime) -> String {
    let secs = t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // the civil date of a day count (the algorithm of Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}",
        rem / 3600,
        rem % 3600 / 60
    )
}

pub(crate) fn size_text(n: u64) -> String {
    if n < 1024 {
        format!("{n} B")
    } else if n < 1024 * 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else {
        format!("{:.1} MB", n as f64 / 1_048_576.0)
    }
}

impl Browser {
    /// Reads the folder again with the filter and the sort of now.
    pub fn refresh(&mut self) {
        self.scroll = 0;
        self.sel = None;
        let mut all = Vec::new();
        match &self.dir {
            None => {
                for l in drive_letters() {
                    all.push(Entry {
                        name: format!("{l}:\\"),
                        kind: EntryKind::Folder,
                        size: 0,
                        modified: None,
                    });
                }
            }
            Some(d) => {
                if let Ok(rd) = std::fs::read_dir(d) {
                    for e in rd.flatten() {
                        let name = e.file_name().to_string_lossy().to_string();
                        let meta = e.metadata().ok();
                        // the listing already says what the entry is; only a link has to be followed (a stat of every entry is slow on a network folder)
                        let dir = match e.file_type() {
                            Ok(t) if t.is_symlink() => e.path().is_dir(),
                            Ok(t) => t.is_dir(),
                            Err(_) => false,
                        };
                        if name.starts_with('.') && dir {
                            continue;
                        }
                        let kind = kind_of(&name, dir);
                        if kind != EntryKind::Folder && !self.filter.shows(kind) {
                            continue;
                        }
                        all.push(Entry {
                            name,
                            kind,
                            size: meta.as_ref().map_or(0, |m| m.len()),
                            modified: meta.and_then(|m| m.modified().ok()),
                        });
                    }
                }
            }
        }
        let (col, up) = self.sort;
        all.sort_by(|a, b| {
            // the folders come first, whatever the sort
            let by = (b.kind == EntryKind::Folder).cmp(&(a.kind == EntryKind::Folder));
            by.then_with(|| {
                let o = match col {
                    1 => a.modified.cmp(&b.modified),
                    2 => (a.kind as u8).cmp(&(b.kind as u8)),
                    3 => a.size.cmp(&b.size),
                    _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                };
                if up {
                    o
                } else {
                    o.reverse()
                }
            })
        });
        self.entries = all;
        self.path_text = self
            .dir
            .as_ref()
            .map_or_else(String::new, |d| d.display().to_string());
    }
}

/// The places of the window: the examples next to the program, the folders of the user and the drives.
fn places(base: &Path, last: &Path) -> Vec<Place> {
    let mut v = Vec::new();
    let examples = base.join("examples");
    if examples.is_dir() {
        v.push(Place {
            label: Some(Text::PlaceExamples),
            name: String::new(),
            path: examples,
        });
    } else if last.is_dir() {
        v.push(Place {
            label: Some(Text::PlaceExamples),
            name: String::new(),
            path: last.to_path_buf(),
        });
    }
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        let home = PathBuf::from(home);
        for (label, sub) in [
            (Text::PlaceDesktop, "Desktop"),
            (Text::PlaceDocuments, "Documents"),
            (Text::PlaceDownloads, "Downloads"),
        ] {
            let p = home.join(sub);
            if p.is_dir() {
                v.push(Place {
                    label: Some(label),
                    name: String::new(),
                    path: p,
                });
            }
        }
    }
    for l in drive_letters() {
        v.push(Place {
            label: None,
            name: format!("{l}:"),
            path: PathBuf::from(format!("{l}:\\")),
        });
    }
    v
}

/// The letters of the drives that exist. On Windows the system gives them all at once; asking each letter in turn waits for every network drive that does not answer.
#[allow(unsafe_code)] // one call of the system that takes nothing and returns a bit mask (see the SAFETY note)
fn drive_letters() -> Vec<char> {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetLogicalDrives() -> u32;
        }
        // SAFETY: the function takes nothing and only returns a bit mask.
        let mask = unsafe { GetLogicalDrives() };
        (0..26u32)
            .filter(|i| mask & (1 << i) != 0)
            .map(|i| (b'A' + i as u8) as char)
            .collect()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

impl App {
    /// The browser of a fresh Open window: it starts where the last file was.
    pub(super) fn new_browser(&self) -> Browser {
        let mut b = Browser {
            dir: Some(self.last_dir.clone()),
            entries: Vec::new(),
            scroll: 0,
            sel: None,
            picked: Vec::new(),
            sort: (0, true),
            filter: Filter::Supported,
            history: Vec::new(),
            path_text: String::new(),
            name_text: String::new(),
            places: places(&self.base_dir, &self.last_dir),
            last_click: None,
            preview: None,
        };
        b.refresh();
        b
    }

    fn go(&mut self, dir: Option<PathBuf>) {
        if let Some(b) = self.browser.as_mut() {
            if let Some(d) = &dir {
                if !d.is_dir() {
                    return;
                }
            }
            b.history.push(b.dir.clone());
            b.dir = dir;
            b.name_text.clear();
            b.picked.clear();
            b.preview = None;
            b.last_click = None;
            b.refresh();
        }
    }

    pub(super) fn browse_up(&mut self) {
        let next = self.browser.as_ref().and_then(|b| match &b.dir {
            Some(d) => {
                Some(d.parent().map(Path::to_path_buf)).filter(|p| p.is_some() || cfg!(windows))
            }
            None => None,
        });
        if let Some(n) = next {
            self.go(n);
        }
    }

    pub(super) fn browse_back(&mut self) {
        if let Some(b) = self.browser.as_mut() {
            if let Some(prev) = b.history.pop() {
                b.dir = prev;
                b.name_text.clear();
                b.last_click = None;
                b.refresh();
            }
        }
    }

    pub(super) fn browse_place(&mut self, i: usize) {
        let p = self
            .browser
            .as_ref()
            .and_then(|b| b.places.get(i))
            .map(|p| p.path.clone());
        if let Some(p) = p {
            self.go(Some(p));
        }
    }

    pub(super) fn browse_sort(&mut self, col: usize) {
        if let Some(b) = self.browser.as_mut() {
            b.sort = if b.sort.0 == col {
                (col, !b.sort.1)
            } else {
                (col, true)
            };
            b.refresh();
        }
    }

    pub(super) fn browse_filter(&mut self) {
        if let Some(b) = self.browser.as_mut() {
            b.filter = b.filter.next();
            b.refresh();
        }
    }

    pub(crate) fn browse_scroll(&mut self, delta: i32) {
        if let Some(b) = self.browser.as_mut() {
            let max = b.entries.len().saturating_sub(ROWS);
            b.scroll = (b.scroll as i64 + delta as i64).clamp(0, max as i64) as usize;
        }
    }

    /// Opens the browser to choose where the copy of the whole machine file is saved (a place and a name) or which copy comes back. It starts in the
    /// folder of the machine file, shows every file, and the name box holds the name the copy has when nothing else is chosen.
    pub(super) fn machine_pick_open(&mut self, kind: super::extra::MachinePick) {
        if self.open_refused() {
            return;
        }
        self.show_modal(Modal::Open);
        self.machine_pick = Some(kind);
        let folder = self
            .conn_path
            .parent()
            .filter(|d| d.is_dir())
            .map(Path::to_path_buf);
        let name = match kind {
            super::extra::MachinePick::SaveAll | super::extra::MachinePick::BackAll => {
                "bungard-gui-configuration.txt".to_string()
            }
            _ => self
                .machine_copy_path()
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
        };
        if let Some(b) = self.browser.as_mut() {
            if folder.is_some() {
                b.dir = folder;
            }
            b.filter = Filter::Any;
            b.refresh();
            b.name_text = name;
        }
    }

    /// The place was chosen: the copy is saved there, or the copy comes back from there, and the Connection window is shown again with what was said.
    fn machine_pick_done(&mut self, path: &Path) {
        let kind = self.machine_pick.take();
        self.browser = None;
        self.modal = Some(Modal::Connection);
        match kind {
            Some(super::extra::MachinePick::Save) => self.machine_copy_to(path),
            Some(super::extra::MachinePick::Back) => self.machine_back_from(path),
            Some(super::extra::MachinePick::SaveAll) => self.all_copy_to(path),
            Some(super::extra::MachinePick::BackAll) => self.all_back_from(path),
            None => {}
        }
    }

    /// What is done with an entry: a folder (or a drive) is entered, a file is opened.
    fn browse_enter(&mut self, e: &Entry) {
        let Some(dir) = self.browser.as_ref().map(|b| b.dir.clone()) else {
            return;
        };
        let path = match &dir {
            Some(d) => d.join(&e.name),
            None => PathBuf::from(&e.name),
        };
        if e.kind == EntryKind::Folder {
            self.go(Some(path));
        } else if self.machine_pick.is_some() {
            self.machine_pick_done(&path);
        } else if !self.open_refused() {
            self.modal = None;
            self.open_path_asking(&path);
        }
    }

    /// A click on a row: it is chosen and its name goes to the name box; a second click on the same one opens it.
    pub(crate) fn browse(&mut self, i: usize) {
        self.browse_click(i);
        self.update_preview();
    }

    /// Draws again the file chosen (or nothing, when the preview is off or the row is not a file that can be drawn).
    pub(crate) fn update_preview(&mut self) {
        if self.modal.is_none() {
            return;
        }
        let on = self.settings.open_preview;
        let unit_mm = self.drill.engine.settings().map_or(0.0254, |s| s.unit.mm());
        let Some(b) = self.browser.as_mut() else {
            return;
        };
        b.preview = None;
        if !on {
            return;
        }
        let Some(e) = b.sel.and_then(|i| b.entries.get(i)) else {
            return;
        };
        if e.kind == EntryKind::Drill || e.kind == EntryKind::Route {
            if let Some(d) = &b.dir {
                b.preview = preview_of(&d.join(&e.name), unit_mm);
            }
        }
    }

    pub(crate) fn toggle_preview(&mut self) {
        self.settings.open_preview = !self.settings.open_preview;
        self.remember_settings();
        self.update_preview();
    }

    fn browse_click(&mut self, i: usize) {
        let now = Instant::now();
        let Some(b) = self.browser.as_mut() else {
            return;
        };
        let Some(e) = b.entries.get(i).cloned() else {
            return;
        };
        let (ctrl, shift) = self.key_mods;
        let is_file = |x: &Entry| x.kind != EntryKind::Folder;
        let b = self.browser.as_mut().expect("the browser is there");
        if (ctrl || shift) && is_file(&e) {
            // several files: Ctrl adds or takes away one, Shift takes the rows from the last one chosen
            if shift {
                let from = b.sel.unwrap_or(i);
                let (lo, hi) = (from.min(i), from.max(i));
                let names: Vec<String> = b.entries[lo..=hi]
                    .iter()
                    .filter(|x| is_file(x))
                    .map(|x| x.name.clone())
                    .collect();
                if !ctrl {
                    b.picked.clear();
                }
                for n in names {
                    if !b.picked.contains(&n) {
                        b.picked.push(n);
                    }
                }
            } else {
                if b.picked.is_empty() {
                    if let Some(prev) = b.sel.and_then(|s| b.entries.get(s)).filter(|x| is_file(x))
                    {
                        b.picked.push(prev.name.clone());
                    }
                }
                if let Some(at) = b.picked.iter().position(|n| *n == e.name) {
                    b.picked.remove(at);
                } else {
                    b.picked.push(e.name.clone());
                }
            }
            b.sel = Some(i);
            b.name_text = e.name.clone();
            b.last_click = None;
            return;
        }
        let twice = b
            .last_click
            .is_some_and(|(row, at)| row == i && now.duration_since(at).as_millis() < 500);
        b.picked.clear();
        b.sel = Some(i);
        b.name_text = e.name.clone();
        b.last_click = Some((i, now));
        if twice {
            self.browse_enter(&e);
        }
    }

    /// The Open button, or Enter in the name box: the chosen file, the name typed, or a folder typed.
    pub(super) fn browse_open(&mut self) {
        let Some(b) = self.browser.as_ref() else {
            return;
        };
        // several files chosen together open together (not when a place for the copy of the machine file is asked)
        if b.picked.len() > 1 && self.machine_pick.is_none() {
            let dir = b.dir.clone().unwrap_or_default();
            let paths: Vec<PathBuf> = b.picked.iter().map(|n| dir.join(n)).collect();
            if !self.open_refused() {
                self.modal = None;
                self.open_many(&paths);
            }
            return;
        }
        let typed = b.name_text.trim().trim_matches('"').to_string();
        if typed.is_empty() {
            if let Some(e) = b.sel.and_then(|i| b.entries.get(i)).cloned() {
                self.browse_enter(&e);
            }
            return;
        }
        let base = b.dir.clone().unwrap_or_default();
        let path = if Path::new(&typed).is_absolute() {
            PathBuf::from(&typed)
        } else {
            base.join(&typed)
        };
        if path.is_dir() {
            self.go(Some(path));
        } else if matches!(
            self.machine_pick,
            Some(super::extra::MachinePick::Save | super::extra::MachinePick::SaveAll)
        ) {
            // a name that is not there yet is what a save is for
            self.machine_pick_done(&path);
        } else if path.is_file() {
            if self.machine_pick.is_some() {
                self.machine_pick_done(&path);
            } else if !self.open_refused() {
                self.modal = None;
                self.open_path_asking(&path);
            }
        } else {
            self.message = Some(format!("{typed}: {}", self.tr(Text::NoFile)));
        }
    }

    /// Enter in the path box: the folder typed there.
    fn browse_path(&mut self) {
        let typed = self
            .browser
            .as_ref()
            .map(|b| b.path_text.trim().trim_matches('"').to_string());
        if let Some(t) = typed {
            let p = PathBuf::from(&t);
            if p.is_dir() {
                self.go(Some(p));
            } else if let Some(b) = self.browser.as_mut() {
                // a path that is not a folder is put back as it was
                b.path_text = b
                    .dir
                    .as_ref()
                    .map_or_else(String::new, |d| d.display().to_string());
            }
        }
    }

    /// The path box and the name box, over the window (the canvas has no text boxes of its own).
    pub(super) fn open_fields(&mut self, ctx: &egui::Context) {
        let u = self.ui_scale;
        let at = |x: f32, y: f32| Pos2::new(self.ui_origin.x + x * u, self.ui_origin.y + y * u);
        let (x, y) = (WIN.0, WIN.1);
        let mut enter_path = false;
        let mut enter_name = false;
        if let Some(b) = self.browser.as_mut() {
            egui::Area::new(egui::Id::unique("open-path"))
                .fixed_pos(at(x + 150.0, y + 66.0))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    let r = super::look::text_box(
                        ui,
                        egui::TextEdit::singleline(&mut b.path_text)
                            .desired_width(1090.0 * u)
                            .font(FontId::proportional(17.0 * u)),
                    );
                    enter_path = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                });
            egui::Area::new(egui::Id::unique("open-name"))
                .fixed_pos(at(x + 440.0, y + 686.0))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    let r = super::look::text_box(
                        ui,
                        egui::TextEdit::singleline(&mut b.name_text)
                            .desired_width(360.0 * u)
                            .font(FontId::proportional(17.0 * u)),
                    );
                    enter_name = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                });
        }
        if enter_path {
            self.browse_path();
        }
        if enter_name {
            self.browse_open();
        }
    }

    /// The card at the right of the window: the plan of the file chosen, fitted to it, with what it holds written below.
    fn paint_preview(&self, cv: &mut Cv, b: &Browser, (x, y, w, h): (f32, f32, f32, f32)) {
        let t = cv.t.clone();
        cv.p.rect_filled(cv.rect(x, y, w, h), 8.0 * cv.u, col(t.panel_raised));
        let Some(pr) = &b.preview else {
            cv.text(
                x + w / 2.0,
                y + h / 2.0,
                Align2::CENTER_CENTER,
                self.tr(Text::PreviewNone),
                16.0,
                col(t.dim),
            );
            return;
        };
        let (m, foot) = (16.0f32, 34.0f32);
        let (aw, ah) = (w - 2.0 * m, h - 2.0 * m - foot);
        let (bw, bh) = (
            (pr.bounds.2 - pr.bounds.0).max(0.001),
            (pr.bounds.3 - pr.bounds.1).max(0.001),
        );
        let k = (aw as f64 / bw).min(ah as f64 / bh);
        let (ox, oy) = (
            x + m + (aw - (bw * k) as f32) / 2.0,
            y + m + ah - (ah - (bh * k) as f32) / 2.0,
        );
        // the board outline (the box of everything drawn)
        let at = |px: f64, py: f64| {
            cv.pt(
                ox + ((px - pr.bounds.0) * k) as f32,
                oy - ((py - pr.bounds.1) * k) as f32,
            )
        };
        cv.p.rect_stroke(
            egui::Rect::from_two_pos(at(pr.bounds.0, pr.bounds.1), at(pr.bounds.2, pr.bounds.3)),
            0.0,
            Stroke::new(1.0, alpha(col(t.dim), 120)),
            StrokeKind::Outside,
        );
        for path in &pr.paths {
            for s in path.windows(2) {
                cv.p.line_segment(
                    [at(s[0].0, s[0].1), at(s[1].0, s[1].1)],
                    Stroke::new(1.4 * cv.u, col(t.accent2)),
                );
            }
        }
        for &(hx, hy, d) in &pr.holes {
            let r = ((d * k / 2.0) as f32 * cv.u).max(1.6 * cv.u);
            cv.p.circle_filled(at(hx, hy), r, col(t.accent));
        }
        let what = if pr.drill {
            self.tr(Text::Holes)
        } else {
            self.tr(Text::Routing)
        };
        cv.text(
            x + m,
            y + h - 12.0,
            Align2::LEFT_BOTTOM,
            &format!(
                "{} {}  -  {:.1} x {:.1} mm",
                pr.count,
                what.to_lowercase(),
                bw,
                bh
            ),
            14.0,
            col(t.text),
        );
    }

    fn type_text(&self, k: EntryKind) -> &'static str {
        match k {
            EntryKind::Folder => self.tr(Text::TypeFolder),
            EntryKind::Drill => self.tr(Text::Drilling),
            EntryKind::Route => self.tr(Text::Routing),
            EntryKind::Zip => self.tr(Text::TypeZip),
            EntryKind::Other => "",
        }
    }

    pub(super) fn paint_open_modal(&self, cv: &mut Cv) {
        let t = cv.t.clone();
        let Some(b) = &self.browser else {
            return;
        };
        let (x, y, w, h) = (WIN.0, WIN.1, 1360.0, 780.0);
        // with the preview the list is narrower and the plan is drawn at its right
        let pv = self.settings.open_preview;
        let list_end = if pv { 900.0 } else { 1300.0 };
        cv.p.rect_filled(
            Rect::from_min_size(Pos2::ZERO, Vec2::new(10_000.0, 10_000.0)),
            0.0,
            alpha(Color32::BLACK, 170),
        );
        cv.card(x, y, w, h, true, None);
        let (title, go) = match self.machine_pick {
            Some(super::extra::MachinePick::Save) => (
                crate::machinefile_text::save_title(self.lang),
                crate::machinefile_text::save_here(self.lang),
            ),
            Some(super::extra::MachinePick::Back) => (
                crate::machinefile_text::back_title(self.lang),
                crate::machinefile_text::bring_this(self.lang),
            ),
            Some(super::extra::MachinePick::SaveAll) => (
                crate::machinefile_text::all_save_title(self.lang),
                crate::machinefile_text::save_here(self.lang),
            ),
            Some(super::extra::MachinePick::BackAll) => (
                crate::machinefile_text::all_back_title(self.lang),
                crate::machinefile_text::bring_this(self.lang),
            ),
            None => (self.tr(Text::OpenFile), self.tr(Text::OpenFile)),
        };
        cv.title(x + 30.0, y + 40.0, title);
        // the toolbar: back, up and the path
        cv.icon_chip(
            x + 30.0,
            y + 62.0,
            54.0,
            38.0,
            Icon::Back,
            false,
            "",
            Act::BrowseBack,
        );
        cv.icon_chip(
            x + 90.0,
            y + 62.0,
            54.0,
            38.0,
            Icon::Up,
            false,
            "",
            Act::BrowseUp,
        );
        // the places
        cv.text(
            x + 30.0,
            y + 132.0,
            Align2::LEFT_BOTTOM,
            &self.tr(Text::Places).to_uppercase(),
            12.0,
            col(t.dim),
        );
        for (i, p) in b.places.iter().take(12).enumerate() {
            let ry = y + 144.0 + i as f32 * 38.0;
            let on = b.dir.as_ref() == Some(&p.path);
            let r = cv.rect(x + 30.0, ry, 200.0, 32.0);
            cv.p.rect_filled(
                r,
                6.0 * cv.u,
                if on {
                    alpha(col(t.accent), 90)
                } else {
                    col(t.panel_raised)
                },
            );
            let label = p.label.map_or_else(
                || format!("{}  {}", self.tr(Text::ThisPc), p.name),
                |l| self.tr(l).to_string(),
            );
            let label = if p.label.is_none() {
                p.name.clone()
            } else {
                label
            };
            cv.text(
                x + 44.0,
                ry + 23.0,
                Align2::LEFT_BOTTOM,
                &label,
                15.0,
                col(t.text),
            );
            cv.hits.push((r, Act::BrowsePlace(i)));
        }
        // the files opened last
        let recent: Vec<(usize, &String)> = self
            .settings
            .recent
            .iter()
            .enumerate()
            .filter(|(_, p)| Path::new(p.as_str()).exists())
            .collect();
        if !recent.is_empty() {
            let top = y + 144.0 + b.places.len().min(12) as f32 * 38.0 + 22.0;
            cv.text(
                x + 30.0,
                top + 12.0,
                Align2::LEFT_BOTTOM,
                &self.tr(Text::Recent).to_uppercase(),
                12.0,
                col(t.dim),
            );
            let room = (((y + h - 110.0) - (top + 24.0)) / 38.0).floor().max(0.0) as usize;
            for (row, (i, p)) in recent.iter().take(room).enumerate() {
                let ry = top + 24.0 + row as f32 * 38.0;
                let r = cv.rect(x + 30.0, ry, 200.0, 32.0);
                cv.p.rect_filled(r, 6.0 * cv.u, col(t.panel_raised));
                let name = Path::new(p.as_str())
                    .file_name()
                    .map_or_else(|| (*p).clone(), |n| n.to_string_lossy().to_string());
                let shown: String = if name.chars().count() > 22 {
                    format!("{}...", name.chars().take(20).collect::<String>())
                } else {
                    name
                };
                cv.text(
                    x + 44.0,
                    ry + 23.0,
                    Align2::LEFT_BOTTOM,
                    &shown,
                    15.0,
                    col(t.text),
                );
                cv.hits.push((r, Act::OpenRecent(*i)));
            }
        }
        // the headings
        let cols = if pv {
            [
                (250.0, 250.0, Text::ColName),
                (500.0, 170.0, Text::ColDate),
                (670.0, 110.0, Text::ColType),
                (780.0, 120.0, Text::ColSize),
            ]
        } else {
            [
                (250.0, 480.0, Text::ColName),
                (740.0, 210.0, Text::ColDate),
                (960.0, 160.0, Text::ColType),
                (1130.0, 120.0, Text::ColSize),
            ]
        };
        let hy = y + 120.0;
        cv.p.rect_filled(
            cv.rect(x + 250.0, hy, list_end - 250.0, 30.0),
            4.0 * cv.u,
            col(t.panel_raised),
        );
        for (i, (cx, cw, text)) in cols.into_iter().enumerate() {
            let arrow = if b.sort.0 == i {
                if b.sort.1 {
                    " ^"
                } else {
                    " v"
                }
            } else {
                ""
            };
            cv.text(
                x + cx + 10.0,
                hy + 22.0,
                Align2::LEFT_BOTTOM,
                &format!("{}{arrow}", self.tr(text)),
                14.0,
                col(t.accent),
            );
            cv.hits
                .push((cv.rect(x + cx, hy, cw, 30.0), Act::BrowseSort(i)));
        }
        // the bar at the side of the rows
        cv.scrollbar(
            Bar::Browse,
            x + list_end + 6.0,
            hy + 36.0,
            ROWS as f32 * 32.0 - 4.0,
            (x + 250.0, hy + 36.0, list_end - 238.0, ROWS as f32 * 32.0),
            b.entries.len(),
            ROWS,
            b.scroll,
        );
        // the rows
        for k in 0..ROWS {
            let i = b.scroll + k;
            let Some(e) = b.entries.get(i) else { break };
            let ry = hy + 36.0 + k as f32 * 32.0;
            let on = b.sel == Some(i) || b.picked.contains(&e.name);
            let r = cv.rect(x + 250.0, ry, list_end - 250.0, 30.0);
            if on {
                cv.p.rect_filled(r, 4.0 * cv.u, alpha(col(t.accent), 90));
            } else if k % 2 == 1 {
                cv.p.rect_filled(r, 4.0 * cv.u, alpha(Color32::WHITE, 8));
            }
            let (tag, c) = match e.kind {
                EntryKind::Folder => (">", col(t.accent)),
                EntryKind::Drill => ("D", col(t.ok)),
                EntryKind::Route => ("R", col(t.accent2)),
                EntryKind::Zip => ("Z", col(t.text)),
                EntryKind::Other => ("-", col(t.dim)),
            };
            cv.text(x + 262.0, ry + 22.0, Align2::LEFT_BOTTOM, tag, 15.0, c);
            let shown: String = e.name.chars().take(if pv { 24 } else { 52 }).collect();
            cv.text(
                x + 290.0,
                ry + 22.0,
                Align2::LEFT_BOTTOM,
                &shown,
                15.0,
                col(t.text),
            );
            if let Some(m) = e.modified {
                cv.text(
                    x + cols[1].0 + 10.0,
                    ry + 22.0,
                    Align2::LEFT_BOTTOM,
                    &date_text(m),
                    14.0,
                    col(t.dim),
                );
            }
            cv.text(
                x + cols[2].0 + 10.0,
                ry + 22.0,
                Align2::LEFT_BOTTOM,
                self.type_text(e.kind),
                14.0,
                col(t.dim),
            );
            if e.kind != EntryKind::Folder {
                cv.text(
                    x + cols[3].0 + cols[3].1 - 10.0,
                    ry + 22.0,
                    Align2::RIGHT_BOTTOM,
                    &size_text(e.size),
                    14.0,
                    col(t.dim),
                );
            }
            cv.hits.push((r, Act::Browse(i)));
        }
        if b.entries.is_empty() {
            cv.text(
                x + 270.0,
                hy + 70.0,
                Align2::LEFT_BOTTOM,
                self.tr(Text::NoFile),
                16.0,
                col(t.dim),
            );
        }
        // (the bar of the list has its own arrows: no buttons to go up and down)
        // the bottom: name, type of file, Open and Cancel
        cv.text(
            x + 250.0,
            y + 712.0,
            Align2::LEFT_BOTTOM,
            self.tr(Text::FileNameLabel),
            15.0,
            col(t.text),
        );
        cv.chip(
            x + 830.0,
            y + 680.0,
            320.0,
            38.0,
            self.tr(b.filter.text()),
            false,
            Act::BrowseFilter,
        );
        cv.chip(
            x + 1170.0,
            y + 680.0,
            160.0,
            38.0,
            &if b.picked.len() > 1 {
                format!("{go} ({})", b.picked.len())
            } else {
                go.to_string()
            },
            true,
            Act::BrowseOpen,
        );
        // the notes at the bottom keep to their own room (the switch of the preview is at their right)
        cv.text_fit(
            x + 250.0,
            y + 760.0,
            Align2::LEFT_BOTTOM,
            self.tr(Text::OpenManyHint),
            13.0,
            col(t.dim),
            560.0,
        );
        cv.chip(
            x + 1170.0,
            y + 726.0,
            160.0,
            38.0,
            self.tr(Text::Close),
            false,
            Act::CloseModal,
        );
        cv.checkbox(
            x + 830.0,
            y + 724.0,
            320.0,
            self.tr(Text::PreviewShow),
            pv,
            Act::TogglePreview,
        );
        if pv {
            self.paint_preview(cv, b, (x + 940.0, hy, 390.0, 548.0));
        }
        if let Some(e) = b.sel.and_then(|i| b.entries.get(i)) {
            let info = match e.kind {
                EntryKind::Folder => self.tr(Text::TypeFolder).to_string(),
                k => format!("{} - {}", self.type_text(k), size_text(e.size)),
            };
            cv.text(
                x + 250.0,
                y + 738.0,
                Align2::LEFT_BOTTOM,
                &info,
                14.0,
                col(t.dim),
            );
        }
        cv.text_fit(
            x + 30.0,
            y + 764.0,
            Align2::LEFT_BOTTOM,
            self.tr(Text::DropHint),
            13.0,
            col(t.dim),
            200.0,
        );
    }
}

/// Where the window sits on the canvas.
pub(crate) const WIN: (f32, f32) = (120.0, 60.0);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;

    fn testdata() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata")
    }

    fn app() -> App {
        App::new(&Options {
            data: Some(testdata()),
            screen: Some(Screen::Viewer),
            ..Default::default()
        })
    }

    #[test]
    fn the_preview_of_a_drilling_file_follows_the_unit_of_the_settings() {
        let dir = std::env::temp_dir().join(format!("eh3d-preview-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("p.ncd");
        std::fs::write(&file, "M48\nINCH\nT1C0.0315\n%\nT1\nX1000Y2000\nM30\n").unwrap();
        let mils = preview_of(&file, 0.0254).unwrap();
        let tenths = preview_of(&file, 0.00254).unwrap();
        assert!((mils.holes[0].0 - 25.4).abs() < 1e-9 && (mils.holes[0].1 - 50.8).abs() < 1e-9);
        assert!((tenths.holes[0].0 - 2.54).abs() < 1e-9 && (tenths.holes[0].1 - 5.08).abs() < 1e-9);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_is_not_read_whole_is_not_drawn_in_the_preview() {
        let dir = std::env::temp_dir().join(format!("eh3d-preview-part-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // a slot beside a hole: drawing only the hole would show another job
        let drill = dir.join("slot.ncd");
        std::fs::write(
            &drill,
            "M48\nINCH\nT1C0.0315\n%\nT1\nX1000Y2000\nG00X2000Y2000\nM15\nG01X3000Y2000\nM16\nM30\n",
        )
        .unwrap();
        assert!(preview_of(&drill, 0.0254).is_none());
        // a coordinate that cannot be read pairs the ones after it the other way round
        let route = dir.join("bad.plt");
        std::fs::write(&route, "IN;SP1;PU0,0;PD400,x,400,800,0,0;\n").unwrap();
        assert!(preview_of(&route, 0.0254).is_none());
        std::fs::write(&route, "IN;SP1;PU0,0;PD400,0,400,800;\n").unwrap();
        assert_eq!(preview_of(&route, 0.0254).unwrap().count, 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_date_is_written_as_windows_does() {
        assert_eq!(date_text(UNIX_EPOCH), "1970-01-01 00:00");
        assert_eq!(
            date_text(UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000)),
            "2023-11-14 22:13"
        );
        assert_eq!(size_text(500), "500 B");
        assert_eq!(size_text(2048), "2.0 KB");
    }

    #[test]
    fn the_list_has_the_folders_first_and_follows_the_filter_and_the_sort() {
        let mut a = app();
        a.last_dir = testdata();
        a.show_modal(Modal::Open);
        let b = a.browser.as_ref().unwrap();
        assert!(b.entries.iter().any(|e| e.name == "05_small_board.ncd"));
        assert!(!b.entries.iter().any(|e| e.name == "DRILLPRO.DCF"));
        a.browse_filter();
        a.browse_filter();
        a.browse_filter();
        a.browse_filter();
        let b = a.browser.as_ref().unwrap();
        assert_eq!(b.filter, Filter::Any);
        assert!(b.entries.iter().any(|e| e.name == "DRILLPRO.DCF"));
        a.browse_sort(3);
        let b = a.browser.as_ref().unwrap();
        let sizes: Vec<u64> = b
            .entries
            .iter()
            .filter(|e| e.kind != EntryKind::Folder)
            .map(|e| e.size)
            .collect();
        assert!(sizes.windows(2).all(|w| w[0] <= w[1]));
        a.browse_sort(3);
        let sizes: Vec<u64> = a
            .browser
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .map(|e| e.size)
            .collect();
        assert!(sizes.windows(2).all(|w| w[0] >= w[1]));
    }

    fn row(a: &App, name: &str) -> usize {
        a.browser
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .position(|e| e.name == name)
            .unwrap_or_else(|| panic!("{name} is not listed"))
    }

    #[test]
    fn a_drilling_file_and_a_routing_file_chosen_with_ctrl_open_together() {
        let mut a = app();
        a.last_dir = testdata();
        a.show_modal(Modal::Open);
        a.key_mods = (true, false);
        let (d, r) = (
            row(&a, "12_rf_lna_filter.ncd"),
            row(&a, "12_rf_lna_filter.plt"),
        );
        a.browse(d);
        a.browse(r);
        assert_eq!(a.browser.as_ref().unwrap().picked.len(), 2);
        a.act(Act::BrowseOpen);
        assert_eq!(a.modal, Some(Modal::Tools));
        assert!(a.drill.scene.holes.len() > 100 && !a.route.scene.paths.is_empty());
        // Ctrl on a chosen row takes it away again
        a.show_modal(Modal::Open);
        a.browse(row(&a, "12_rf_lna_filter.ncd"));
        a.browse(row(&a, "12_rf_lna_filter.plt"));
        a.browse(row(&a, "12_rf_lna_filter.ncd"));
        assert_eq!(
            a.browser.as_ref().unwrap().picked,
            vec!["12_rf_lna_filter.plt".to_string()]
        );
    }

    #[test]
    fn several_drilling_files_make_one_job_with_their_tools_numbered_by_diameter() {
        let mut a = app();
        a.last_dir = testdata();
        a.show_modal(Modal::Open);
        let one = |name: &str| {
            eh3d_drillpro::ncd::parse(&crate::jobs::read_latin1(&testdata().join(name)).unwrap())
                .unwrap()
                .holes
                .len()
        };
        let total = one("11_analog_frontend.ncd") + one("13_power_supply.ncd");
        // Shift takes every file from one row to the other (the folders and the other kinds are not in the file list of the filter)
        a.key_mods = (true, false);
        a.browse(row(&a, "11_analog_frontend.ncd"));
        a.browse(row(&a, "13_power_supply.ncd"));
        a.act(Act::BrowseOpen);
        assert_eq!(a.drill.scene.holes.len(), total);
        for h in &a.drill.scene.holes {
            assert!((h.diameter_mm - h.tool as f64 / 10.0).abs() < 0.01);
        }
        // the files of the work folder are not in the recent list, the ones chosen are
        assert!(a.settings.recent.iter().all(|r| !r.contains("merged")));
        assert!(a
            .settings
            .recent
            .iter()
            .any(|r| r.contains("13_power_supply")));
    }

    #[test]
    fn shift_takes_the_rows_between_two_files() {
        let mut a = app();
        a.last_dir = testdata();
        a.show_modal(Modal::Open);
        let (x, y) = (
            row(&a, "10_mcu_board.ncd"),
            row(&a, "11_analog_frontend.ncd"),
        );
        a.key_mods = (false, false);
        a.browse(x);
        a.key_mods = (false, true);
        a.browse(y);
        let picked = a.browser.as_ref().unwrap().picked.clone();
        assert!(picked.contains(&"10_mcu_board.ncd".to_string()));
        assert!(picked.contains(&"10_mcu_board.plt".to_string()));
        assert!(picked.contains(&"11_analog_frontend.ncd".to_string()));
    }

    #[test]
    fn the_first_click_after_entering_a_folder_is_never_the_second_of_a_double_click() {
        let root = std::env::temp_dir().join(format!("eh3d-bg-open-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("one").join("two")).unwrap();
        let mut a = app();
        a.last_dir = root.clone();
        a.show_modal(Modal::Open);
        // a double click on the folder goes in; the first row of the new list is a folder too
        a.browse(0);
        a.browse(0);
        assert_eq!(a.browser.as_ref().unwrap().dir, Some(root.join("one")));
        // the next click, at once, only chooses it
        a.browse(0);
        assert_eq!(a.browser.as_ref().unwrap().dir, Some(root.join("one")));
        assert_eq!(a.browser.as_ref().unwrap().sel, Some(0));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_list_of_drives_comes_from_the_system() {
        let mut a = app();
        a.last_dir = testdata();
        a.show_modal(Modal::Open);
        a.browser.as_mut().unwrap().dir = None;
        a.browser.as_mut().unwrap().refresh();
        assert!(a.browser.as_ref().unwrap().dir.is_none());
        #[cfg(windows)]
        assert!(super::drive_letters().contains(&'C'));
    }

    #[test]
    fn a_click_chooses_and_a_second_click_opens() {
        let mut a = app();
        a.last_dir = testdata();
        a.show_modal(Modal::Open);
        let i = a
            .browser
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .position(|e| e.name == "05_small_board.ncd")
            .unwrap();
        a.browse(i);
        assert_eq!(a.browser.as_ref().unwrap().name_text, "05_small_board.ncd");
        assert!(a.modal.is_some());
        a.browse(i);
        // the Open window is gone and the window of the tools is over the file
        assert_eq!(a.modal, Some(Modal::Tools));
        assert!(!a.drill.scene.holes.is_empty());
    }

    #[test]
    fn the_preview_draws_the_file_chosen_and_can_be_switched_off() {
        let mut a = app();
        a.last_dir = testdata();
        a.settings.open_preview = true;
        a.show_modal(Modal::Open);
        let row = |a: &App, n: &str| {
            a.browser
                .as_ref()
                .unwrap()
                .entries
                .iter()
                .position(|e| e.name == n)
                .unwrap()
        };
        let i = row(&a, "05_small_board.ncd");
        a.browse(i);
        let p = a
            .browser
            .as_ref()
            .unwrap()
            .preview
            .as_ref()
            .expect("a drilling file is drawn");
        assert!(p.drill && p.count > 0 && p.bounds.2 > p.bounds.0);
        let j = row(&a, "05_board_tracks.plt");
        a.browse(j);
        let p = a
            .browser
            .as_ref()
            .unwrap()
            .preview
            .as_ref()
            .expect("a routing file is drawn");
        assert!(!p.drill && !p.paths.is_empty());
        // the window paints with and without it
        a.toggle_preview();
        assert!(!a.settings.open_preview);
        assert!(a.browser.as_ref().unwrap().preview.is_none());
        a.toggle_preview();
        assert!(a.browser.as_ref().unwrap().preview.is_some());
        // a folder has none
        let d = a
            .browser
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .position(|e| e.kind == EntryKind::Folder);
        if let Some(d) = d {
            a.browse(d);
            assert!(a.browser.as_ref().unwrap().preview.is_none());
        }
    }

    #[test]
    fn the_name_box_opens_a_file_and_up_and_back_move_between_folders() {
        let mut a = app();
        a.last_dir = testdata();
        a.show_modal(Modal::Open);
        a.browser.as_mut().unwrap().name_text = "05_board_outline.plt".into();
        a.browse_open();
        assert_eq!(a.modal, Some(Modal::Tools));
        assert!(!a.route.scene.paths.is_empty());
        a.show_modal(Modal::Open);
        a.browse_up();
        assert_ne!(a.browser.as_ref().unwrap().dir, Some(testdata()));
        a.browse_back();
        assert_eq!(a.browser.as_ref().unwrap().dir, Some(testdata()));
        // a place goes to its folder
        let n = a.browser.as_ref().unwrap().places.len();
        assert!(n >= 1);
    }
}
