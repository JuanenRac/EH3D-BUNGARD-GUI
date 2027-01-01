// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/numedit.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Typing a number: every value that has buttons to step it can also be clicked and written with the keyboard (Enter or a click
//! elsewhere accepts it, Esc leaves it as it was), and the tools can be given their default values or any value of the operator.

use super::board::{specs, CellSpec};
use super::extra::Field;
use super::*;
use crate::boards::Core;

/// A value that can be typed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum EditTarget {
    Field(Field),
    /// A cell of the tool table: the program, the row and the column.
    ToolCell(Program, usize, usize),
    /// The width (true) or the depth (false) of the board.
    BoardSize(bool),
    /// The name that the operator gives to the machine, and its make and model (free text, not numbers).
    MachineName,
    MachineMake,
    /// The words typed to search the list of materials (free text, the list follows every letter).
    MaterialSearch,
    /// The thickness (mm) and the copper (um) of a board whose material gives none: the person types them.
    BoardThickness,
    BoardCopper,
}

/// The box that is being typed in: where it is on the canvas (design units), how wide and what it holds.
pub(crate) struct NumEdit {
    pub target: EditTarget,
    pub text: String,
    pub pos: (f32, f32),
    pub w: f32,
    pub fresh: bool,
    /// The text the box was opened with: left as it is, nothing is taken.
    pub was: String,
}

impl App {
    /// The value now, as a number.
    fn edit_value(&self, t: EditTarget) -> Option<f64> {
        Some(match t {
            EditTarget::Field(f) => match f {
                Field::Columns => self.panel.columns as f64,
                Field::Rows => self.panel.rows as f64,
                Field::SpacingX => self.len_to_display(self.panel.spacing.0),
                Field::SpacingY => self.len_to_display(self.panel.spacing.1),
                Field::TableW => self.len_to_display(self.table.width_mm),
                Field::TableD => self.len_to_display(self.table.depth_mm),
                Field::TabCount => self.panel.tab_count as f64,
                Field::LevCols => self.level.cols as f64,
                Field::LevRows => self.level.rows as f64,
                Field::TabWidth => self.len_to_display(self.panel.tab_width),
                Field::FillTool => self.panel.fill_tool_mm,
                Field::BarN => self.bar_value(f)?,
                Field::BarFx
                | Field::BarFy
                | Field::BarFz
                | Field::BarLx
                | Field::BarLy
                | Field::BarLz
                | Field::BarToolLen
                | Field::BarRing
                | Field::BarClear
                | Field::BarApproach => self.len_to_display(self.bar_value(f)?),
            },
            EditTarget::ToolCell(p, row, c) => self
                .used_tools(p)
                .get(row)?
                .cells
                .get(c)?
                .trim()
                .parse()
                .ok()?,
            EditTarget::MachineName | EditTarget::MachineMake | EditTarget::MaterialSearch => {
                return None
            }
            EditTarget::BoardThickness => self.board.thickness_mm,
            EditTarget::BoardCopper => self.board.copper_um,
            EditTarget::BoardSize(width) => {
                let (w, d) = self
                    .board
                    .size_mm
                    .or_else(|| self.board_rect().map(|(a, b, c, e)| (c - a, e - b)))?;
                self.len_to_display(if width { w } else { d })
            }
        })
    }

    /// Opens the box over a value, with its text selected.
    pub(crate) fn start_edit(&mut self, target: EditTarget, x: f32, y: f32, w: f32) {
        self.commit_edit();
        if matches!(
            target,
            EditTarget::MachineName | EditTarget::MachineMake | EditTarget::MaterialSearch
        ) {
            let text = match target {
                EditTarget::MachineName => self.settings.machine_name.clone(),
                EditTarget::MaterialSearch => self.mat_query.clone(),
                _ => self.settings.machine_make.clone(),
            };
            self.edit = Some(NumEdit {
                target,
                was: text.clone(),
                text,
                pos: (x, y),
                w,
                fresh: true,
            });
            return;
        }
        let Some(v) = self.edit_value(target) else {
            return;
        };
        let text = if (v - v.round()).abs() < 1e-9 {
            format!("{v:.0}")
        } else {
            format!("{v:.2}")
        };
        self.edit = Some(NumEdit {
            target,
            was: text.clone(),
            text,
            pos: (x, y),
            w,
            fresh: true,
        });
    }

    /// Takes what was typed: a number (the comma is taken as the decimal point) becomes the value, anything else leaves it as it was.
    pub(crate) fn commit_edit(&mut self) {
        let Some(ed) = self.edit.take() else {
            return;
        };
        if ed.target == EditTarget::MaterialSearch {
            self.set_mat_query(&ed.text);
            return;
        }
        if matches!(ed.target, EditTarget::MachineName | EditTarget::MachineMake) {
            // free text on one line, at most forty letters
            let text: String = ed
                .text
                .replace(['\r', '\n'], " ")
                .trim()
                .chars()
                .take(40)
                .collect();
            match ed.target {
                EditTarget::MachineName => self.settings.machine_name = text,
                _ => self.settings.machine_make = text,
            }
            self.remember_settings();
            return;
        }
        // the text shows two decimals: taking it back unchanged would round a value nobody touched
        if ed.text == ed.was {
            return;
        }
        let Ok(v) = ed.text.trim().replace(',', ".").parse::<f64>() else {
            return;
        };
        if !v.is_finite() {
            return;
        }
        match ed.target {
            EditTarget::Field(f) => {
                let now = self.edit_value(ed.target).unwrap_or(v);
                self.adjust(f, (v - now) as f32);
            }
            EditTarget::ToolCell(p, row, c) => self.tool_set(p, row, c, v),
            EditTarget::BoardSize(width) => {
                let now = self.edit_value(ed.target).unwrap_or(v);
                self.board_adjust(width, (v - now) as f32);
            }
            EditTarget::BoardThickness => self.board_set_value(true, v),
            EditTarget::BoardCopper => self.board_set_value(false, v),
            EditTarget::MachineName | EditTarget::MachineMake | EditTarget::MaterialSearch => {}
        }
    }

    /// The box over the window, drawn by egui (the canvas has no text boxes of its own).
    pub(super) fn edit_overlay(&mut self, ctx: &egui::Context) {
        let Some(mut ed) = self.edit.take() else {
            return;
        };
        let u = self.ui_scale;
        let pos = Pos2::new(
            self.ui_origin.x + ed.pos.0 * u,
            self.ui_origin.y + ed.pos.1 * u,
        );
        let mut finished = false;
        egui::Area::new(egui::Id::unique("number-edit"))
            .fixed_pos(pos)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let mut out = super::look::text_box_show(
                    ui,
                    egui::TextEdit::singleline(&mut ed.text)
                        .desired_width(ed.w * u)
                        .font(FontId::proportional(19.0 * u))
                        .align(Align2::CENTER_CENTER),
                );
                if ed.fresh {
                    out.response.request_focus();
                    let n = ed.text.chars().count();
                    out.state
                        .cursor
                        .set_char_range(Some(egui::text::CCursorRange::two(
                            egui::text::CCursor::new(0),
                            egui::text::CCursor::new(n),
                        )));
                    out.state.store(ui.ctx(), out.response.id);
                    ed.fresh = false;
                } else if !out.response.has_focus() && !egui::Popup::is_any_open(ui.ctx()) {
                    // the box ends when it has lost the keyboard, but not while the menu of the right button over it is open
                    finished = true;
                }
            });
        if ed.target == EditTarget::MaterialSearch && !finished {
            // the list follows every letter
            let text = ed.text.clone();
            self.set_mat_query(&text);
        }
        self.edit = Some(ed);
        if finished {
            self.commit_edit();
        }
    }

    // ------------------------------------------------------------------------------------------ the tools

    /// Gives a cell of the tool table the typed value, kept inside what the cell can hold.
    pub(crate) fn tool_set(&mut self, p: Program, row: usize, col_i: usize, v: f64) {
        if self.numbers_held() {
            return;
        }
        let kind = self.engine_of(p).kind();
        let Some(spec) = specs(kind).get(col_i) else {
            return;
        };
        let all = self.engine_of(p).tool_rows();
        let Some(mut r) = all.into_iter().filter(|r| r.name.is_some()).nth(row) else {
            return;
        };
        if let Some(cell) = r.cells.get_mut(col_i) {
            *cell = format_cell(spec, v);
        }
        self.side_mut(p).engine.apply_tool_rows(&[r]);
        self.saved = false;
        self.unsaved_tools = true;
    }

    /// The default values of one tool (by the diameter of its drill, or a router of 2 mm, and the material of the board).
    pub(crate) fn tool_default(&mut self, p: Program, row: usize) {
        if self.numbers_held() {
            return;
        }
        let core: Core = self.board.material().core;
        let rows = self.used_tools(p);
        let Some(tool) = rows.get(row).and_then(|r| r.name) else {
            return;
        };
        self.tool_bits.retain(|(q, n, _)| (*q, *n) != (p, tool));
        let values: Vec<f64> = match p {
            Program::Drill => {
                let d = self
                    .drill
                    .scene
                    .holes
                    .iter()
                    .find(|h| h.tool == tool)
                    .map_or(1.0, |h| h.diameter_mm);
                let (e, f, r) = crate::defaults::drill(d, core);
                vec![e, f as f64, r as f64]
            }
            Program::Route => {
                let (d, n, xy, z, r) = crate::defaults::route(core);
                vec![d, n as f64, xy as f64, z as f64, r as f64]
            }
        };
        for (c, v) in values.into_iter().enumerate() {
            self.tool_set(p, row, c, v);
        }
    }

    /// The default values of every tool of the job.
    pub(crate) fn tools_defaults(&mut self) {
        if self.numbers_held() {
            return;
        }
        for p in [Program::Drill, Program::Route] {
            for row in 0..self.used_tools(p).len() {
                self.tool_default(p, row);
            }
        }
    }
}

/// The text of a value in a cell: with two decimals where the cell has them, whole otherwise, kept inside its limits.
pub(crate) fn format_cell(spec: &CellSpec, v: f64) -> String {
    let v = v.clamp(spec.min, spec.max);
    if spec.decimals {
        format!("{v:.2}")
    } else {
        format!("{v:.0}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;
    use std::path::{Path, PathBuf};

    fn testdata() -> PathBuf {
        // a copy of the data, so that saving never touches the files of the repository
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("eh3d-bg-numedit-{}-{n}", std::process::id()));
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
        dir
    }

    fn app() -> App {
        let dir = testdata();
        let mut a = App::new(&Options {
            data: Some(dir.clone()),
            screen: Some(Screen::Viewer),
            ..Default::default()
        });
        a.open_path(&dir.join("05_small_board.ncd"));
        a.open_path(&dir.join("05_board_outline.plt"));
        a
    }

    #[test]
    fn a_typed_value_becomes_the_value() {
        let mut a = app();
        a.start_edit(EditTarget::Field(Field::TableW), 0.0, 0.0, 100.0);
        a.edit.as_mut().unwrap().text = "612".into();
        a.commit_edit();
        assert_eq!(a.table.width_mm, 612.0);
        // the comma is a decimal point; text that is not a number leaves the value as it was
        a.start_edit(EditTarget::Field(Field::SpacingX), 0.0, 0.0, 100.0);
        a.edit.as_mut().unwrap().text = "7,5".into();
        a.commit_edit();
        assert_eq!(a.panel.spacing.0, 7.5);
        a.start_edit(EditTarget::Field(Field::SpacingX), 0.0, 0.0, 100.0);
        a.edit.as_mut().unwrap().text = "abc".into();
        a.commit_edit();
        assert_eq!(a.panel.spacing.0, 7.5);
    }

    #[test]
    fn the_cells_of_the_tools_take_typed_values_within_their_limits() {
        let mut a = app();
        let before = a.used_tools(Program::Drill)[0].cells[1].clone();
        a.start_edit(EditTarget::ToolCell(Program::Drill, 0, 1), 0.0, 0.0, 100.0);
        assert_eq!(
            a.edit.as_ref().unwrap().text.trim(),
            before.trim().trim_start_matches('0')
        );
        a.edit.as_mut().unwrap().text = "1234".into();
        a.commit_edit();
        assert_eq!(
            a.used_tools(Program::Drill)[0].cells[1]
                .trim()
                .parse::<f64>()
                .unwrap(),
            1234.0
        );
        a.tool_set(Program::Drill, 0, 2, 5_000_000.0);
        assert_eq!(
            a.used_tools(Program::Drill)[0].cells[2]
                .trim()
                .parse::<f64>()
                .unwrap(),
            99_999.0
        );
    }

    #[test]
    fn the_default_values_come_from_the_diameter_and_the_material() {
        let mut a = app();
        a.tools_defaults();
        for r in a.used_tools(Program::Route) {
            assert_eq!(r.cells[0].trim().parse::<f64>().unwrap(), 0.1);
        }
        let rows = a.used_tools(Program::Drill);
        let big = rows.iter().find(|r| r.name == Some(32)).unwrap();
        let small = rows.iter().find(|r| r.name == Some(8)).unwrap();
        let rpm =
            |r: &eh3d_drillpro::classic::engine::ToolRow| r.cells[2].trim().parse::<u32>().unwrap();
        assert!(rpm(small) > rpm(big));
        assert_eq!(
            a.used_tools(Program::Route)[0].cells[1]
                .trim()
                .parse::<u32>()
                .unwrap(),
            1
        );
    }

    #[test]
    fn the_simulation_follows_the_speed_chosen() {
        let steps = |speed: f32| {
            let mut a = app();
            a.settings.sim_speed = speed;
            a.auto_ok = true;
            a.fixed_dt = Some(0.016);
            a.start_job();
            let mut n = 0;
            while a.running.is_some() && n < 5_000_000 {
                a.tick();
                n += 1;
            }
            n
        };
        assert!(steps(10.0) < steps(1.0));
    }
}
