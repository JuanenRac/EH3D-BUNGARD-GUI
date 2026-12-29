// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/addobject.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The window that adds a hole, a line or a text to the job by hand. It is an edit like any other: the file is written again in a folder of
//! its own (or a new one is made when the job has no file of that kind), the one that was opened is never touched and Undo takes it back.

use super::extra::wrap;
use super::view2d::{rotated_plot_text, Rotation};
use super::*;
use crate::jobs;
use crate::strokefont::{self, Refusal};
use crate::tool_text as words;

/// The thinnest and the thickest hole that can be typed, in mm.
const HOLE_MM: (f64, f64) = (0.05, 10.0);
/// The lowest and the highest letter, in mm.
const LETTER_MM: (f64, f64) = (1.0, 100.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum AddKind {
    #[default]
    Hole,
    Line,
    Text,
}

/// A box to type in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AddBox {
    X,
    Y,
    X2,
    Y2,
    Size,
    Height,
    Text,
}

#[derive(Debug, Default)]
pub(crate) struct AddForm {
    pub kind: AddKind,
    /// What is typed, in the units on the screen.
    pub x: String,
    pub y: String,
    pub x2: String,
    pub y2: String,
    pub size: String,
    pub height: String,
    pub text: String,
    /// The tool of the routing that mills the line or the text.
    pub pen: u8,
    /// What the last press of Add said.
    pub note: Option<String>,
}

fn boxes(kind: AddKind) -> &'static [AddBox] {
    match kind {
        AddKind::Hole => &[AddBox::X, AddBox::Y, AddBox::Size],
        AddKind::Line => &[AddBox::X, AddBox::Y, AddBox::X2, AddBox::Y2],
        AddKind::Text => &[AddBox::X, AddBox::Y, AddBox::Height, AddBox::Text],
    }
}

/// Where the rows of the window start and how far apart they are, from the top of the card.
const FIRST_ROW: f32 = 130.0;
const ROW: f32 = 52.0;

fn identity() -> Rotation {
    Rotation::new((0.0, 0.0, 0.0, 0.0), 0)
}

impl App {
    /// The values a new window starts with: the middle of the board, a drill of 0.8 mm and letters of 3 mm.
    pub(super) fn add_defaults(&mut self) {
        self.add_form.note = None;
        if self.add_form.pen == 0 {
            self.add_form.pen = self.route.base.paths.first().map_or(1, |p| p.tool.max(1));
        }
        if !self.add_form.x.is_empty() {
            return;
        }
        let (cx, cy) = self
            .board()
            .map_or((20.0, 20.0), |b| ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0));
        let shown = |a: &App, mm: f64| a.len_text(mm);
        self.add_form.x = shown(self, cx);
        self.add_form.y = shown(self, cy);
        self.add_form.x2 = shown(self, cx + 10.0);
        self.add_form.y2 = shown(self, cy);
        self.add_form.height = shown(self, 3.0);
        // a drill needs more figures than the places of the table
        self.add_form.size = if self.settings.display_mil {
            "31".into()
        } else {
            "0.8".into()
        };
    }

    pub(super) fn add_kind(&mut self, kind: AddKind) {
        self.add_form.kind = kind;
        self.add_form.note = None;
    }

    pub(super) fn add_pen(&mut self, d: i8) {
        self.add_form.pen = (i16::from(self.add_form.pen) + i16::from(d)).clamp(1, 99) as u8;
    }

    /// A typed length, in mm.
    fn typed(&self, s: &str) -> Option<f64> {
        let v: f64 = s.trim().replace(',', ".").parse().ok()?;
        v.is_finite().then(|| self.len_from_display(v))
    }

    fn on_table(&self, p: (f64, f64)) -> bool {
        (0.0..=self.table.width_mm).contains(&p.0) && (0.0..=self.table.depth_mm).contains(&p.1)
    }

    /// Adds what the window says.
    pub(super) fn add_go(&mut self) {
        if self.design_locked() {
            self.check_refused();
            return;
        }
        let note = match self.add_what() {
            Ok(()) => words::added(self.lang).to_string(),
            Err(why) => why,
        };
        self.add_form.note = Some(note);
    }

    fn add_what(&mut self) -> Result<(), String> {
        let lang = self.lang;
        let bad = || words::bad_number(lang).to_string();
        let outside = || words::outside(lang).to_string();
        let f = &self.add_form;
        let at = (
            self.typed(&f.x).ok_or_else(bad)?,
            self.typed(&f.y).ok_or_else(bad)?,
        );
        let pen = f.pen.max(1);
        match f.kind {
            AddKind::Hole => {
                let d = self.typed(&f.size).ok_or_else(bad)?;
                if !(HOLE_MM.0..=HOLE_MM.1).contains(&d) {
                    return Err(bad());
                }
                if !self.on_table(at) {
                    return Err(outside());
                }
                self.add_written(|a| a.add_hole(at, d))
            }
            AddKind::Line => {
                let to = (
                    self.typed(&f.x2).ok_or_else(bad)?,
                    self.typed(&f.y2).ok_or_else(bad)?,
                );
                if (to.0 - at.0).hypot(to.1 - at.1) < eh3d_routepro::hpgl::UNIT_MM {
                    return Err(bad());
                }
                if !(self.on_table(at) && self.on_table(to)) {
                    return Err(outside());
                }
                self.add_written(|a| a.add_paths(pen, &[vec![at, to]]))
            }
            AddKind::Text => {
                let height = self.typed(&f.height).ok_or_else(bad)?;
                if !(LETTER_MM.0..=LETTER_MM.1).contains(&height) {
                    return Err(bad());
                }
                let strokes =
                    strokefont::strokes(&f.text, at.0, at.1, height).map_err(|e| match e {
                        Refusal::Empty => words::empty_text(lang).to_string(),
                        Refusal::TooLong => words::long_text(lang).to_string(),
                        Refusal::Missing(c) => format!("{} {c}", words::missing_char(lang)),
                    })?;
                if !strokes.iter().flatten().all(|&p| self.on_table(p)) {
                    return Err(outside());
                }
                self.add_written(|a| a.add_paths(pen, &strokes))
            }
        }
    }

    /// One step of the undo round what writes the file: nothing is left of it when it could not be written.
    fn add_written(&mut self, write: impl FnOnce(&mut App) -> bool) -> Result<(), String> {
        self.push_undo();
        if write(self) {
            self.clear_selection();
            self.edited();
            Ok(())
        } else {
            if let Some(before) = self.undo.pop() {
                self.restore(before);
            }
            Err(words::not_added(self.lang).to_string())
        }
    }

    fn add_hole(&mut self, at: (f64, f64), diameter: f64) -> bool {
        let (unit, offset, scale) = self
            .drill
            .engine
            .settings()
            .map_or((0.0254, (0.0, 0.0), (1.0, 1.0)), |s| {
                (s.unit.mm(), s.offset_mm, s.scale)
            });
        // the loader applies the scale and then the offset of the machine: the file takes the place before both
        let x = ((at.0 - offset.0) / scale.0 / unit).round() as i32;
        let y = ((at.1 - offset.1) / scale.1 / unit).round() as i32;
        let same = |d: f64| (d - diameter).abs() < 0.005;
        if self.drill_path.is_some() {
            let before = self.drill.base.holes.len();
            let written = self.edit_drill(|f, _, _| {
                let mut used: Vec<u8> = f.tools.clone();
                used.extend(f.holes.iter().map(|h| h.tool));
                let tool = used
                    .iter()
                    .copied()
                    .find(|&t| same(jobs::tool_diameter(t, &f.diameters, f.metric)))
                    .or_else(|| (1..=99).find(|t| !used.contains(t)));
                let Some(tool) = tool else { return };
                if !used.contains(&tool) {
                    let declared = if f.metric { diameter } else { diameter / 25.4 };
                    f.diameters.retain(|(t, _)| *t != tool);
                    f.diameters.push((tool, declared));
                    f.tools.push(tool);
                }
                f.holes.push(eh3d_drillpro::ncd::Hole {
                    tool,
                    x_mil: x,
                    y_mil: y,
                });
            });
            return written && self.drill.base.holes.len() == before + 1;
        }
        let text = format!(
            "M48\n{}T01C{}\n%\nT01\nX{x}Y{y}\nM30\n",
            eh3d_drillpro::ncd::MILS_DECLARATION,
            diameter / 25.4
        );
        let out = self.edit_dir().join("added.ncd");
        if std::fs::write(&out, text).is_err() {
            return false;
        }
        self.load_drill(&out);
        self.job_drill = !self.drill.scene.holes.is_empty();
        self.job_drill
    }

    fn add_paths(&mut self, pen: u8, strokes: &[Vec<(f64, f64)>]) -> bool {
        let offset = self
            .route
            .engine
            .settings()
            .map_or((0.0, 0.0), |s| s.offset_mm);
        let u = eh3d_routepro::hpgl::UNIT_MM;
        let lines: Vec<eh3d_routepro::hpgl::Polyline> = strokes
            .iter()
            .map(|s| eh3d_routepro::hpgl::Polyline {
                pen,
                points: s
                    .iter()
                    .map(|&(x, y)| {
                        (
                            ((x - offset.0) / u).round() as i32,
                            ((y - offset.1) / u).round() as i32,
                        )
                    })
                    .collect(),
            })
            .collect();
        if self.route_path.is_some() {
            let before = self.route.base.paths.len();
            let written = self.edit_route(|p, _, _| p.paths.extend(lines));
            return written && self.route.base.paths.len() > before;
        }
        let mut plot = eh3d_routepro::hpgl::parse("IN;");
        plot.paths.extend(lines);
        let out = self.edit_dir().join("added.plt");
        if std::fs::write(&out, rotated_plot_text(&plot, &identity())).is_err() {
            return false;
        }
        self.load_route(&out);
        self.job_route = !self.route.scene.paths.is_empty();
        self.job_route
    }

    pub(super) fn paint_add(&self, cv: &mut Cv) {
        let t = cv.t.clone();
        let lang = self.lang;
        let f = &self.add_form;
        let (x, y) = self.modal_card(cv, words::add_title(lang), 590.0);
        for (i, (kind, label)) in [
            (AddKind::Hole, words::hole(lang)),
            (AddKind::Line, words::line(lang)),
            (AddKind::Text, words::text(lang)),
        ]
        .into_iter()
        .enumerate()
        {
            cv.chip(
                x + 30.0 + i as f32 * 230.0,
                y + 70.0,
                220.0,
                42.0,
                label,
                f.kind == kind,
                Act::AddKind(kind),
            );
        }
        let label = |cv: &mut Cv, row: usize, s: &str| {
            cv.text_fit(
                x + 30.0,
                y + FIRST_ROW + row as f32 * ROW + 24.0,
                Align2::LEFT_BOTTOM,
                s,
                17.0,
                col(cv.t.text),
                230.0,
            );
        };
        for (row, b) in boxes(f.kind).iter().enumerate() {
            let name = match b {
                AddBox::X if f.kind == AddKind::Line => words::start_x(lang),
                AddBox::Y if f.kind == AddKind::Line => words::start_y(lang),
                AddBox::X => "X",
                AddBox::Y => "Y",
                AddBox::X2 => words::end_x(lang),
                AddBox::Y2 => words::end_y(lang),
                AddBox::Size => words::diameter(lang),
                AddBox::Height => words::height(lang),
                AddBox::Text => words::text(lang),
            };
            label(cv, row, name);
            if *b != AddBox::Text {
                cv.text(
                    x + 530.0,
                    y + FIRST_ROW + row as f32 * ROW + 24.0,
                    Align2::LEFT_BOTTOM,
                    self.len_unit(),
                    15.0,
                    col(t.dim),
                );
            }
        }
        if f.kind != AddKind::Hole {
            let row = boxes(f.kind).len();
            label(cv, row, words::pen(lang));
            let top = y + FIRST_ROW + row as f32 * ROW;
            cv.chip(x + 270.0, top, 54.0, 36.0, "-", false, Act::AddPen(-1));
            cv.text(
                x + 364.0,
                top + 26.0,
                Align2::CENTER_BOTTOM,
                &format!("{:02}", f.pen.max(1)),
                20.0,
                col(t.text),
            );
            cv.chip(x + 404.0, top, 54.0, 36.0, "+", false, Act::AddPen(1));
        }
        if let Some(note) = &f.note {
            for (i, l) in wrap(note, 70).iter().take(2).enumerate() {
                cv.text(
                    x + 30.0,
                    y + 420.0 + i as f32 * 22.0,
                    Align2::LEFT_BOTTOM,
                    l,
                    16.0,
                    col(t.accent),
                );
            }
        }
        for (i, l) in wrap(words::add_hint(lang), 76).iter().take(3).enumerate() {
            cv.text(
                x + 30.0,
                y + 478.0 + i as f32 * 20.0,
                Align2::LEFT_BOTTOM,
                l,
                14.0,
                col(t.dim),
            );
        }
        cv.chip(
            x + 30.0,
            y + 530.0,
            220.0,
            42.0,
            words::add(lang),
            true,
            Act::AddGo,
        );
        cv.chip(
            x + 490.0,
            y + 530.0,
            220.0,
            42.0,
            words::close(lang),
            false,
            Act::CloseModal,
        );
    }

    /// The boxes to type in, over the card.
    pub(super) fn add_fields(&mut self, ctx: &egui::Context) {
        let u = self.ui_scale;
        let kind = self.add_form.kind;
        for (row, b) in boxes(kind).iter().enumerate() {
            let pos = Pos2::new(
                self.ui_origin.x + 700.0 * u,
                self.ui_origin.y + (130.0 + FIRST_ROW + row as f32 * ROW + 2.0) * u,
            );
            let f = &mut self.add_form;
            let (buf, width) = match b {
                AddBox::X => (&mut f.x, 220.0),
                AddBox::Y => (&mut f.y, 220.0),
                AddBox::X2 => (&mut f.x2, 220.0),
                AddBox::Y2 => (&mut f.y2, 220.0),
                AddBox::Size => (&mut f.size, 220.0),
                AddBox::Height => (&mut f.height, 220.0),
                AddBox::Text => (&mut f.text, 420.0),
            };
            egui::Area::new(egui::Id::unique(("add-field", *b as usize)))
                .fixed_pos(pos)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    super::look::text_box(
                        ui,
                        egui::TextEdit::singleline(buf)
                            .desired_width(width * u)
                            .char_limit(strokefont::MAX_CHARS)
                            .font(FontId::proportional(18.0 * u)),
                    );
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;

    fn app(files: &[&str]) -> App {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("eh3d-bg-add-{}-{n}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        for f in [
            "DRILLPRO.DCF",
            "DRILLPRO.DTD",
            "ROUTEPRO.RCF",
            "ROUTEPRO.RTD",
            "05_small_board.ncd",
            "05_board_outline.plt",
        ] {
            std::fs::copy(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("testdata")
                    .join(f),
                dir.join(f),
            )
            .unwrap();
        }
        let mut a = App::new(&Options {
            data: Some(dir.clone()),
            screen: Some(Screen::Viewer),
            ..Default::default()
        });
        for f in files {
            a.open_path(&dir.join(f));
        }
        a
    }

    fn fill(a: &mut App, kind: AddKind, at: (f64, f64)) {
        a.act(Act::Show(Modal::Add));
        a.act(Act::AddKind(kind));
        a.add_form.x = a.len_text(at.0);
        a.add_form.y = a.len_text(at.1);
    }

    #[test]
    fn a_hole_is_added_without_touching_the_file_and_undo_takes_it_back() {
        let mut a = app(&["05_small_board.ncd", "05_board_outline.plt"]);
        let original = a.drill_path.clone().unwrap();
        let before = std::fs::read(&original).unwrap();
        let holes = a.drill.base.holes.clone();
        fill(&mut a, AddKind::Hole, (30.0, 30.0));
        a.add_form.size = a.len_text(2.0);
        a.act(Act::AddGo);
        assert_eq!(a.add_form.note.as_deref(), Some(words::added(a.lang)));
        assert_eq!(a.drill.base.holes.len(), holes.len() + 1);
        let new = a.drill.base.holes.last().unwrap();
        assert!((new.x_mm - 30.0).abs() < 0.1 && (new.y_mm - 30.0).abs() < 0.1);
        assert!((new.diameter_mm - 2.0).abs() < 0.06);
        assert_eq!(std::fs::read(&original).unwrap(), before);
        assert_ne!(a.drill_path.as_ref(), Some(&original));
        a.undo_edit();
        assert_eq!(a.drill.base.holes, holes);
    }

    #[test]
    fn a_line_and_a_text_are_added_to_the_routing() {
        let mut a = app(&["05_board_outline.plt"]);
        let paths = a.route.base.paths.len();
        fill(&mut a, AddKind::Line, (20.0, 20.0));
        a.add_form.x2 = a.len_text(40.0);
        a.add_form.y2 = a.len_text(20.0);
        a.act(Act::AddGo);
        assert_eq!(a.route.base.paths.len(), paths + 1);
        fill(&mut a, AddKind::Text, (20.0, 30.0));
        a.add_form.text = "EH3D".into();
        a.add_form.height = a.len_text(5.0);
        a.act(Act::AddGo);
        assert!(a.route.base.paths.len() > paths + 5);
        a.undo_edit();
        a.undo_edit();
        assert_eq!(a.route.base.paths.len(), paths);
    }

    #[test]
    fn a_job_without_a_file_of_that_kind_gets_one_and_undo_empties_it_again() {
        let mut a = app(&[]);
        fill(&mut a, AddKind::Hole, (30.0, 30.0));
        a.act(Act::AddGo);
        assert_eq!(a.drill.base.holes.len(), 1);
        assert!(a.program_runs(Program::Drill));
        fill(&mut a, AddKind::Line, (20.0, 20.0));
        a.add_form.x2 = a.len_text(40.0);
        a.add_form.y2 = a.len_text(25.0);
        a.act(Act::AddGo);
        assert_eq!(a.route.base.paths.len(), 1);
        a.undo_edit();
        a.undo_edit();
        assert!(a.drill.scene.holes.is_empty() && a.route.scene.paths.is_empty());
        assert!(!a.program_runs(Program::Drill) && !a.program_runs(Program::Route));
        a.redo_edit();
        assert_eq!(a.drill.base.holes.len(), 1);
        assert!(a.program_runs(Program::Drill));
    }

    #[test]
    fn what_cannot_be_milled_changes_nothing() {
        let mut a = app(&["05_board_outline.plt"]);
        let paths = a.route.base.paths.len();
        fill(&mut a, AddKind::Text, (20.0, 20.0));
        a.add_form.text = "漢".into();
        a.act(Act::AddGo);
        assert!(a.add_form.note.as_ref().unwrap().ends_with('漢'));
        fill(&mut a, AddKind::Line, (-5.0, 20.0));
        a.act(Act::AddGo);
        assert_eq!(a.add_form.note.as_deref(), Some(words::outside(a.lang)));
        a.add_form.x = "abc".into();
        a.act(Act::AddGo);
        assert_eq!(a.add_form.note.as_deref(), Some(words::bad_number(a.lang)));
        assert_eq!(a.route.base.paths.len(), paths);
        assert!(a.undo.is_empty());
    }
}
