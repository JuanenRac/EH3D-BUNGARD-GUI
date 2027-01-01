// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/extra.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What the viewer adds around the three views: opening files (a browser in the window, drag and drop), panelization, the settings of the
//! table, the About window and moving around the 2D and 3D views.

use super::*;
use eh3d_drillpro::job::{TabPlacement, Tabs};

/// The two views that can be moved around.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Zone {
    Plan,
    Machine,
    /// The emergency button, which is dragged to where the operator wants it.
    Estop,
    /// The handle beside the emergency button: the button is moved by it, with a finger or with the main button of the mouse.
    EstopGrip,
    /// The panel that moves the machine by hand, which is dragged by its top.
    Jog,
    /// The top of a window, which is dragged to move the window.
    ModalMove,
    /// The thin bar between the list of the job and the plan view, and the one between the plan view and the machine view: dragged to give the panes more or less width.
    SplitLeft,
    SplitRight,
}

/// A number that a stepper changes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Field {
    Columns,
    Rows,
    SpacingX,
    SpacingY,
    TableW,
    TableD,
    TabCount,
    TabWidth,
    FillTool,
    LevCols,
    LevRows,
    /// The window of the bar of the tool changer: the first and the last tool (X, Y, Z), the number of places, the lengths and the way in.
    BarFx,
    BarFy,
    BarFz,
    BarLx,
    BarLy,
    BarLz,
    BarN,
    BarToolLen,
    BarRing,
    BarClear,
    BarApproach,
}

/// What the file browser is asked for when it opens from the Connection window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MachinePick {
    /// A place and a name to save the copy of the whole machine file at.
    Save,
    /// The copy of the whole machine file that comes back.
    Back,
    /// A place and a name to save the whole configuration at.
    SaveAll,
    /// The configuration file that comes back.
    BackAll,
}

/// A window on top of the viewer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Modal {
    About,
    Open,
    Panel,
    Settings,
    Connection,
    Board,
    Tools,
    /// The machines and stations of the server, followed at once.
    Fleet,
    /// A job that was left in the middle: go on or leave it.
    Resume,
    /// The catalogue of drills and mills.
    Catalogue,
    /// The node of the drill head: its link, its camera and what it reads.
    Head,
    /// The quality check of the work through the camera of the drill head.
    Inspect,
    /// The tolerances of the quality check.
    InspectTune,
    /// The slots of the tool changer and what goes in each, before a job starts and when the rack has to be loaded again.
    Rack,
    /// The bar of the tool changer: where its first and its last tool are.
    Bar,
    /// The place of each tool of the job in the bar of the tool changer.
    Slots,
    /// The report of the job: pieces, holes, tools, time and warnings, to copy.
    Report,
    /// The update of the program from the releases of GitHub.
    Update,
    /// The number format of the drill files that declare none.
    DrillFormat,
    /// A hole, a line or a text added by hand.
    Add,
    /// The spindle by hand and the try of the tool changer.
    Hand,
    /// Unsaved changes would be lost: discard them or not.
    Discard,
    /// The window is closing over a job: stop it and leave, or keep working.
    LeaveJob,
}

/// Writes a file whole beside the old one and renames it over it, keeping the old one as `.bak`: a cut in the middle never leaves half a file.
fn write_whole(path: &Path, old: &str, text: &str) -> std::io::Result<()> {
    if !old.is_empty() {
        std::fs::write(path.with_extension("cfg.bak"), old)?;
    }
    let tmp = path.with_extension("cfg.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)
}

/// A text box of the Connection window.
#[derive(Debug, Clone, Copy, PartialEq)]
enum ConnField {
    Rs232,
    Usb,
    NodeAddr,
    NodeToken,
    ServerAddr,
    ServerToken,
    ServerMachine,
}

/// How the copies of a panel are placed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PanelMode {
    /// The spacing is the distance from the start of one board to the start of the next.
    Pitch,
    /// The spacing is the empty space between the boards.
    Gap,
    /// As many copies as fit in the table, with the empty space between them.
    Fit,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PanelCfg {
    pub columns: u32,
    pub rows: u32,
    pub spacing: (f64, f64),
    pub mode: PanelMode,
    /// The outside of the panel is routed with tabs, how many on each side, how wide, and where.
    pub tabs_on: bool,
    pub tab_count: u32,
    pub tab_width: f64,
    pub tab_place: TabPlacement,
    /// The diameter of the tool of the fill, in mm; two lines of the fill are half of it apart.
    pub fill_tool_mm: f64,
}

impl PanelCfg {
    /// The tabs of the panel, when they are asked for.
    pub(crate) fn tabs(&self) -> Option<Tabs> {
        self.tabs_on.then_some(Tabs {
            per_side: self.tab_count,
            width_mm: self.tab_width,
            placement: self.tab_place,
        })
    }
}

impl Default for PanelCfg {
    fn default() -> Self {
        PanelCfg {
            columns: 1,
            rows: 1,
            spacing: (5.0, 5.0),
            mode: PanelMode::Gap,
            tabs_on: false,
            tab_count: 2,
            tab_width: 3.0,
            tab_place: TabPlacement::Even,
            fill_tool_mm: 1.0,
        }
    }
}

/// Zoom and shift of the plan view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Nav2 {
    pub zoom: f32,
    pub pan: (f32, f32),
    /// A point of the table the view is centred on (the tool that works, or the work of a tool); the pan is added to it.
    pub focus: Option<(f64, f64)>,
}

/// Turn, zoom and shift of the 3D view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Nav3 {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub pan: (f32, f32),
    /// A point of the table the view is centred on (the middle of the work); the pan is added to it. `None`: the whole machine is centred.
    pub focus: Option<(f64, f64)>,
}

impl Default for Nav2 {
    fn default() -> Self {
        Nav2 {
            zoom: 1.0,
            pan: (0.0, 0.0),
            focus: None,
        }
    }
}

impl Default for Nav3 {
    fn default() -> Self {
        Nav3 {
            yaw: 0.0,
            pitch: 30.0,
            zoom: 1.0,
            pan: (0.0, 0.0),
            focus: None,
        }
    }
}

pub(super) fn is_job(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".zip") || eh3d_archive::kind_of(name) != Kind::Other
}

/// The side of the handle of the emergency button, and how far its middle is from the middle of the button: clear of the button and of its plate.
pub(crate) const ESTOP_GRIP: f32 = 48.0;
pub(crate) const ESTOP_GRIP_OFF: f32 = 82.0;

/// The middle of the handle of an emergency button at `pos`: at its left, or at its right when the button is against the left edge.
pub(crate) fn estop_grip_at(pos: (f32, f32)) -> (f32, f32) {
    let (x, y) = estop_inside(pos);
    let left = x - ESTOP_GRIP_OFF;
    if left >= ESTOP_GRIP / 2.0 {
        (left, y)
    } else {
        (x + ESTOP_GRIP_OFF, y)
    }
}

/// How far the centre of the emergency button stays from the edges of the window (the plate and its halo are about this wide).
pub(crate) const ESTOP_MARGIN: f32 = 58.0;

/// The place of the emergency button brought inside the window: any point of the board the window is drawn on, whole button in view, on a narrow
/// window as on a wide one (the board is wider the wider the window is).
pub(crate) fn estop_inside(pos: (f32, f32)) -> (f32, f32) {
    let (w, h) = (design_w(), DESIGN_H);
    let fit = |v: f32, max: f32| {
        if v.is_finite() {
            v.clamp(ESTOP_MARGIN, (max - ESTOP_MARGIN).max(ESTOP_MARGIN))
        } else {
            ESTOP_MARGIN
        }
    };
    (fit(pos.0, w), fit(pos.1, h))
}

/// Breaks a text into lines of about `max` characters (at spaces; a text without spaces, as the Chinese and the Japanese, at any letter).
pub(crate) fn wrap(s: &str, max: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    if s.contains(' ') {
        for w in s.split(' ') {
            if !cur.is_empty() && cur.chars().count() + 1 + w.chars().count() > max {
                lines.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(w);
        }
    } else {
        for c in s.chars() {
            if cur.chars().count() >= max / 2 {
                lines.push(std::mem::take(&mut cur));
            }
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

impl<'a> Cv<'a> {
    /// A small button with a border: filled when it is the one in use. It brightens under the pointer, with a line of light on its top edge,
    /// and sinks a little when it is pressed.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn chip(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, on: bool, act: Act) {
        let rect = self.rect(x, y, w, h);
        let (hover, down) = self.touch(rect);
        let r = if self.t.corner == Corner::Square {
            0.0
        } else {
            8.0 * self.u
        };
        let base = if on {
            col(self.t.accent)
        } else {
            col(self.t.panel_raised)
        };
        let fill = if down {
            shade(base, 0.8)
        } else if hover {
            if on {
                shade(base, 1.12)
            } else {
                // a button that is not in use takes a trace of the accent colour under the pointer
                let a = col(self.t.accent);
                Color32::from_rgb(
                    ((base.r() as u16 * 3 + a.r() as u16) / 4) as u8,
                    ((base.g() as u16 * 3 + a.g() as u16) / 4) as u8,
                    ((base.b() as u16 * 3 + a.b() as u16) / 4) as u8,
                )
            }
        } else {
            base
        };
        self.raised(rect, r, fill, hover, down);
        let ink = if on {
            col(self.t.background.0)
        } else {
            col(self.t.text)
        };
        self.text_fit(
            x + w / 2.0,
            y + h / 2.0 + 6.0 + if down { 2.0 } else { 0.0 },
            Align2::CENTER_BOTTOM,
            label,
            14.0,
            ink,
            w - 14.0,
        );
        self.hits.push((rect, act));
    }

    /// The same canvas on another painter (one that cuts at the edge of a view).
    pub(crate) fn with_painter<'b>(&self, p: &'b egui::Painter) -> Cv<'b>
    where
        'a: 'b,
    {
        Cv {
            p,
            o: self.o,
            u: self.u,
            t: self.t,
            hits: Vec::new(),
            zones: Vec::new(),
            combos: Vec::new(),
            bars: Vec::new(),
            first_card: None,
            running: self.running,
            time: self.time,
            modal_from: 0,
            pointer: self.pointer,
            down: self.down,
        }
    }
}

impl App {
    // ------------------------------------------------------------------------------------------ opening files

    /// Opens what the extension says it is: a job archive, a drilling file or a routing file.
    pub(crate) fn open_path(&mut self, path: &Path) {
        if self.open_refused() {
            return;
        }
        let name_low = path
            .file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        let zip = name_low.ends_with(".zip");
        let kind = eh3d_archive::kind_of(&name_low);
        if self.ask_before_opening(
            zip || kind == Kind::Drill,
            zip || kind == Kind::Route,
            super::care::Pending::Open(path.to_path_buf()),
        ) {
            return;
        }
        // a new file: the board follows its work again
        self.start_at.clear();
        self.board_frozen = None;
        self.move_design = false;
        crate::applog::info("file", format!("opening {}", path.display()));
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if name.to_ascii_lowercase().ends_with(".zip") {
            self.open_zip(path);
        } else {
            match eh3d_archive::kind_of(&name) {
                Kind::Drill => {
                    self.archive = None;
                    self.load_drill(path);
                }
                Kind::Route => {
                    self.archive = None;
                    self.load_route(path);
                }
                Kind::Other => {
                    self.message = Some(format!("{name}: {}", self.tr(Text::DropHint)));
                    return;
                }
            }
        }
        if let Some(d) = path.parent() {
            self.last_dir = d.to_path_buf();
        }
        self.settings.remember_recent(&path.to_string_lossy());
        self.remember_settings();
        self.refit_table();
        self.apply_panel();
    }

    /// Several files chosen together: the drilling files make one drilling job and the routing files one routing job (the tools are numbered by their diameter),
    /// and the window of the tools opens once over them.
    pub(crate) fn open_many(&mut self, paths: &[PathBuf]) {
        if self.open_refused()
            || self.ask_before_opening(true, true, super::care::Pending::OpenMany(paths.to_vec()))
        {
            return;
        }
        let mut drills: Vec<&PathBuf> = Vec::new();
        let mut routes: Vec<&PathBuf> = Vec::new();
        let mut others: Vec<&PathBuf> = Vec::new();
        for p in paths {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if name.to_ascii_lowercase().ends_with(".zip") {
                others.push(p);
                continue;
            }
            match eh3d_archive::kind_of(&name) {
                Kind::Drill => drills.push(p),
                Kind::Route => routes.push(p),
                Kind::Other => others.push(p),
            }
        }
        for (list, drill) in [(drills, true), (routes, false)] {
            match list.as_slice() {
                [] => {}
                [one] => self.open_path(one),
                many => {
                    if let Some(merged) = self.merge_sources(many, drill) {
                        self.open_path(&merged);
                        // the file of the work folder is not one to remember: the files chosen are
                        let merged_text = merged.to_string_lossy().to_string();
                        self.settings.recent.retain(|r| *r != merged_text);
                        for p in many.iter().rev() {
                            self.settings.remember_recent(&p.to_string_lossy());
                        }
                        self.remember_settings();
                    }
                }
            }
        }
        if let Some(first) = others.first() {
            self.open_path(first);
        }
        let holds_work = !self.drill.scene.holes.is_empty() || !self.route.scene.paths.is_empty();
        if self.settings.tools_on_open && holds_work && self.message.is_none() {
            self.show_modal(Modal::Tools);
        }
    }

    /// Says that a file is not taken because not all of it is read: the reason of the reader, or the words for the lines of a drilling file that are not holes.
    pub(crate) fn say_not_whole(&mut self, path: &Path, why: Option<String>) {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        // a drill file with no declared format and no choice is said as that, with how to choose
        let format = (self.drill.engine.drill_format().is_none()
            && jobs::read_latin1(path).is_ok_and(|t| {
                eh3d_drillpro::ncd::parse_as(&t, None)
                    .is_err_and(|e| e.code.id() == "EH3D-FORMATS-014")
            }))
        .then(|| eh3d_drillpro::drill_format::help(super::drill_lang(self.lang)));
        let why = why.or(format).unwrap_or_else(|| {
            eh3d_drillpro::texts::tr(
                super::drill_lang(self.lang),
                eh3d_drillpro::texts::Text::IgnoredLines,
            )
            .to_string()
        });
        crate::applog::info("file", format!("{name}: not taken: {why}"));
        self.message = Some(format!("{name}: {why}"));
    }

    /// Takes a choice of the format window (the first entry is no format). A format that was asked for a refused file reads it again; one that cannot read it is
    /// not kept. A drill file that is open is read again too, so what is drawn and what the machine would do stay the same.
    pub(crate) fn choose_drill_format(&mut self, place: usize) {
        // the open file is read again with the format chosen
        if self.restart_blocks() || self.open_refused() {
            return;
        }
        let before = self.drill.engine.drill_format();
        let chosen = eh3d_drillpro::drill_format::choices(before)
            .get(place)
            .copied()
            .flatten();
        let mut files = std::mem::take(&mut self.format_ask);
        self.modal = None;
        if files.is_empty() {
            let open = self.drill_path.clone();
            files.extend(open.filter(|_| !self.drill.scene.holes.is_empty()));
        } else if chosen.is_none() {
            return;
        }
        let mut kept = self.drill.engine.choose_drill_format(chosen);
        let again = files.clone();
        match files.as_slice() {
            [] => {}
            [one] => self.open_path(one),
            many => self.open_many(many),
        }
        if !self.format_ask.is_empty() || self.drill.engine.format_refused() {
            // the choice does not read the file: the one that was in use comes back and the person is asked again
            let why = self.message.clone();
            kept = self.drill.engine.choose_drill_format(before);
            self.message = why;
            self.format_ask = again;
            self.show_modal(Modal::DrillFormat);
        }
        if let Err(e) = kept {
            self.message = Some(e);
        }
    }

    /// The window that asks for the number format: no format is marked unless one is already kept.
    pub(super) fn paint_drill_format(&self, cv: &mut Cv) {
        use eh3d_drillpro::drill_format::{choices, how_to_choose, label, wrap};
        use eh3d_drillpro::texts::{tr, Text as D};
        let t = cv.t.clone();
        let lang = super::drill_lang(self.lang);
        let (x, y) = self.modal_card(cv, tr(lang, D::FormatTitle), 560.0);
        let files: Vec<String> = self
            .format_ask
            .iter()
            .filter_map(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .collect();
        cv.text(
            x + 30.0,
            y + 90.0,
            Align2::LEFT_BOTTOM,
            &files.join(", "),
            17.0,
            col(t.accent),
        );
        for (i, line) in wrap(how_to_choose(lang.code()), 64).iter().enumerate() {
            cv.text(
                x + 30.0,
                y + 124.0 + i as f32 * 24.0,
                Align2::LEFT_BOTTOM,
                line,
                16.0,
                col(t.text),
            );
        }
        let current = self.drill.engine.drill_format();
        for (i, choice) in choices(current).into_iter().enumerate().take(9) {
            let (column, row) = ((i % 3) as f32, (i / 3) as f32);
            cv.chip(
                x + 30.0 + column * 230.0,
                y + 310.0 + row * 54.0,
                218.0,
                44.0,
                &label(lang, choice),
                choice.is_some() && choice == current,
                Act::DrillFormat(i as u8),
            );
        }
        cv.text(
            x + 30.0,
            y + 478.0,
            Align2::LEFT_BOTTOM,
            tr(lang, D::FormatKept),
            14.0,
            col(t.dim),
        );
        cv.chip(
            x + 540.0,
            y + 494.0,
            170.0,
            44.0,
            self.tr(Text::Close),
            true,
            Act::CloseModal,
        );
    }

    /// The files of one kind written as one file in the work folder.
    fn merge_sources(&mut self, files: &[&PathBuf], drill: bool) -> Option<PathBuf> {
        let dir = self.archive_dir.join("merged");
        std::fs::create_dir_all(&dir).ok()?;
        let first = files.first()?.file_stem()?.to_string_lossy().to_string();
        let out = dir.join(format!(
            "{first}+{}.{}",
            files.len() - 1,
            if drill { "ncd" } else { "plt" }
        ));
        let text = if drill {
            let mut parsed = Vec::new();
            for p in files {
                let Some(file) = jobs::read_latin1(p)
                    .ok()
                    .and_then(|t| jobs::whole_drill_as(&t, self.drill.engine.drill_format()))
                else {
                    self.say_not_whole(p, None);
                    return None;
                };
                parsed.push(file);
            }
            merged_drill_text(&parsed)?
        } else {
            let mut plot = eh3d_routepro::hpgl::Plot::default();
            for p in files {
                let t = jobs::read_latin1(p).ok()?;
                if let Some(why) = jobs::unread_plot(&t) {
                    self.say_not_whole(p, Some(why));
                    return None;
                }
                plot.paths
                    .extend(eh3d_routepro::hpgl::parse_with(&t, self.route_segments()).paths);
            }
            let rot = super::view2d::Rotation::new((0.0, 0.0, 1.0, 1.0), 0);
            super::view2d::rotated_plot_text(&plot, &rot)
        };
        std::fs::write(&out, text).ok()?;
        Some(out)
    }

    /// A file the person chose (not one named on the command line): it is opened and, when it holds work and the setting says so, the window of the tools
    /// opens over it, as the classic programs show the tools of a file after loading it.
    pub(crate) fn open_path_asking(&mut self, path: &Path) {
        self.open_path(path);
        if self.modal == Some(Modal::Discard) {
            return;
        }
        let holds_work = !self.drill.scene.holes.is_empty() || !self.route.scene.paths.is_empty();
        if self.settings.tools_on_open && holds_work && self.message.is_none() {
            self.show_modal(Modal::Tools);
        }
    }

    pub(crate) fn show_modal(&mut self, m: Modal) {
        // Ctrl+O and the Open button: the window does not come up over a job, and Esc stays the stop of it
        if m == Modal::Open && self.open_refused() {
            return;
        }
        if m == Modal::Connection {
            self.conn_open = true;
        }
        self.saved = false;
        self.modal_off = (0.0, 0.0);
        if m == Modal::Tools {
            self.tools_win_scroll = 0;
        }
        if m == Modal::Open {
            // any other way into the file browser opens a job
            self.machine_pick = None;
            self.browser = Some(self.new_browser());
        }
        if m == Modal::Catalogue {
            self.cat_target = None;
        }
        if m == Modal::Connection {
            self.refresh_ports();
        }
        if m == Modal::Slots {
            self.slots_recall();
        }
        if m == Modal::Report {
            self.report_open();
        }
        if m == Modal::Add {
            self.add_defaults();
        }
        if m == Modal::Hand {
            self.hand.ask = None;
            self.hand.note = None;
        }
        self.modal = Some(m);
    }

    /// Looks for the serial ports of the system; a link by RS-232 or by USB with no port chosen (or one that is gone) takes the first one.
    pub(crate) fn refresh_ports(&mut self) {
        self.com_ports = eh3d_drillpro::protocol::serial::SerialTransport::available();
        self.com_ports.sort_by_key(|p| {
            let n: String = p.chars().filter(|c| c.is_ascii_digit()).collect();
            (p.len().min(4), n.parse::<u32>().unwrap_or(0), p.clone())
        });
        let first = self.com_ports.first().cloned();
        let slot = match self.conn.kind {
            LinkKind::Rs232 => Some(&mut self.conn.rs232_port),
            LinkKind::Usb => Some(&mut self.conn.usb_port),
            _ => None,
        };
        if let (Some(slot), Some(first)) = (slot, first) {
            if slot.trim().is_empty() {
                *slot = first;
                self.saved = false;
            }
        }
    }

    /// A click on a port of the list.
    pub(crate) fn pick_port(&mut self, i: usize) {
        let Some(p) = self.com_ports.get(i).cloned() else {
            return;
        };
        match self.conn.kind {
            LinkKind::Rs232 => self.conn.rs232_port = p,
            LinkKind::Usb => self.conn.usb_port = p,
            _ => {}
        }
        self.saved = false;
        self.conn_result = None;
    }

    // ------------------------------------------------------------------------------------------ panelization

    /// The size of the board (both files together), where it starts on the table.
    pub(super) fn board(&self) -> Option<(f64, f64, f64, f64)> {
        let mut all = self.drill.base.clone();
        all.overlay(&self.route.base);
        all.bounds()
    }

    /// The columns, the rows and the distance between copies, as the mode and the spacing say.
    pub(crate) fn panel_plan(&self) -> (u32, u32, (f64, f64)) {
        let (columns, rows, pitch) = self.panel_asked();
        let items = self.drill.base.holes.len()
            + self
                .route
                .base
                .paths
                .iter()
                .map(|p| p.points.len())
                .sum::<usize>();
        let (columns, rows) = crate::recovery::capped_copies(columns, rows, items);
        (columns, rows, pitch)
    }

    /// Where the piece that the panel repeats starts, and its size.
    fn panel_piece(&self) -> ((f64, f64), (f64, f64)) {
        let c = self.panel;
        // a copy is a whole board (the size chosen, or the design with its margin): the copies are a board and the gap apart, so the panel is as wide as the boards
        // and the gaps it is made of, and the board that the views draw for one copy never overlaps the next
        let (x0, y0, x1, y1) = self
            .board_rect()
            .or_else(|| self.board())
            .unwrap_or((0.0, 0.0, 0.0, 0.0));
        // a board that cannot be put twice on the table along an axis is the sheet that the panel is cut from, not the piece that repeats: its copies are the design
        // (with its margin) and the gap apart, inside the sheet; a board that can be repeated is the copy
        let design = self
            .design_rect()
            .map_or((x1 - x0, y1 - y0), |d| (d.2 - d.0, d.3 - d.1));
        let repeats = |board: f64, own: f64, gap: f64, room: f64| {
            if board > own && 2.0 * board + gap > room {
                own
            } else {
                board
            }
        };
        let size = (
            repeats(x1 - x0, design.0, c.spacing.0, self.table.width_mm),
            repeats(y1 - y0, design.1, c.spacing.1, self.table.depth_mm),
        );
        ((x0, y0), size)
    }

    /// Whether the step of the panel is shorter than the piece along an axis with more than one copy, so that the copies overlap.
    pub(crate) fn panel_overlaps(&self) -> bool {
        let (columns, rows, pitch) = self.panel_plan();
        let (_, size) = self.panel_piece();
        (columns > 1 && pitch.0 < size.0 - 1e-6) || (rows > 1 && pitch.1 < size.1 - 1e-6)
    }

    /// The panel as the window asks for it, before it is cut down to what can be made.
    fn panel_asked(&self) -> (u32, u32, (f64, f64)) {
        let c = self.panel;
        let ((x0, y0), size) = self.panel_piece();
        match c.mode {
            PanelMode::Pitch => (c.columns, c.rows, c.spacing),
            PanelMode::Gap => (
                c.columns,
                c.rows,
                (size.0 + c.spacing.0, size.1 + c.spacing.1),
            ),
            PanelMode::Fit => {
                let pitch = (size.0 + c.spacing.0, size.1 + c.spacing.1);
                let (cols, rows) = Scene::panel_fit(
                    (x0, y0),
                    size,
                    (self.table.width_mm, self.table.depth_mm),
                    pitch,
                );
                (cols, rows, pitch)
            }
        }
    }

    /// The copies of the panel are drawn and the job will make them.
    pub(crate) fn apply_panel(&mut self) {
        let (c, r, pitch) = self.panel_plan();
        let (asked_c, asked_r, _) = self.panel_asked();
        if (asked_c, asked_r) != (c, r) {
            self.message = Some(edit::capped_words(self.lang, c, r));
        } else if self.panel_overlaps() {
            self.message = Some(crate::care_text::panel_overlap(self.lang).to_string());
        }
        let many = c * r > 1;
        let before = self.panel_applied;
        self.panel_applied = many.then_some((c, r, pitch));
        let table = self.table;
        for side in [&mut self.drill, &mut self.route] {
            side.scene = if many {
                side.base.panelized(c, r, pitch)
            } else {
                side.base.clone()
            };
            side.scene.table = table;
            side.last_done = 0;
        }
        // the outside of each board, routed with tabs: that path is cut into the pieces between them (the pockets and slots inside stay whole)
        if let Some(tabs) = self.panel.tabs() {
            let outer = {
                let refs: Vec<&[(f64, f64)]> = self
                    .route
                    .scene
                    .paths
                    .iter()
                    .map(|p| p.points.as_slice())
                    .collect();
                eh3d_drillpro::job::outer_paths(&refs)
            };
            let cut: Vec<eh3d_view::scene::Path> = self
                .route
                .scene
                .paths
                .iter()
                .zip(outer)
                .flat_map(|(p, is_outer)| {
                    let pieces = if is_outer {
                        eh3d_drillpro::job::cut_tabs(&p.points, &tabs)
                    } else {
                        vec![p.points.clone()]
                    };
                    pieces
                        .into_iter()
                        .map(|points| eh3d_view::scene::Path {
                            points,
                            ..p.clone()
                        })
                        .collect::<Vec<_>>()
                })
                .collect();
            self.route.scene.paths = cut;
        }
        // the copies of a panel change where the middle of the work is: both views go back to it
        if before != self.panel_applied {
            self.center_on_work();
        }
    }

    pub(crate) fn adjust(&mut self, f: Field, d: f32) {
        if self.design_locked()
            && matches!(
                f,
                Field::Columns
                    | Field::Rows
                    | Field::SpacingX
                    | Field::SpacingY
                    | Field::TabCount
                    | Field::TabWidth
                    | Field::FillTool
            )
        {
            return;
        }
        let d = d as f64;
        // the steps are in the units on the screen
        let dl = self.len_from_display(d);
        self.saved = false;
        match f {
            Field::BarN => {
                self.bar_adjust(f, d);
                return;
            }
            Field::BarFx
            | Field::BarFy
            | Field::BarFz
            | Field::BarLx
            | Field::BarLy
            | Field::BarLz
            | Field::BarToolLen
            | Field::BarRing
            | Field::BarClear
            | Field::BarApproach => {
                self.bar_adjust(f, dl);
                return;
            }
            Field::Columns => {
                self.panel.columns = (self.panel.columns as f64 + d).clamp(1.0, 99.0) as u32
            }
            Field::Rows => self.panel.rows = (self.panel.rows as f64 + d).clamp(1.0, 99.0) as u32,
            Field::SpacingX => {
                self.panel.spacing.0 = (self.panel.spacing.0 + dl).clamp(0.0, 5000.0)
            }
            Field::SpacingY => {
                self.panel.spacing.1 = (self.panel.spacing.1 + dl).clamp(0.0, 5000.0)
            }
            Field::LevCols => {
                self.level_reset(
                    (self.level.cols as f64 + d).max(2.0) as usize,
                    self.level.rows,
                );
                return;
            }
            Field::LevRows => {
                self.level_reset(
                    self.level.cols,
                    (self.level.rows as f64 + d).max(2.0) as usize,
                );
                return;
            }
            Field::TabCount => {
                self.panel.tab_count = (self.panel.tab_count as f64 + d).clamp(1.0, 20.0) as u32
            }
            Field::TabWidth => self.panel.tab_width = (self.panel.tab_width + dl).clamp(0.5, 50.0),
            Field::FillTool => {
                // the width of the fill on the table stays what it was made with
                if !self.fill_on {
                    let next = ((self.panel.fill_tool_mm + d) * 10.0).round() / 10.0;
                    self.panel.fill_tool_mm = next.clamp(0.1, 20.0);
                }
                return;
            }
            Field::TableW | Field::TableD => {
                let (w, h) = (self.table.width_mm, self.table.depth_mm);
                let new = if f == Field::TableW {
                    ((w + dl).clamp(50.0, 3000.0), h)
                } else {
                    (w, (h + dl).clamp(50.0, 3000.0))
                };
                for side in [&mut self.drill, &mut self.route] {
                    if let Some(s) = side.engine.settings_mut() {
                        s.clip_mm = new;
                    }
                    side.engine.settings_changed();
                }
                self.table = Table::new(new.0, new.1);
                self.drill.scene.table = self.table;
                self.route.scene.table = self.table;
            }
        }
        self.apply_panel();
    }

    // ------------------------------------------------------------------------------------------ the connection

    /// The text boxes of the Connection window, over the card (the canvas has no text boxes of its own).
    pub(super) fn connection_fields(&mut self, ctx: &egui::Context) {
        let u = self.ui_scale;
        let rows: Vec<(Text, ConnField)> = match self.conn.kind {
            LinkKind::Demo => vec![],
            LinkKind::Rs232 => vec![(Text::ConnPort, ConnField::Rs232)],
            LinkKind::Usb => vec![(Text::ConnPort, ConnField::Usb)],
            LinkKind::Node => vec![
                (Text::ConnAddress, ConnField::NodeAddr),
                (Text::ConnToken, ConnField::NodeToken),
            ],
            LinkKind::Server => vec![
                (Text::ConnAddress, ConnField::ServerAddr),
                (Text::ConnToken, ConnField::ServerToken),
                (Text::ConnMachine, ConnField::ServerMachine),
            ],
        };
        for (i, (_, f)) in rows.into_iter().enumerate() {
            let pos = Pos2::new(
                self.ui_origin.x + 700.0 * u,
                self.ui_origin.y + (130.0 + 214.0 + i as f32 * 62.0) * u,
            );
            let secret = matches!(f, ConnField::NodeToken | ConnField::ServerToken);
            let buf = match f {
                ConnField::Rs232 => &mut self.conn.rs232_port,
                ConnField::Usb => &mut self.conn.usb_port,
                ConnField::NodeAddr => &mut self.conn.node_address,
                ConnField::NodeToken => &mut self.conn.node_token,
                ConnField::ServerAddr => &mut self.conn.server_address,
                ConnField::ServerToken => &mut self.conn.server_token,
                ConnField::ServerMachine => &mut self.conn.server_machine,
            };
            egui::Area::new(egui::Id::unique(("conn-field", i)))
                .fixed_pos(pos)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    let r = super::look::text_box(
                        ui,
                        egui::TextEdit::singleline(buf)
                            .desired_width(430.0 * u)
                            .font(FontId::proportional(18.0 * u))
                            .password(secret),
                    );
                    if r.changed() {
                        self.saved = false;
                        self.conn_result = None;
                    }
                });
        }
    }

    /// Tries to open the link with the values of the window (in another thread: a node that does not answer takes its time).
    pub(super) fn conn_test(&mut self) {
        use eh3d_drillpro::runner::TeachState;
        if self.job_in_hand()
            || self.jog_ui.live
            || self.hand_busy()
            || matches!(
                self.drill.engine.teach_state(),
                Some(TeachState::Homing | TeachState::Ready)
            )
        {
            self.message = Some(crate::care_text::link_in_use(self.lang).to_string());
            return;
        }
        let c = self.conn.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        crate::applog::info("connection", format!("testing the link: {}", c.describe()));
        std::thread::spawn(move || {
            let _t = crate::applog::thread_guard("connection-test");
            let r = c.open().map(|_| ()).map_err(|e| e.to_string());
            match &r {
                Ok(()) => crate::applog::info("connection", "test: the link opened"),
                Err(e) => {
                    crate::applog::warn("connection", format!("test: the link did not open: {e}"))
                }
            }
            let _ = tx.send(r);
        });
        self.conn_rx = Some(rx);
        self.conn_result = None;
    }

    /// The machine files get the connection of the window; both programs use it from now on.
    pub(super) fn conn_save(&mut self) {
        if self.job_busy() {
            self.message = Some(crate::care_text::job_holds(self.lang).to_string());
            return;
        }
        // the whole file was brought back and the program has not started again: what is in the window would write over it
        if self.restart_blocks() {
            return;
        }
        if self.machine_restart {
            self.message = Some(crate::machinefile_text::restart_first(self.lang).to_string());
            return;
        }
        // a fingerprint that is not one would make every program refuse the whole machine file
        match eh3d_drillpro::protocol::connection::head_certificate_value(
            &self.conn.head_certificate,
        ) {
            Some(certificate) => self.conn.head_certificate = certificate,
            None => {
                self.saved = false;
                self.message = Some(crate::care_text::certificate_invalid(self.lang).to_string());
                return;
            }
        }
        self.drill.engine.set_connection(self.conn.clone());
        self.route.engine.set_connection(self.conn.clone());
        self.connection = self.conn.describe();
        // only a file that is not there is an empty one: what cannot be read is not written over
        let old = match std::fs::read_to_string(&self.conn_path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => {
                crate::applog::error("connection", format!("the machine file was not read: {e}"));
                self.saved = false;
                self.message = Some(format!(
                    "{} {} ({e})",
                    crate::care_text::not_saved_unreadable(self.lang),
                    self.conn_path.display()
                ));
                return;
            }
        };
        let text = crate::link::update(&old, &crate::link::pairs(&self.conn));
        if let Some(dir) = self.conn_path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        match write_whole(&self.conn_path, &old, &text) {
            Ok(()) => {
                crate::applog::info(
                    "connection",
                    format!(
                        "connection saved to {}: {}",
                        self.conn_path.display(),
                        self.connection
                    ),
                );
                self.saved = true;
                self.message = None;
            }
            Err(e) => {
                crate::applog::error(
                    "connection",
                    format!("cannot write {}: {e}", self.conn_path.display()),
                );
                self.message = Some(format!("{}: {e}", self.conn_path.display()))
            }
        }
    }

    /// Where the copy of the whole machine file is kept: beside it, so that a person can take it to another computer.
    pub(crate) fn machine_copy_path(&self) -> PathBuf {
        self.conn_path.with_file_name("machine_copy.cfg")
    }

    /// Saves a copy of the whole machine file beside it (the file is checked first and the copy is written only if it is a machine file).
    #[cfg(test)]
    pub(crate) fn machine_copy(&mut self) {
        let to = self.machine_copy_path();
        self.machine_copy_to(&to);
    }

    /// Saves a copy of the whole machine file at the place that was chosen. A file that is already there is replaced only if it is a machine file.
    pub(crate) fn machine_copy_to(&mut self, to: &Path) {
        if self.job_busy() {
            self.message = Some(crate::care_text::job_holds(self.lang).to_string());
            return;
        }
        let to = to.to_path_buf();
        self.machine_note = Some(
            match crate::machinefile::export_chosen(&self.conn_path, &to) {
                Ok(keys) => {
                    crate::applog::info(
                        "settings",
                        format!(
                            "a copy of {} was saved to {}",
                            self.conn_path.display(),
                            to.display()
                        ),
                    );
                    (
                        true,
                        crate::machinefile_text::copied(self.lang, keys, &to.display().to_string()),
                    )
                }
                Err(e) => {
                    crate::applog::error(
                        "settings",
                        format!("the machine file was not copied: {e}"),
                    );
                    (false, crate::machinefile_text::refused(self.lang, &e))
                }
            },
        );
    }

    /// Brings the copy back as the machine file: checked first, the file that was there kept as `.bak`. The values in the window are not changed (the
    /// connection is read again at the next start), and the settings are not saved until then, so that they cannot write over what came back.
    #[cfg(test)]
    pub(crate) fn machine_back(&mut self) {
        let from = self.machine_copy_path();
        self.machine_back_from(&from);
    }

    /// Brings back the copy that was chosen (the same checks and the same `.bak`).
    pub(crate) fn machine_back_from(&mut self, from: &Path) {
        if self.open_refused() {
            return;
        }
        let from = from.to_path_buf();
        self.machine_note = Some(match crate::machinefile::import(&from, &self.conn_path) {
            Ok(keys) => {
                crate::applog::info(
                    "settings",
                    format!(
                        "the machine file {} was replaced by {}",
                        self.conn_path.display(),
                        from.display()
                    ),
                );
                self.machine_restart = true;
                (true, crate::machinefile_text::brought_back(self.lang, keys))
            }
            Err(e) => {
                crate::applog::error("settings", format!("the copy was not brought back: {e}"));
                (false, crate::machinefile_text::refused(self.lang, &e))
            }
        });
    }

    /// Where every file of the configuration lives.
    pub(crate) fn config_places(&self) -> crate::configbundle::Places {
        crate::configbundle::places(
            &self.conn_path,
            &self.drill_dir,
            &self.route_dir,
            &self.settings_path,
        )
    }

    /// Saves the whole configuration, as it is on disk, into one file at the place that was chosen.
    pub(crate) fn all_copy_to(&mut self, to: &Path) {
        if self.job_busy() {
            self.message = Some(crate::care_text::job_holds(self.lang).to_string());
            return;
        }
        if !self.restart_blocks() {
            self.remember_settings();
        }
        self.machine_note = Some(
            match crate::configbundle::export(&self.config_places(), to) {
                Ok(files) => {
                    let to = to.display().to_string();
                    crate::applog::info("settings", format!("the configuration was saved to {to}"));
                    (
                        true,
                        crate::machinefile_text::all_copied(self.lang, files, &to),
                    )
                }
                Err(e) => {
                    crate::applog::error(
                        "settings",
                        format!("the configuration was not saved: {e}"),
                    );
                    (false, crate::machinefile_text::refused(self.lang, &e))
                }
            },
        );
    }

    /// Brings the whole configuration back. Nothing of what the window holds is saved and no job starts until the program starts again.
    pub(crate) fn all_back_from(&mut self, from: &Path) {
        if self.open_refused() {
            return;
        }
        self.machine_note = Some(
            match crate::configbundle::import(from, &self.config_places()) {
                Ok(files) => {
                    crate::applog::info(
                        "settings",
                        format!("the configuration was brought back from {}", from.display()),
                    );
                    self.machine_restart = true;
                    self.all_restart = true;
                    (
                        true,
                        crate::machinefile_text::all_brought_back(self.lang, files),
                    )
                }
                Err(e) => {
                    crate::applog::error(
                        "settings",
                        format!("the configuration was not brought back: {e}"),
                    );
                    (false, crate::machinefile_text::refused(self.lang, &e))
                }
            },
        );
    }

    /// Says so, and returns true, when the whole configuration came back and the program has not started again.
    pub(crate) fn restart_blocks(&mut self) -> bool {
        if self.all_restart {
            self.message = Some(crate::machinefile_text::all_restart_first(self.lang).to_string());
        }
        self.all_restart
    }

    pub(crate) fn save_settings(&mut self) {
        if self.restart_blocks() {
            return;
        }
        if self.machine_restart {
            self.message = Some(crate::machinefile_text::restart_first(self.lang).to_string());
            return;
        }
        self.settle_conn_window(false);
        let a = self.drill.engine.save_config();
        let b = self.route.engine.save_config();
        match (a, b) {
            (Ok(_), Ok(_)) => {
                self.unsaved_machine = false;
                self.saved = true;
                self.message = None;
            }
            (Err(e), _) | (_, Err(e)) => {
                crate::applog::error(
                    "settings",
                    format!("cannot save the settings of the machine: {e}"),
                );
                self.message = Some(e)
            }
        }
        // the sounds and the connection go to the machine file
        if !self.job_busy() {
            self.conn_save();
        }
    }

    // ------------------------------------------------------------------------------------------ moving around the views

    pub(crate) fn zone_at(&self, pos: Pos2) -> Option<Zone> {
        if self.modal.is_some() {
            // the top strip of a window moves it; nothing else of the window is a zone
            return self
                .modal_drag
                .filter(|r| r.contains(pos))
                .map(|_| Zone::ModalMove);
        }
        self.zones
            .iter()
            .rev()
            .find(|(r, _)| r.contains(pos))
            .map(|(_, z)| *z)
    }

    /// A drag in design units: the plan view is moved, the 3D view is turned (or moved with Shift or the right button).
    pub(crate) fn drag(&mut self, z: Zone, d: (f32, f32), pan: bool) {
        match z {
            Zone::Plan => {
                let scale = self.plan_scale.get().max(1e-6);
                if self.move_board {
                    // the board goes where it is dragged: millimetres, with Y going up
                    self.shift_board(d.0 as f64 / scale, -(d.1 as f64) / scale);
                } else if self.move_design {
                    // only the design goes: the board and the table stay
                    self.shift_design(d.0 as f64 / scale, -(d.1 as f64) / scale);
                } else {
                    self.view2d.pan.0 += d.0;
                    self.view2d.pan.1 += d.1;
                }
            }
            Zone::ModalMove => {
                // the window stays on the canvas: at least a hand of it is always in view
                if let Some((x, y, w, _)) = self.modal_card {
                    let nx =
                        (self.modal_off.0 + d.0).clamp(-(x + w - 160.0), design_w() - 160.0 - x);
                    let ny = (self.modal_off.1 + d.1).clamp(-y + 70.0, DESIGN_H - 70.0 - y);
                    self.modal_off = (nx, ny);
                }
            }
            Zone::SplitLeft => {
                self.panes = crate::panes::drag_left(self.panes.0, self.panes.1, d.0);
            }
            Zone::SplitRight => {
                self.panes = crate::panes::drag_right(self.panes.0, self.panes.1, d.0);
            }
            Zone::Estop => self.move_estop(d),
            // a job that starts while the handle is held leaves the button where it is
            Zone::EstopGrip => {
                if !self.machine_at_work() {
                    self.move_estop(d);
                }
            }
            Zone::Jog => self.jog_drag(d),
            Zone::Machine => {
                if pan {
                    self.view3d.pan.0 += d.0;
                    self.view3d.pan.1 += d.1;
                } else {
                    self.view3d.yaw = (self.view3d.yaw + d.0 * 0.35).clamp(-40.0, 40.0);
                    self.view3d.pitch = (self.view3d.pitch + d.1 * 0.25).clamp(15.0, 60.0);
                }
            }
        }
    }

    fn move_estop(&mut self, d: (f32, f32)) {
        let (x, y) = self.settings.estop_pos;
        self.settings.estop_pos = estop_inside((x + d.0, y + d.1));
    }

    pub(crate) fn zoom(&mut self, z: Zone, scroll: f32) {
        let k = (scroll * 0.002).exp();
        match z {
            Zone::Plan => self.view2d.zoom = (self.view2d.zoom * k).clamp(0.3, 20.0),
            Zone::Machine => self.view3d.zoom = (self.view3d.zoom * k).clamp(0.3, 8.0),
            Zone::Estop
            | Zone::EstopGrip
            | Zone::Jog
            | Zone::ModalMove
            | Zone::SplitLeft
            | Zone::SplitRight => {}
        }
    }

    pub(crate) fn reset_view(&mut self, z: Zone) {
        match z {
            Zone::Plan => self.view2d = Nav2::default(),
            Zone::Machine => self.view3d = Nav3::default(),
            Zone::Estop | Zone::EstopGrip => {
                self.settings.estop_pos = crate::launcher::Settings::default().estop_pos
            }
            Zone::ModalMove => self.modal_off = (0.0, 0.0),
            // a double click on the panel is a quick pair of presses on its buttons: it never sends the panel anywhere
            Zone::Jog => {}
            Zone::SplitLeft | Zone::SplitRight => {
                self.panes = (crate::panes::DEFAULT_LEFT, crate::panes::DEFAULT_RIGHT);
                self.keep_panes();
            }
        }
    }

    /// Remembers the widths of the panes between runs.
    pub(crate) fn keep_panes(&mut self) {
        self.settings.pane_left = self.panes.0;
        self.settings.pane_right = self.panes.1;
        self.remember_settings();
    }

    // ------------------------------------------------------------------------------------------ the windows

    pub(super) fn modal_card(&self, cv: &mut Cv, title: &str, h: f32) -> (f32, f32) {
        let t = cv.t.clone();
        let (x, y, w) = (430.0, 130.0, 740.0);
        cv.p.rect_filled(
            Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(10_000.0, 10_000.0)),
            0.0,
            alpha(Color32::BLACK, 170),
        );
        cv.card(x, y, w, h, true, None);
        cv.title(x + 30.0, y + 44.0, title);
        cv.line(
            (x + 30.0, y + 56.0),
            (x + w - 30.0, y + 56.0),
            1.0,
            alpha(col(t.line), 120),
        );
        (x, y)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn stepper(
        &self,
        cv: &mut Cv,
        y: f32,
        label: &str,
        value: &str,
        f: Field,
        steps: [f32; 4],
        live: bool,
    ) {
        let t = cv.t.clone();
        let ink = if live { col(t.text) } else { col(t.dim) };
        cv.text(460.0, y + 32.0, Align2::LEFT_BOTTOM, label, 17.0, ink);
        let xs = [790.0, 850.0, 1020.0, 1080.0];
        for (x, s) in xs.into_iter().zip(steps) {
            cv.chip(
                x,
                y,
                54.0,
                42.0,
                &format!("{s:+}"),
                false,
                Act::Adjust(f, s),
            );
        }
        cv.text(960.0, y + 32.0, Align2::CENTER_BOTTOM, value, 22.0, ink);
        if live {
            // the value can be clicked and typed
            let r = cv.rect(900.0, y, 120.0, 42.0);
            cv.p.rect_stroke(
                r,
                6.0 * cv.u,
                Stroke::new(1.0 * cv.u, alpha(col(t.line), 70)),
                StrokeKind::Inside,
            );
            cv.hits
                .push((r, Act::Edit(EditTarget::Field(f), 905.0, y + 4.0, 110.0)));
        }
    }

    pub(super) fn paint_modal(&self, cv: &mut Cv, m: Modal) {
        let t = cv.t.clone();
        match m {
            Modal::Board => self.paint_board_modal(cv),
            Modal::Tools => self.paint_tools_modal(cv),
            Modal::Fleet => self.paint_fleet_modal(cv),
            Modal::Resume => self.paint_resume(cv),
            Modal::Rack => self.paint_rack(cv),
            Modal::Bar => self.paint_bar_modal(cv),
            Modal::Slots => self.paint_slots(cv),
            Modal::Report => self.paint_report(cv),
            Modal::Discard => self.paint_discard(cv),
            Modal::LeaveJob => self.paint_leave_job(cv),
            Modal::Catalogue => self.paint_catalogue(cv),
            Modal::Head => self.paint_head(cv),
            Modal::Inspect => self.paint_inspect(cv),
            Modal::InspectTune => self.paint_inspect_tune(cv),
            Modal::Update => self.paint_update(cv),
            Modal::DrillFormat => self.paint_drill_format(cv),
            Modal::Add => self.paint_add(cv),
            Modal::Hand => self.paint_hand(cv),
            Modal::About => {
                let (x, y) = self.modal_card(cv, self.tr(Text::About), 420.0);
                cv.text(
                    x + 30.0,
                    y + 120.0,
                    Align2::LEFT_BOTTOM,
                    "EH3D-BUNGARD-GUI",
                    30.0,
                    col(t.text),
                );
                cv.text(
                    x + 30.0,
                    y + 156.0,
                    Align2::LEFT_BOTTOM,
                    &format!("{} {}", self.tr(Text::Version), env!("CARGO_PKG_VERSION")),
                    18.0,
                    col(t.accent),
                );
                // the commits of this program and of the siblings it is built from
                cv.text(
                    x + 30.0,
                    y + 180.0,
                    Align2::LEFT_BOTTOM,
                    env!("EH3D_BUILD_COMMITS"),
                    13.0,
                    col(t.dim),
                );
                for (i, l) in wrap(self.tr(Text::AboutBody), 62).iter().enumerate() {
                    cv.text(
                        x + 30.0,
                        y + 206.0 + i as f32 * 26.0,
                        Align2::LEFT_BOTTOM,
                        l,
                        18.0,
                        col(t.text),
                    );
                }
                cv.text(
                    x + 30.0,
                    y + 290.0,
                    Align2::LEFT_BOTTOM,
                    &format!("{}: GPL-3.0-or-later", self.tr(Text::Licence)),
                    16.0,
                    col(t.dim),
                );
                cv.text(
                    x + 30.0,
                    y + 318.0,
                    Align2::LEFT_BOTTOM,
                    &format!("{}: {}", self.tr(Text::Connection), self.connection),
                    16.0,
                    col(t.dim),
                );
                cv.text(
                    x + 30.0,
                    y + 346.0,
                    Align2::LEFT_BOTTOM,
                    "github.com/JuanenRac/EH3D-BUNGARD-GUI",
                    16.0,
                    col(t.dim),
                );
                // the window of the updates is opened from here, with its picture and its name
                cv.top_button(
                    x + 320.0,
                    y + 350.0,
                    200.0,
                    44.0,
                    Icon::Update,
                    self.tr(Text::UpdButton),
                    false,
                    Act::Show(Modal::Update),
                );
                cv.chip(
                    x + 540.0,
                    y + 350.0,
                    170.0,
                    44.0,
                    self.tr(Text::Close),
                    true,
                    Act::CloseModal,
                );
            }
            Modal::Open => self.paint_open_modal(cv),
            Modal::Panel => {
                let (x, y) = self.modal_card(cv, self.tr(Text::PanelTitle), 750.0);
                // the work mirrored for the second side of a board, beside the title
                for (dx, left_right) in [(320.0, true), (520.0, false)] {
                    cv.chip(
                        x + dx,
                        y + 8.0,
                        190.0,
                        42.0,
                        edit::mirror_words(self.lang, left_right),
                        false,
                        Act::Mirror(left_right),
                    );
                }
                let (c, r, pitch) = self.panel_plan();
                let (x0, y0, x1, y1) = self.board().unwrap_or((0.0, 0.0, 0.0, 0.0));
                let size = (x1 - x0, y1 - y0);
                cv.text(
                    x + 30.0,
                    y + 96.0,
                    Align2::LEFT_BOTTOM,
                    &format!(
                        "{c} x {r} = {} {}   -   {:.1} x {:.1} mm",
                        c * r,
                        self.tr(Text::PanelCopies),
                        size.0,
                        size.1
                    ),
                    18.0,
                    col(t.text),
                );
                let modes = [
                    (PanelMode::Gap, Text::PanelModeGap),
                    (PanelMode::Pitch, Text::PanelModePitch),
                    (PanelMode::Fit, Text::PanelModeFit),
                ];
                for (i, (m2, n)) in modes.into_iter().enumerate() {
                    cv.chip(
                        x + 30.0 + i as f32 * 228.0,
                        y + 116.0,
                        216.0,
                        44.0,
                        self.tr(n),
                        self.panel.mode == m2,
                        Act::PanelMode(m2),
                    );
                }
                let live = self.panel.mode != PanelMode::Fit;
                self.stepper(
                    cv,
                    y + 196.0,
                    self.tr(Text::Columns),
                    &format!("{c}"),
                    Field::Columns,
                    [-5.0, -1.0, 1.0, 5.0],
                    live,
                );
                self.stepper(
                    cv,
                    y + 256.0,
                    self.tr(Text::Rows),
                    &format!("{r}"),
                    Field::Rows,
                    [-5.0, -1.0, 1.0, 5.0],
                    live,
                );
                self.stepper(
                    cv,
                    y + 316.0,
                    self.tr(Text::SpacingX),
                    &format!("{:.1}", self.panel.spacing.0),
                    Field::SpacingX,
                    [-10.0, -1.0, 1.0, 10.0],
                    true,
                );
                self.stepper(
                    cv,
                    y + 376.0,
                    self.tr(Text::SpacingY),
                    &format!("{:.1}", self.panel.spacing.1),
                    Field::SpacingY,
                    [-10.0, -1.0, 1.0, 10.0],
                    true,
                );
                let ext = (
                    x0 + (c.saturating_sub(1)) as f64 * pitch.0 + size.0,
                    y0 + (r.saturating_sub(1)) as f64 * pitch.1 + size.1,
                );
                cv.text(
                    x + 30.0,
                    y + 460.0,
                    Align2::LEFT_BOTTOM,
                    &format!(
                        "{:.1} x {:.1} mm  /  {:.0} x {:.0} mm",
                        ext.0 - x0,
                        ext.1 - y0,
                        self.table.width_mm,
                        self.table.depth_mm
                    ),
                    16.0,
                    col(t.dim),
                );
                let warning = if self.panel_overlaps() {
                    Some(crate::care_text::panel_overlap(self.lang))
                } else if ext.0 > self.table.width_mm + 0.01 || ext.1 > self.table.depth_mm + 0.01 {
                    Some(self.tr(Text::OutsideTable))
                } else {
                    None
                };
                if let Some(warning) = warning {
                    cv.text(
                        x + 30.0,
                        y + 490.0,
                        Align2::LEFT_BOTTOM,
                        warning,
                        18.0,
                        col(t.danger),
                    );
                }
                // the outside of the panel: routed through, or with tabs that hold the boards
                cv.chip(
                    x + 30.0,
                    y + 506.0,
                    330.0,
                    44.0,
                    self.tr(Text::TabsOn),
                    self.panel.tabs_on,
                    Act::ToggleTabs,
                );
                if self.panel.tabs_on {
                    cv.text(
                        x + 380.0,
                        y + 514.0,
                        Align2::LEFT_BOTTOM,
                        &self.tr(Text::TabPlace).to_uppercase(),
                        12.0,
                        col(t.dim),
                    );
                    let place = self.combo_items(ComboId::TabPlace);
                    cv.combo(
                        x + 380.0,
                        y + 520.0,
                        330.0,
                        ComboId::TabPlace,
                        &place[self.combo_current(ComboId::TabPlace)],
                        self.combo.is_some_and(|c| c.id == ComboId::TabPlace),
                    );
                    self.stepper(
                        cv,
                        y + 566.0,
                        self.tr(Text::TabsPerSide),
                        &format!("{}", self.panel.tab_count),
                        Field::TabCount,
                        [-5.0, -1.0, 1.0, 5.0],
                        true,
                    );
                    self.stepper(
                        cv,
                        y + 626.0,
                        self.tr(Text::TabWidth),
                        &format!("{:.1}", self.panel.tab_width),
                        Field::TabWidth,
                        [-5.0, -1.0, 1.0, 5.0],
                        true,
                    );
                }
                // the fill of the closed shapes of the routing file, and the width of its tool
                cv.chip(
                    x + 30.0,
                    y + 690.0,
                    330.0,
                    44.0,
                    edit::fill_words(self.lang),
                    self.fill_on,
                    Act::ToggleFill,
                );
                for (dx, label, step) in [(370.0, "-", -0.1), (478.0, "+", 0.1)] {
                    cv.chip(
                        x + dx,
                        y + 690.0,
                        46.0,
                        44.0,
                        label,
                        false,
                        Act::Adjust(Field::FillTool, step),
                    );
                }
                cv.text(
                    x + 447.0,
                    y + 722.0,
                    Align2::CENTER_BOTTOM,
                    &format!("{:.1}", self.panel.fill_tool_mm),
                    18.0,
                    col(if self.fill_on { t.dim } else { t.text }),
                );
                cv.chip(
                    x + 540.0,
                    y + 690.0,
                    170.0,
                    44.0,
                    self.tr(Text::Close),
                    true,
                    Act::CloseModal,
                );
            }
            Modal::Connection => {
                let (x, y) = self.modal_card(cv, self.tr(Text::Connection), 710.0);
                let kinds = [
                    (LinkKind::Demo, self.tr(Text::LinkDemo)),
                    (LinkKind::Rs232, "RS-232"),
                    (LinkKind::Usb, "USB-RS232"),
                    (LinkKind::Node, self.tr(Text::LinkNode)),
                    (LinkKind::Server, self.tr(Text::LinkServer)),
                ];
                for (i, (k, n)) in kinds.into_iter().enumerate() {
                    cv.chip(
                        x + 30.0 + i as f32 * 140.0,
                        y + 90.0,
                        130.0,
                        44.0,
                        n,
                        self.conn.kind == k,
                        Act::ConnKind(k),
                    );
                }
                let labels: Vec<Text> = match self.conn.kind {
                    LinkKind::Demo => vec![],
                    LinkKind::Rs232 | LinkKind::Usb => vec![Text::ConnPort],
                    LinkKind::Node => vec![Text::ConnAddress, Text::ConnToken],
                    LinkKind::Server => {
                        vec![Text::ConnAddress, Text::ConnToken, Text::ConnMachine]
                    }
                };
                if matches!(self.conn.kind, LinkKind::Rs232 | LinkKind::Usb) {
                    // the ports the system reports, to choose with a click
                    let chosen = match self.conn.kind {
                        LinkKind::Rs232 => &self.conn.rs232_port,
                        _ => &self.conn.usb_port,
                    };
                    for (i, p) in self.com_ports.iter().take(8).enumerate() {
                        cv.chip(
                            x + 30.0 + (i % 4) as f32 * 128.0,
                            y + 282.0 + (i / 4) as f32 * 44.0,
                            120.0,
                            36.0,
                            p,
                            p == chosen,
                            Act::ConnPort(i),
                        );
                    }
                    if self.com_ports.is_empty() {
                        cv.text(
                            x + 30.0,
                            y + 306.0,
                            Align2::LEFT_BOTTOM,
                            self.tr(Text::PortsNone),
                            15.0,
                            col(t.warn),
                        );
                    }
                    cv.icon_chip(
                        x + 30.0 + 4.0 * 128.0,
                        y + 282.0,
                        44.0,
                        36.0,
                        Icon::Rotate,
                        false,
                        self.tr(Text::PortsRefresh),
                        Act::PortsRefresh,
                    );
                }
                for (i, n) in labels.into_iter().enumerate() {
                    cv.text(
                        x + 30.0,
                        y + 214.0 + 30.0 + i as f32 * 62.0,
                        Align2::LEFT_BOTTOM,
                        self.tr(n),
                        17.0,
                        col(t.text),
                    );
                }
                cv.text(
                    x + 30.0,
                    y + 174.0,
                    Align2::LEFT_BOTTOM,
                    &format!("{}: {}", self.tr(Text::Connection), self.conn.describe()),
                    15.0,
                    col(t.dim),
                );
                match &self.conn_result {
                    Some(Ok(())) => {
                        cv.text(
                            x + 30.0,
                            y + 440.0,
                            Align2::LEFT_BOTTOM,
                            self.tr(Text::ConnWorks),
                            18.0,
                            col(t.ok),
                        );
                    }
                    Some(Err(e)) => {
                        let e: String = e.chars().take(80).collect();
                        cv.text(
                            x + 30.0,
                            y + 440.0,
                            Align2::LEFT_BOTTOM,
                            &e,
                            15.0,
                            col(t.danger),
                        );
                    }
                    None => {
                        if self.saved {
                            cv.text(
                                x + 30.0,
                                y + 440.0,
                                Align2::LEFT_BOTTOM,
                                self.tr(Text::Saved),
                                18.0,
                                col(t.ok),
                            );
                        }
                    }
                }
                // the bottom row: test, the node of the head, save and close
                cv.chip(
                    x + 30.0,
                    y + 480.0,
                    190.0,
                    44.0,
                    self.tr(Text::ConnTest),
                    false,
                    Act::ConnTest,
                );
                cv.chip(
                    x + 230.0,
                    y + 480.0,
                    190.0,
                    44.0,
                    self.tr(Text::HeadOpen),
                    false,
                    Act::Show(Modal::Head),
                );
                cv.chip(
                    x + 430.0,
                    y + 480.0,
                    130.0,
                    44.0,
                    self.tr(Text::Save),
                    false,
                    Act::ConnSave,
                );
                cv.chip(
                    x + 570.0,
                    y + 480.0,
                    140.0,
                    44.0,
                    self.tr(Text::Close),
                    true,
                    Act::CloseModal,
                );
                // the whole machine file: a copy of it beside it, and the copy brought back (the old file is kept as .bak)
                cv.chip(
                    x + 30.0,
                    y + 544.0,
                    330.0,
                    44.0,
                    crate::machinefile_text::copy_button(self.lang),
                    false,
                    Act::MachineCopy,
                );
                cv.chip(
                    x + 380.0,
                    y + 544.0,
                    330.0,
                    44.0,
                    crate::machinefile_text::back_button(self.lang),
                    false,
                    Act::MachineBack,
                );
                // everything that is configured (machine, tool tables and the settings of this program) in one file
                cv.chip(
                    x + 30.0,
                    y + 596.0,
                    330.0,
                    44.0,
                    crate::machinefile_text::all_copy_button(self.lang),
                    false,
                    Act::AllCopy,
                );
                cv.chip(
                    x + 380.0,
                    y + 596.0,
                    330.0,
                    44.0,
                    crate::machinefile_text::all_back_button(self.lang),
                    false,
                    Act::AllBack,
                );
                if let Some((ok, said)) = &self.machine_note {
                    let said: String = said.chars().take(110).collect();
                    cv.text(
                        x + 30.0,
                        y + 678.0,
                        Align2::LEFT_BOTTOM,
                        &said,
                        13.0,
                        if *ok { col(t.ok) } else { col(t.danger) },
                    );
                }
            }
            Modal::Settings => self.paint_settings_modal(cv),
        }
    }
}

/// The drilling files written as one: every different diameter (to the hundredth of a millimetre) is one tool, so two drills that differ by 0.05 mm stay two tools
/// and a diameter is never rounded to a tenth. A diameter of whole tenths keeps its own number (the tool tables of the machines number the tools by the diameter in
/// tenths: 04 is 0.4 mm); any other gets the number of its nearest tenth when that is free, else the highest number that is free, and the header of the file gives its
/// exact diameter either way. The coordinates of the files are in the same unit (the one of the settings), as they come out of the parser. `None` when there are
/// more than 99 diameters.
fn merged_drill_text(files: &[eh3d_drillpro::ncd::DrillFile]) -> Option<String> {
    let mut holes: Vec<(i64, i32, i32)> = Vec::new();
    for f in files {
        for h in &f.holes {
            let d = jobs::tool_diameter(h.tool, &f.diameters, f.metric);
            holes.push(((d * 100.0).round() as i64, h.x_mil, h.y_mil));
        }
    }
    let mut sizes: Vec<i64> = holes.iter().map(|h| h.0).collect();
    sizes.sort_unstable();
    sizes.dedup();
    if sizes.len() > 99 {
        return None;
    }
    let tenths = |size: i64| ((size + 5) / 10).clamp(1, 99) as u8;
    let mut numbered: Vec<(i64, u8)> = Vec::new();
    let taken = |numbered: &[(i64, u8)], n: u8| numbered.iter().any(|(_, t)| *t == n);
    // the whole tenths first, so that 0.40 is 04 whatever else is near it
    for &size in sizes.iter().filter(|s| *s % 10 == 0) {
        let n = tenths(size);
        if !taken(&numbered, n) {
            numbered.push((size, n));
        }
    }
    for &size in &sizes {
        if numbered.iter().any(|(s, _)| *s == size) {
            continue;
        }
        let near = tenths(size);
        let n = if !taken(&numbered, near) {
            near
        } else {
            (1..=99u8).rev().find(|n| !taken(&numbered, *n))?
        };
        numbered.push((size, n));
    }
    numbered.sort_by_key(|(_, n)| *n);
    let number = |size: i64| {
        numbered
            .iter()
            .find(|(s, _)| *s == size)
            .map_or(1, |(_, n)| *n)
    };
    holes.sort_by_key(|(size, _, _)| number(*size));
    let mut s = format!("M48\n{}", eh3d_drillpro::ncd::MILS_DECLARATION);
    for (size, n) in &numbered {
        s.push_str(&format!(
            "T{n:02}C{:.4}
",
            *size as f64 / 100.0 / 25.4
        ));
    }
    s.push_str(
        "%
",
    );
    let mut tool = None;
    for (size, x, y) in holes {
        let t = number(size);
        if tool != Some(t) {
            s.push_str(&format!(
                "T{t:02}
"
            ));
            tool = Some(t);
        }
        s.push_str(&format!(
            "X{x}Y{y}
"
        ));
    }
    s.push_str(
        "M30
",
    );
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;

    #[test]
    fn merged_files_keep_every_diameter_and_do_not_round_them() {
        let one = eh3d_drillpro::ncd::parse(
            "M48\nINCH\nT1C0.0138\nT2C0.0315\n%\nT1\nX100Y200\nT2\nX300Y400\nM30\n",
        )
        .unwrap();
        let two = eh3d_drillpro::ncd::parse(
            "M48\nMETRIC\nT7C0.40\nT9C0.75\n%\nT7\nX1Y2\nT9\nX3Y4\nM30\n",
        )
        .unwrap();
        // 0.35 and 0.40 mm are two tools, as are 0.75 and 0.80 mm (a rounding to a tenth made each pair one)
        let text = merged_drill_text(&[one, two]).unwrap();
        let again = eh3d_drillpro::ncd::parse(&text).unwrap();
        let mut sizes: Vec<f64> = again.diameters.iter().map(|(_, d)| d * 25.4).collect();
        sizes.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(sizes.len(), 4);
        for (got, want) in sizes.iter().zip([0.35, 0.40, 0.75, 0.80]) {
            assert!((got - want).abs() < 0.01, "{got} is not {want}");
        }
        assert_eq!(again.holes.len(), 4);
        assert_eq!(again.tools.len(), 4);
        // the 0.40 mm drill keeps the number the machine tables give it, and the 0.35 mm one does not take it
        let number_of = |mm: f64| {
            again
                .diameters
                .iter()
                .find(|(_, d)| (d * 25.4 - mm).abs() < 0.01)
                .map(|(n, _)| *n)
                .unwrap()
        };
        assert_eq!(number_of(0.40), 4);
        assert_eq!(number_of(0.80), 8);
        assert_ne!(number_of(0.35), 4);
        assert_ne!(number_of(0.75), 8);
    }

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

    /// A folder of its own for the machine file of a test (never the file of the user).
    fn machine_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("eh3d_bg_machine_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn everything_configured_is_saved_and_brought_back_and_then_nothing_is_written_over_it() {
        let d = machine_dir("all");
        let data = d.join("data");
        std::fs::create_dir_all(&data).unwrap();
        for f in [
            "DRILLPRO.DCF",
            "DRILLPRO.DTD",
            "ROUTEPRO.RCF",
            "ROUTEPRO.RTD",
        ] {
            std::fs::copy(testdata().join(f), data.join(f)).unwrap();
        }
        let mut a = App::new(&Options {
            data: Some(data.clone()),
            screen: Some(Screen::Viewer),
            ..Default::default()
        });
        a.conn_path = d.join("machine.cfg");
        std::fs::write(&a.conn_path, "connection = demo\n").unwrap();
        a.show_modal(Modal::Connection);
        a.machine_pick_open(MachinePick::SaveAll);
        a.browser.as_mut().unwrap().name_text = "all.txt".into();
        a.browse_open();
        assert_eq!(a.modal, Some(Modal::Connection));
        let (ok, said) = a.machine_note.clone().unwrap();
        assert!(ok, "{said}");
        let tools = std::fs::read(data.join("ROUTEPRO.RTD")).unwrap();
        std::fs::write(data.join("ROUTEPRO.RTD"), "changed\n").unwrap();
        a.machine_pick_open(MachinePick::BackAll);
        a.browser.as_mut().unwrap().name_text = "all.txt".into();
        a.browse_open();
        let (ok, said) = a.machine_note.clone().unwrap();
        assert!(ok, "{said}");
        assert_eq!(std::fs::read(data.join("ROUTEPRO.RTD")).unwrap(), tools);
        assert!(a.all_restart && a.machine_restart);
        // neither a save of the window nor a job goes over what came back
        std::fs::write(data.join("ROUTEPRO.RTD"), "as brought back\n").unwrap();
        let settings = std::fs::read(&a.settings_path).unwrap_or_default();
        a.tools_save();
        a.save_settings();
        a.conn_save();
        a.lang = Lang::De;
        a.remember_settings();
        a.start_job();
        assert!(a.running.is_none());
        assert_eq!(
            a.message.as_deref(),
            Some(crate::machinefile_text::all_restart_first(Lang::De))
        );
        assert_eq!(
            std::fs::read_to_string(data.join("ROUTEPRO.RTD")).unwrap(),
            "as brought back\n"
        );
        assert_eq!(
            std::fs::read(&a.settings_path).unwrap_or_default(),
            settings
        );
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_whole_machine_file_is_copied_and_brought_back_from_the_connection_window() {
        let d = machine_dir("whole");
        let mut a = app();
        a.conn_path = d.join("machine.cfg");
        let original = "# my machine\nconnection = demo\nx_search_hz = 2700\n";
        std::fs::write(&a.conn_path, original).unwrap();
        let copy = a.machine_copy_path();
        assert_eq!(copy, d.join("machine_copy.cfg"));
        // the copy is the whole file
        a.machine_copy();
        let (ok, said) = a.machine_note.clone().unwrap();
        assert!(ok, "{said}");
        assert_eq!(
            said,
            crate::machinefile_text::copied(a.lang, 2, &copy.display().to_string())
        );
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), original);
        assert!(!a.machine_restart, "a copy changes nothing of the window");
        // the file is tuned after the copy, then the copy comes back and the tuned file is kept
        std::fs::write(&a.conn_path, "connection = usb\nusb_port = COM9\n").unwrap();
        a.machine_back();
        let (ok, said) = a.machine_note.clone().unwrap();
        assert!(ok, "{said}");
        assert_eq!(said, crate::machinefile_text::brought_back(a.lang, 2));
        assert_eq!(std::fs::read_to_string(&a.conn_path).unwrap(), original);
        assert_eq!(
            std::fs::read_to_string(crate::machinefile::backup_path(&a.conn_path)).unwrap(),
            "connection = usb\nusb_port = COM9\n"
        );
        // and nothing of the window is saved over it before the program starts again
        assert!(a.machine_restart);
        a.message = None;
        a.save_settings();
        assert_eq!(
            a.message.as_deref(),
            Some(crate::machinefile_text::restart_first(a.lang))
        );
        a.message = None;
        a.conn_save();
        assert!(a.message.is_some());
        assert_eq!(std::fs::read_to_string(&a.conn_path).unwrap(), original);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_copy_that_is_not_a_machine_file_or_is_not_there_changes_nothing_and_says_why() {
        let d = machine_dir("refused");
        let mut a = app();
        a.conn_path = d.join("machine.cfg");
        std::fs::write(&a.conn_path, "connection = demo\n").unwrap();
        // no copy yet
        a.machine_back();
        let (ok, said) = a.machine_note.clone().unwrap();
        assert!(
            !ok && said.starts_with(&crate::machinefile_text::refused(a.lang, "")),
            "{said}"
        );
        // a copy that is not `key = value`, one with a key twice, and one that is too big
        for (bad, why) in [
            ("this is not a machine file\n", "key = value"),
            ("a = 1\na = 2\n", "twice"),
            (&"x".repeat(70_000), "allowed"),
        ] {
            std::fs::write(a.machine_copy_path(), bad).unwrap();
            a.machine_back();
            let (ok, said) = a.machine_note.clone().unwrap();
            assert!(!ok && said.contains(why), "{why}: {said}");
            assert_eq!(
                std::fs::read_to_string(&a.conn_path).unwrap(),
                "connection = demo\n",
                "the machine file is as it was"
            );
            assert!(!a.machine_restart);
        }
        // the machine file itself that is not good is not copied either
        std::fs::write(&a.conn_path, "no equals here\n").unwrap();
        let _ = std::fs::remove_file(a.machine_copy_path());
        a.machine_copy();
        let (ok, _) = a.machine_note.clone().unwrap();
        assert!(!ok && !a.machine_copy_path().exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_copy_of_the_whole_machine_file_goes_where_the_file_browser_chose_and_comes_back_from_there(
    ) {
        let d = machine_dir("pick");
        let other = d.join("keep");
        std::fs::create_dir_all(&other).unwrap();
        let mut a = app();
        a.conn_path = d.join("machine.cfg");
        let original = "# my machine\nconnection = demo\nx_search_hz = 2700\n";
        std::fs::write(&a.conn_path, original).unwrap();
        // the button opens the browser in the folder of the machine file, with every file shown and the usual name in the box
        a.machine_pick_open(MachinePick::Save);
        assert_eq!(a.modal, Some(Modal::Open));
        assert_eq!(a.machine_pick, Some(MachinePick::Save));
        {
            let b = a.browser.as_ref().expect("the browser");
            assert_eq!(b.dir.as_deref(), Some(d.as_path()));
            assert_eq!(b.name_text, "machine_copy.cfg");
            assert!(b.entries.iter().any(|e| e.name == "machine.cfg"));
        }
        // a name typed in another folder: the copy is saved there and the Connection window comes back with what was said
        {
            let b = a.browser.as_mut().unwrap();
            b.dir = Some(other.clone());
            b.name_text = "mine.cfg".into();
        }
        a.browse_open();
        assert_eq!(a.modal, Some(Modal::Connection));
        assert_eq!(a.machine_pick, None);
        assert!(a.browser.is_none());
        let (ok, said) = a.machine_note.clone().unwrap();
        assert!(ok, "{said}");
        assert_eq!(
            std::fs::read_to_string(other.join("mine.cfg")).unwrap(),
            original
        );
        assert!(
            !a.machine_copy_path().exists(),
            "nothing beside the machine file"
        );
        // the machine file is tuned, then the copy is chosen from where it was saved and comes back
        std::fs::write(&a.conn_path, "connection = usb\n").unwrap();
        a.machine_pick_open(MachinePick::Back);
        {
            let b = a.browser.as_mut().unwrap();
            b.dir = Some(other.clone());
            b.name_text = "mine.cfg".into();
        }
        a.browse_open();
        assert_eq!(a.modal, Some(Modal::Connection));
        let (ok, said) = a.machine_note.clone().unwrap();
        assert!(ok, "{said}");
        assert_eq!(std::fs::read_to_string(&a.conn_path).unwrap(), original);
        assert!(a.machine_restart);
        // a copy that is not there is not made up when one is asked to come back
        a.machine_pick_open(MachinePick::Back);
        a.browser.as_mut().unwrap().name_text = "missing.cfg".into();
        a.browse_open();
        assert_eq!(a.modal, Some(Modal::Open), "the browser stays");
        assert_eq!(a.machine_pick, Some(MachinePick::Back));
        // a file that is not a machine file is not written over when one is asked to save
        std::fs::write(d.join("notes.txt"), "not a machine file\n").unwrap();
        a.machine_pick_open(MachinePick::Save);
        a.browser.as_mut().unwrap().name_text = "notes.txt".into();
        a.browse_open();
        let (ok, said) = a.machine_note.clone().unwrap();
        assert!(
            !ok && said.contains("only when it is a machine file"),
            "{said}"
        );
        assert_eq!(
            std::fs::read_to_string(d.join("notes.txt")).unwrap(),
            "not a machine file\n"
        );
        // any other way into the browser opens a job again
        a.machine_pick_open(MachinePick::Save);
        a.show_modal(Modal::Open);
        assert_eq!(a.machine_pick, None);
        a.modal = None;
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_file_is_opened_as_what_its_extension_says() {
        let mut a = app();
        a.open_path(&testdata().join("05_small_board.ncd"));
        assert!(!a.drill.scene.holes.is_empty());
        a.open_path(&testdata().join("05_board_outline.plt"));
        assert!(!a.route.scene.paths.is_empty());
        a.open_path(&testdata().join("DRILLPRO.DCF"));
        assert!(a.message.is_some());
    }

    /// The holes the job sends to the machine (the plan of the engine, in mm on the table) and the holes the views draw are the same points.
    fn assert_job_matches_views(a: &mut App, what: &str) {
        a.auto_ok = true;
        a.start_job();
        let mut job = a.drill.engine.hole_order();
        let mut seen: Vec<(f64, f64)> = a
            .drill
            .scene
            .holes
            .iter()
            .map(|h| (h.x_mm, h.y_mm))
            .collect();
        let key = |p: &(f64, f64)| ((p.0 * 100.0).round() as i64, (p.1 * 100.0).round() as i64);
        job.sort_by_key(key);
        seen.sort_by_key(key);
        assert_eq!(
            job.len(),
            seen.len(),
            "{what}: the job and the views have not the same holes"
        );
        for (j, s) in job.iter().zip(&seen) {
            assert!(
                (j.0 - s.0).abs() < 0.011 && (j.1 - s.1).abs() < 0.011,
                "{what}: the job drills at {j:?} where the views draw {s:?}"
            );
        }
        a.stop_job();
    }

    #[test]
    fn after_moving_the_board_and_making_a_panel_the_job_drills_where_the_views_draw() {
        for (cols, rows, dx, dy) in [
            (1.0, 1.0, 0.0, 0.0),
            (2.0, 2.0, 12.0, 7.5),
            (3.0, 1.0, 20.0, 5.0),
        ] {
            let mut a = app();
            a.open_path(&testdata().join("05_small_board.ncd"));
            a.open_path(&testdata().join("05_board_outline.plt"));
            a.shift_board(dx, dy);
            a.adjust(Field::Columns, cols - 1.0);
            a.adjust(Field::Rows, rows - 1.0);
            assert_job_matches_views(&mut a, &format!("{cols}x{rows} moved {dx},{dy}"));
        }
    }

    #[test]
    fn a_board_dragged_in_many_small_steps_is_drilled_where_it_is_drawn() {
        // a drag moves the design by tiny steps; the offset of the machine is kept to 0.01 mm, and steps rounded away made the job
        // drift from the drawing
        let mut a = app();
        a.open_path(&testdata().join("05_small_board.ncd"));
        a.open_path(&testdata().join("05_board_outline.plt"));
        for i in 0..300 {
            a.shift_board(0.003 + (i % 3) as f64 * 0.0007, 0.002);
        }
        a.adjust(Field::Columns, 1.0);
        a.adjust(Field::Rows, 1.0);
        assert_job_matches_views(&mut a, "300 small steps");
        // and the offset the machine has is the distance the board went
        let off = a.drill.engine.settings().unwrap().offset_mm;
        assert!((a.drill.offset.0 - off.0).abs() < 0.02 && (a.drill.offset.1 - off.1).abs() < 0.02);
    }

    #[test]
    fn the_scale_of_the_machine_is_in_the_drawing_as_it_is_in_the_job() {
        let mut a = app();
        a.drill.engine.settings_mut().unwrap().scale = (1.1, 0.9);
        a.open_path(&testdata().join("05_small_board.ncd"));
        a.shift_board(10.0, 5.0);
        a.adjust(Field::Columns, 1.0);
        assert_job_matches_views(&mut a, "scaled");
    }

    #[test]
    fn the_board_the_views_draw_covers_every_copy_of_the_panel() {
        for (c, r) in [(2.0, 2.0), (3.0, 1.0)] {
            let mut a = app();
            a.open_path(&testdata().join("05_small_board.ncd"));
            a.open_path(&testdata().join("05_board_outline.plt"));
            a.shift_board(15.0, 9.0);
            a.adjust(Field::Columns, c - 1.0);
            a.adjust(Field::Rows, r - 1.0);
            let (x0, y0, x1, y1) = a.panel_rect().unwrap();
            for h in &a.drill.scene.holes {
                assert!(
                    h.x_mm >= x0 && h.x_mm <= x1 && h.y_mm >= y0 && h.y_mm <= y1,
                    "{h:?} outside {x0},{y0},{x1},{y1}"
                );
            }
            for p in &a.route.scene.paths {
                for &(x, y) in &p.points {
                    assert!(x >= x0 - 1e-6 && x <= x1 + 1e-6 && y >= y0 - 1e-6 && y <= y1 + 1e-6);
                }
            }
            // the board of one copy is still the size of one board
            let (bx0, by0, bx1, by1) = a.board_rect().unwrap();
            assert!(bx1 - bx0 < x1 - x0 || c == 1.0);
            assert!(by1 - by0 < y1 - y0 || r == 1.0);
        }
    }

    #[test]
    fn a_panel_of_boards_that_fit_is_as_big_as_the_boards_and_the_gaps_and_stays_on_the_table() {
        let mut a = app();
        a.open_path(&testdata().join("05_small_board.ncd"));
        a.open_path(&testdata().join("05_board_outline.plt"));
        // a board that is a standard size, as big as the table is allowed to take twice with a gap
        let (tw, td) = (a.table.width_mm, a.table.depth_mm);
        a.board.size_mm = Some(((tw - 10.0) / 2.0, (td - 10.0) / 2.0));
        a.board_frozen = None;
        let (bx0, by0, bx1, by1) = a.board_rect().unwrap();
        let (bw, bd) = (bx1 - bx0, by1 - by0);
        assert!(matches!(a.board_fit(), crate::boards::Fit::Fits));
        a.adjust(Field::Columns, 1.0);
        a.adjust(Field::Rows, 1.0);
        let (gx, gy) = a.panel.spacing;
        let (x0, y0, x1, y1) = a.panel_rect().unwrap();
        // the panel is the sum of its boards and the gaps, from where the first one starts
        assert!(
            ((x1 - x0) - (2.0 * bw + gx)).abs() < 1e-9,
            "{} {}",
            x1 - x0,
            2.0 * bw + gx
        );
        assert!(((y1 - y0) - (2.0 * bd + gy)).abs() < 1e-9);
        assert_eq!((x0, y0), (bx0, by0));
        // and it is inside the table, so the views draw it there and nothing warns
        assert!(x1 - x0 <= tw && y1 - y0 <= td);
        assert!(matches!(
            a.work_size_now().map(|(w, d)| (w <= tw, d <= td)),
            Some((true, true))
        ));
        assert!(matches!(a.board_fit(), crate::boards::Fit::Fits));
        assert!(a.board_fit_warning().is_none());
        // the boards do not overlap: the copy that is the farthest is a board and a gap from the first
        let (_, pitch) = (
            a.panel_applied.map(|p| (p.0, p.1)),
            a.panel_applied.unwrap().2,
        );
        assert!((pitch.0 - (bw + gx)).abs() < 1e-9 && (pitch.1 - (bd + gy)).abs() < 1e-9);
    }

    #[test]
    fn a_panel_that_does_not_fit_the_table_is_warned_about_and_not_drawn_over_the_edge_in_silence()
    {
        let mut a = app();
        a.open_path(&testdata().join("05_small_board.ncd"));
        a.open_path(&testdata().join("05_board_outline.plt"));
        let (tw, td) = (a.table.width_mm, a.table.depth_mm);
        // the board is as big as the sheet it is cut from: one copy of the design fits, and ten of them (a design and a gap of 111 mm each) do not
        a.board.size_mm = Some((tw * 0.6, td * 0.6));
        a.board_frozen = None;
        assert!(a.board_fit_warning().is_none());
        a.adjust(Field::Columns, 9.0);
        let (head, detail) = a
            .board_fit_warning()
            .expect("a panel wider than the table must warn");
        assert!(!head.is_empty() && !detail.is_empty());
        let (x0, _, x1, _) = a.panel_rect().unwrap();
        assert!(x1 - x0 > tw);
    }

    #[test]
    fn the_panel_makes_the_copies_of_the_board() {
        let mut a = app();
        a.open_path(&testdata().join("05_small_board.ncd"));
        let one = a.drill.scene.holes.len();
        a.adjust(Field::Columns, 2.0);
        a.adjust(Field::Rows, 1.0);
        assert_eq!(a.drill.scene.holes.len(), one * 6);
        assert_eq!(a.panel_applied.map(|p| (p.0, p.1)), Some((3, 2)));
        // the mode that fills the table gives as many copies as fit
        a.panel.mode = PanelMode::Fit;
        a.apply_panel();
        let (c, r, _) = a.panel_plan();
        assert!(c * r >= 1);
        assert_eq!(a.drill.scene.holes.len(), one * (c * r) as usize);
    }

    #[test]
    fn a_panel_on_a_board_as_big_as_a_sheet_puts_the_copies_of_the_design_inside_the_sheet() {
        // the board of the person: a sheet of 457.2 x 304.8 mm on a table of 495 x 325 mm, where two sheets never fit
        let mut a = app();
        a.open_path(&testdata().join("05_small_board.ncd"));
        a.open_path(&testdata().join("05_board_outline.plt"));
        a.board.size_mm = Some((457.2, 304.8));
        a.board_frozen = None;
        let one = a.drill.scene.holes.len();
        let paths = a.route.scene.paths.len();
        assert_eq!((a.table.width_mm, a.table.depth_mm), (495.0, 325.0));
        // the design: the holes and the outline (5 to 105 and 5 to 85 mm) moved by the offset of 2.5 mm, with 3 mm round it, 106 x 86 mm
        let (dx0, dy0, dx1, dy1) = a.design_rect().unwrap();
        assert!((dx0 - 4.5).abs() < 1e-6 && (dy0 - 4.5).abs() < 1e-6);
        assert!((dx1 - 110.5).abs() < 1e-6 && (dy1 - 90.5).abs() < 1e-6);
        // the window of the panel: the columns and the rows go up by their steps and the copies appear
        a.show_modal(Modal::Panel);
        a.act(Act::Adjust(Field::Columns, 1.0));
        a.act(Act::Adjust(Field::Rows, 1.0));
        let (c, r, pitch) = a.panel_applied.expect("two by two copies are applied");
        assert_eq!((c, r), (2, 2));
        // a design and the gap of 5 mm apart: 106 + 5 and 86 + 5
        assert!((pitch.0 - 111.0).abs() < 1e-6 && (pitch.1 - 91.0).abs() < 1e-6);
        assert_eq!(a.drill.scene.holes.len(), one * 4);
        assert_eq!(a.route.scene.paths.len(), paths * 4);
        // every copy is on the table, and the panel is the sheet, which fits: nothing warns
        for h in &a.drill.scene.holes {
            assert!(a.table.contains(h.x_mm, h.y_mm), "{h:?}");
        }
        let (x0, y0, x1, y1) = a.panel_rect().unwrap();
        assert!((x1 - x0 - 457.2).abs() < 1e-6 && (y1 - y0 - 304.8).abs() < 1e-6);
        assert!(a.board_fit_warning().is_none());
        // the second column is the first one moved by the pitch
        let first = a.drill.scene.holes[0].clone();
        let moved = a.drill.scene.holes[one].clone();
        assert!(
            (moved.x_mm - first.x_mm - 111.0).abs() < 1e-6
                && (moved.y_mm - first.y_mm).abs() < 1e-6
        );
        // the mode that fills the table: 4 columns (4.5 + 3 x 111 + 106 = 443.5 of 495) and 3 rows (4.5 + 2 x 91 + 86 = 272.5 of 325)
        a.act(Act::PanelMode(PanelMode::Fit));
        assert_eq!(a.panel_applied.map(|p| (p.0, p.1)), Some((4, 3)));
        assert_eq!(a.drill.scene.holes.len(), one * 12);
        // and back to one copy: the files as they were
        a.panel.mode = PanelMode::Gap;
        a.adjust(Field::Columns, -9.0);
        a.adjust(Field::Rows, -9.0);
        assert_eq!(a.panel_applied, None);
        assert_eq!(a.drill.scene.holes.len(), one);
    }

    #[test]
    fn a_board_that_can_be_repeated_is_still_the_copy_of_the_panel() {
        // half the table less the gap: two of them fit along each axis, so the board is the piece that repeats and the pitch is the board and the gap
        let mut a = app();
        a.open_path(&testdata().join("05_small_board.ncd"));
        a.open_path(&testdata().join("05_board_outline.plt"));
        a.board.size_mm = Some((200.0, 100.0));
        a.board_frozen = None;
        a.adjust(Field::Columns, 1.0);
        a.adjust(Field::Rows, 1.0);
        let (_, _, pitch) = a.panel_applied.unwrap();
        assert!((pitch.0 - 205.0).abs() < 1e-6 && (pitch.1 - 105.0).abs() < 1e-6);
    }

    #[test]
    fn a_folder_with_no_machine_files_puts_the_holes_and_the_paths_of_a_board_on_one_another() {
        // no DRILLPRO.DCF and no ROUTEPRO.RCF: both programs start from the file that comes with them, with the same offset
        let dir = std::env::temp_dir().join(format!("eh3d-bg-nomachine-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut a = App::new(&Options {
            data: Some(dir),
            screen: Some(Screen::Viewer),
            ..Default::default()
        });
        a.open_path(&testdata().join("05_small_board.ncd"));
        a.open_path(&testdata().join("05_board_tracks.plt"));
        let (d, r) = (
            a.drill.engine.settings().expect("the drilling settings"),
            a.route.engine.settings().expect("the routing settings"),
        );
        assert_eq!(d.offset_mm, r.offset_mm);
        assert_eq!(a.drill.offset, a.route.offset);
        // the row of eight holes of the tool 6 (669 to 3425 mil, 2953 mil high) is the middle of the first track of the file (644 to 3516, 2964 to 3036 steps of 0.025 mm)
        let row: Vec<_> = a.drill.scene.holes.iter().filter(|h| h.tool == 6).collect();
        assert_eq!(row.len(), 8);
        let (hx, hy) = (
            (row.iter().map(|h| h.x_mm).fold(f64::MAX, f64::min)
                + row.iter().map(|h| h.x_mm).fold(f64::MIN, f64::max))
                / 2.0,
            row[0].y_mm,
        );
        let first = &a.route.scene.paths[0].points;
        let (tx0, tx1) = (
            first.iter().map(|p| p.0).fold(f64::MAX, f64::min),
            first.iter().map(|p| p.0).fold(f64::MIN, f64::max),
        );
        let (ty0, ty1) = (
            first.iter().map(|p| p.1).fold(f64::MAX, f64::min),
            first.iter().map(|p| p.1).fold(f64::MIN, f64::max),
        );
        // 52.0 + 2.5 and 75.0 + 2.5 mm, to a hundredth of a millimetre and not 2.5 mm away
        assert!((hx - (tx0 + tx1) / 2.0).abs() < 0.02, "{hx} {tx0} {tx1}");
        assert!((hy - (ty0 + ty1) / 2.0).abs() < 0.02, "{hy} {ty0} {ty1}");
        assert!((hx - 54.494).abs() < 0.01 && (hy - 77.506).abs() < 0.01);
    }

    #[test]
    fn the_outside_of_the_panel_is_routed_with_tabs_that_the_person_chooses() {
        use super::super::combo::ComboId;
        let mut a = app();
        a.open_path(&testdata().join("05_board_outline.plt"));
        a.adjust(Field::Columns, 1.0);
        let whole = a.route.scene.paths.len();
        let points: usize = a.route.scene.paths.iter().map(|p| p.points.len()).sum();
        assert!(whole >= 2);
        // the tabs are off: the paths stay whole
        assert!(a.panel.tabs().is_none());
        a.act(Act::ToggleTabs);
        assert!(a.panel.tabs().is_some());
        let with = a.route.scene.paths.len();
        assert!(with > whole, "{with} > {whole}");
        // more tabs on each side, more pieces; the places and the width are chosen
        a.adjust(Field::TabCount, 2.0);
        assert!(a.route.scene.paths.len() > with);
        a.adjust(Field::TabWidth, 2.0);
        assert_eq!(a.panel.tab_width, 5.0);
        a.combo_open(ComboId::TabPlace);
        a.combo_pick(2);
        assert_eq!(
            a.panel.tabs().map(|t| t.placement),
            Some(eh3d_drillpro::job::TabPlacement::Middle)
        );
        // and off again: as it was
        a.act(Act::ToggleTabs);
        assert_eq!(a.route.scene.paths.len(), whole);
        assert_eq!(
            a.route
                .scene
                .paths
                .iter()
                .map(|p| p.points.len())
                .sum::<usize>(),
            points
        );
    }

    #[test]
    fn the_views_move_and_come_back() {
        let mut a = app();
        a.drag(Zone::Plan, (10.0, -5.0), false);
        a.zoom(Zone::Plan, 200.0);
        assert!(a.view2d.zoom > 1.0 && a.view2d.pan == (10.0, -5.0));
        a.drag(Zone::Machine, (1000.0, 1000.0), false);
        assert_eq!((a.view3d.yaw, a.view3d.pitch), (40.0, 60.0));
        a.reset_view(Zone::Plan);
        a.reset_view(Zone::Machine);
        assert_eq!((a.view2d, a.view3d), (Nav2::default(), Nav3::default()));
    }

    #[test]
    fn the_table_of_the_settings_follows_the_steppers() {
        let mut a = app();
        let w = a.table.width_mm;
        a.adjust(Field::TableW, 10.0);
        assert_eq!(a.table.width_mm, w + 10.0);
        assert_eq!(a.drill.scene.table.width_mm, w + 10.0);
    }

    #[test]
    fn a_paused_job_holds_and_goes_on() {
        let mut a = app();
        a.auto_ok = true;
        a.fixed_dt = Some(0.05);
        a.open_path(&testdata().join("05_small_board.ncd"));
        a.start_job();
        for _ in 0..30 {
            a.tick();
        }
        a.act(Act::Pause);
        // the job goes on to the end of the hole it is on and holds there
        let holding = |a: &App| matches!(a.hold(), eh3d_drillpro::hold::Hold::Paused { .. });
        for _ in 0..20_000 {
            if holding(&a) {
                break;
            }
            a.tick();
        }
        assert!(holding(&a), "the pause never held");
        let (done, progress) = (a.drill.engine.done(), a.progress());
        for _ in 0..200 {
            a.tick();
        }
        assert_eq!((a.drill.engine.done(), a.progress()), (done, progress));
        a.act(Act::Start);
        for _ in 0..200_000 {
            if a.running.is_none() {
                break;
            }
            a.tick();
        }
        assert!(
            a.running.is_none(),
            "still running after the loop: done {} was {done}",
            a.drill.engine.done()
        );
        assert!(a.progress() > progress);
    }

    #[test]
    fn a_refused_drill_file_asks_for_its_format_and_only_a_choice_reads_it() {
        let data = std::env::temp_dir().join(format!("eh3d-bg-format-{}", std::process::id()));
        std::fs::create_dir_all(&data).unwrap();
        let testdata = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
        for f in [
            "DRILLPRO.DCF",
            "DRILLPRO.DTD",
            "ROUTEPRO.RCF",
            "ROUTEPRO.RTD",
        ] {
            let _ = std::fs::copy(testdata.join(f), data.join(f));
        }
        let bare = data.join("bare.ncd");
        std::fs::write(&bare, "%\r\nT01\r\nX1000Y2000\r\nM30\r\n").unwrap();
        let mut a = App::new(&Options {
            data: Some(data.clone()),
            screen: Some(Screen::Viewer),
            ..Default::default()
        });
        a.open_path_asking(&bare);
        assert_eq!(a.modal, Some(Modal::DrillFormat));
        assert!(a.drill.scene.holes.is_empty());
        assert_eq!(a.drill.engine.drill_format(), None);
        // the first entry is no format: the file stays refused and nothing is kept
        a.choose_drill_format(0);
        assert_eq!(a.modal, None);
        assert!(a.drill.scene.holes.is_empty());
        a.open_path(&bare);
        a.choose_drill_format(1);
        let read = (a.drill.scene.holes.len(), a.drill.engine.drill_format());
        let kept = eh3d_drillpro::drill_format::load(&data);
        let _ = std::fs::remove_dir_all(&data);
        assert_eq!(
            read,
            (1, Some(eh3d_drillpro::drill_format::NumberFormat::Mils))
        );
        assert_eq!(
            kept,
            Ok(Some(eh3d_drillpro::drill_format::NumberFormat::Mils))
        );
    }

    #[test]
    fn long_texts_are_wrapped() {
        assert_eq!(wrap("one two three", 7), vec!["one two", "three"]);
        assert!(wrap("这是一个很长的中文句子需要换行显示", 10).len() > 1);
    }

    #[test]
    fn the_tools_window_opens_over_a_file_the_person_chose_and_not_over_one_of_the_command_line() {
        let mut a = app();
        // the command line and the tests open files without asking
        a.modal = None;
        a.open_path(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("testdata")
                .join("05_small_board.ncd"),
        );
        assert_eq!(a.modal, None);
        // a file the person chose: the window of the tools opens over it
        a.open_path_asking(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("testdata")
                .join("05_small_board.ncd"),
        );
        assert_eq!(a.modal, Some(Modal::Tools));
        // not when the setting is off, and not for a file that cannot be read
        a.modal = None;
        a.settings.tools_on_open = false;
        a.open_path_asking(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("testdata")
                .join("05_small_board.ncd"),
        );
        assert_eq!(a.modal, None);
        a.settings.tools_on_open = true;
        a.open_path_asking(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("testdata")
                .join("DRILLPRO.DCF"),
        );
        assert_eq!(a.modal, None);
        // the check box of the settings turns it off and on, and it is remembered
        a.toggle_tools_on_open();
        assert!(!a.settings.tools_on_open);
        a.toggle_tools_on_open();
        assert!(a.settings.tools_on_open);
    }

    #[test]
    fn the_hole_that_was_drilled_is_marked_and_not_the_one_the_head_goes_to_next() {
        let mut a = app();
        a.auto_ok = true;
        a.fixed_dt = Some(0.016);
        a.open_path(&testdata().join("05_small_board.ncd"));
        a.start_job();
        let order = a.drill.engine.hole_order();
        assert!(order.len() > 3);
        // until the first hole is finished no hole is marked, and when it is, it is the first of the plan and only that one
        let mut seen = 0;
        for _ in 0..400_000 {
            a.tick();
            let done = a.drill.engine.done();
            let marked: Vec<usize> = a
                .drill
                .scene
                .holes
                .iter()
                .enumerate()
                .filter(|(_, h)| h.done)
                .map(|(i, _)| i)
                .collect();
            assert_eq!(marked.len(), done.min(order.len()), "done {done}");
            for (k, &(x, y)) in order.iter().enumerate().take(done) {
                let h = a
                    .drill
                    .scene
                    .holes
                    .iter()
                    .find(|h| (h.x_mm - x).abs() < 1e-6 && (h.y_mm - y).abs() < 1e-6 && h.done);
                assert!(
                    h.is_some(),
                    "the hole {k} of the plan at ({x}, {y}) is not marked at done {done}"
                );
            }
            if done > seen {
                seen = done;
            }
            if seen >= 4 || a.running.is_none() {
                break;
            }
        }
        assert!(seen >= 4);
    }

    #[test]
    fn a_file_that_is_not_read_whole_is_not_merged_turned_or_taken() {
        let dir = std::env::temp_dir().join(format!("eh3d_bungard_unread_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let write = |name: &str, text: &str| {
            let p = dir.join(name);
            std::fs::write(&p, text).unwrap();
            p
        };
        let good = write(
            "good.ncd",
            "M48\n;FILE_FORMAT=3:3\nMETRIC,TZ\nT1C0.8\n%\nT1\nX1000Y1000\nM30\n",
        );
        // a routed slot is not a hole: writing the file again from its holes would lose it
        let slot = write(
            "slot.ncd",
            "M48\n;FILE_FORMAT=3:3\nMETRIC,TZ\nT1C0.8\n%\nT1\nX1000Y1000\nG00X2000Y2000\nM30\n",
        );
        let plot = write("good.plt", "PU0,0;PD100,200,300,300;PU;\n");
        let bad = write("bad.plt", "PU0,0;PD100,2O0,300,300;PU;\n");
        let mut a = app();
        a.archive_dir = dir.join("work");
        assert!(a.merge_sources(&[&good, &good], true).is_some());
        assert!(a.merge_sources(&[&good, &slot], true).is_none());
        assert!(a.message.is_some());
        a.message = None;
        assert!(a.merge_sources(&[&plot, &bad], false).is_none());
        assert!(a.message.is_some());
        a.rotation = 1;
        a.drill_path = Some(good.clone());
        a.route_path = Some(plot.clone());
        assert_ne!(a.source_for(&good, true), good);
        assert_eq!(a.source_for(&slot, true), slot);
        assert_ne!(a.source_for(&plot, false), plot);
        assert_eq!(a.source_for(&bad, false), bad);
        let mut a = app();
        a.open_path(&bad);
        assert!(a.route.scene.paths.is_empty());
        assert!(a.message.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
