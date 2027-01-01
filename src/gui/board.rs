// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/board.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The board of the job and the tools of the job: the library of base materials with its window, the tool table with its window, and the
//! list of tools of the left card (drilling and routing, which one is working).

use super::extra::wrap;
use super::*;
use crate::boards::{self, Sides};
use eh3d_drillpro::protocol::sound::Cue;

/// The materials of the list that the Board window shows at once.
pub(super) const MAT_ROWS: usize = 14;
use eh3d_drillpro::classic::engine::{Kind as EngineKind, ToolRow};

/// A choice in the window of the board.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum BoardPick {
    Maker(usize),
    /// The type the list is narrowed to (0: all types).
    Family(usize),
    /// Clears the words typed to search the list.
    ClearSearch,
    Material(usize),
    Thickness(usize),
    Copper(usize),
    /// A thickness (mm) or a copper (um) written by the person, for a material whose maker gives none.
    ThicknessValue(f64),
    CopperValue(f64),
    Layers(u8),
    /// A standard format of the material (by its place), or the size of the files of the job (`None`).
    Size(Option<usize>),
}

/// One tool of the job as the left card shows it.
pub(crate) struct ToolLine {
    pub prog: Program,
    pub tool: u8,
    pub main: String,
    pub detail: String,
    pub n: usize,
    pub done: usize,
    /// The holes of a drill or the paths of a routing tool, and how many are done (the count that is written on the row).
    pub count: usize,
    pub count_done: usize,
    pub color: usize,
}

/// How a cell of the tool table is edited: the smallest and the largest value, whether it has decimals, and the size of a step.
pub(super) struct CellSpec {
    pub(super) label: Text,
    pub(super) min: f64,
    pub(super) max: f64,
    pub(super) decimals: bool,
    pub(super) step: f64,
}

/// The colour dot of a tool: full when the tool is in the job, a ring when it is switched off.
fn paint_dot(cv: &mut Cv, x: f32, y: f32, c: Color32, on: bool) {
    let centre = cv.pt(x, y);
    if on {
        cv.p.circle_filled(centre, 7.0 * cv.u, c);
    } else {
        cv.p.circle_stroke(centre, 7.0 * cv.u, Stroke::new(1.6 * cv.u, alpha(c, 130)));
    }
}

pub(super) fn specs(kind: EngineKind) -> &'static [CellSpec] {
    match kind {
        EngineKind::Drill => &[
            CellSpec {
                label: Text::LblExtraStroke,
                min: 0.0,
                max: 20.0,
                decimals: true,
                step: 0.1,
            },
            CellSpec {
                label: Text::LblFeed,
                min: 10.0,
                max: 9999.0,
                decimals: false,
                step: 50.0,
            },
            CellSpec {
                label: Text::LblSpeedRpm,
                min: 1000.0,
                max: 99999.0,
                decimals: false,
                step: 1000.0,
            },
        ],
        EngineKind::Route => &[
            CellSpec {
                label: Text::LblDepthMm,
                min: 0.0,
                max: 20.0,
                decimals: true,
                step: 0.1,
            },
            CellSpec {
                label: Text::LblPasses,
                min: 1.0,
                max: 99.0,
                decimals: false,
                step: 1.0,
            },
            CellSpec {
                label: Text::LblFeedXy,
                min: 10.0,
                max: 9999.0,
                decimals: false,
                step: 50.0,
            },
            CellSpec {
                label: Text::LblFeedZ,
                min: 10.0,
                max: 9999.0,
                decimals: false,
                step: 50.0,
            },
            CellSpec {
                label: Text::LblSpeedRpm,
                min: 1000.0,
                max: 99999.0,
                decimals: false,
                step: 1000.0,
            },
        ],
    }
}

/// The rows of tools the window shows at once: with both headings they end above its foot.
pub(super) const TOOL_WINDOW_ROWS: usize = 10;

impl App {
    pub(super) fn engine_of(&self, p: Program) -> &dyn ClassicEngine {
        match p {
            Program::Drill => &*self.drill.engine,
            Program::Route => &*self.route.engine,
        }
    }

    /// The tools the file of a program uses, with their values.
    pub(crate) fn used_tools(&self, p: Program) -> Vec<ToolRow> {
        self.engine_of(p)
            .tool_rows()
            .into_iter()
            .filter(|r| r.name.is_some())
            .collect()
    }

    /// The tools of the job, drilling first and then routing, one line each.
    pub(crate) fn tool_lines(&self) -> Vec<ToolLine> {
        let mut lines = Vec::new();
        let rows = self.used_tools(Program::Drill);
        let mut tools: Vec<u8> = self.drill.scene.holes.iter().map(|h| h.tool).collect();
        tools.sort_unstable();
        tools.dedup();
        for t in tools {
            let mine: Vec<_> = self
                .drill
                .scene
                .holes
                .iter()
                .filter(|h| h.tool == t)
                .collect();
            let row = rows.iter().find(|r| r.name == Some(t));
            let cell = |i: usize| {
                row.and_then(|r| r.cells.get(i))
                    .cloned()
                    .unwrap_or_default()
            };
            lines.push(ToolLine {
                prog: Program::Drill,
                tool: t,
                main: format!("{:.2} mm", mine[0].diameter_mm),
                detail: format!(
                    "{} {}  {}/min  {} rpm",
                    mine.len(),
                    self.tr(Text::Holes),
                    cell(1).trim(),
                    cell(2).trim()
                ),
                n: mine.len(),
                done: mine.iter().filter(|h| h.done).count(),
                count: mine.len(),
                count_done: mine.iter().filter(|h| h.done).count(),
                color: lines.len(),
            });
        }
        let rows = self.used_tools(Program::Route);
        let mut tools: Vec<u8> = self.route.scene.paths.iter().map(|q| q.tool).collect();
        tools.sort_unstable();
        tools.dedup();
        for t in tools {
            let mine: Vec<_> = self
                .route
                .scene
                .paths
                .iter()
                .filter(|q| q.tool == t)
                .collect();
            let row = rows.iter().find(|r| r.name == Some(t));
            let cell = |i: usize| {
                row.and_then(|r| r.cells.get(i))
                    .cloned()
                    .unwrap_or_default()
            };
            let points: usize = mine.iter().map(|q| q.points.len()).sum();
            lines.push(ToolLine {
                prog: Program::Route,
                tool: t,
                main: format!("{} {t}", self.tr(Text::Routing)),
                detail: format!(
                    "{}  {}/min  {} rpm",
                    cell(0).trim(),
                    cell(2).trim(),
                    cell(4).trim()
                ),
                n: points,
                done: mine.iter().map(|q| q.reached).sum(),
                count: mine.len(),
                count_done: mine
                    .iter()
                    .filter(|q| q.points.len() > 1 && q.reached >= q.points.len())
                    .count(),
                color: lines.len(),
            });
        }
        lines
    }

    /// The colour index of each routing tool, the same as its swatch in the list of tools, so a path in the views is drawn in the colour of the tool that cuts it.
    pub(super) fn route_tool_colors(&self) -> Vec<(u8, usize)> {
        self.tool_lines()
            .into_iter()
            .filter(|l| l.prog == Program::Route)
            .map(|l| (l.tool, l.color))
            .collect()
    }

    /// How deep each routing tool cuts, in mm, from the first column of its row in the list of tools (a text that is not a number is left out: the path is then drawn on top
    /// of the board, as before).
    pub(super) fn route_tool_depths(&self) -> Vec<(u8, f64)> {
        self.used_tools(Program::Route)
            .into_iter()
            .filter_map(|r| {
                let depth = r.cells.first()?.trim().parse::<f64>().ok()?;
                Some((r.name?, depth))
            })
            .collect()
    }

    /// The top of the left card below the name of the file: the board and then the tools, each marked as drilling or routing and the
    /// one that is working lit. Returns where the next thing goes.
    pub(super) fn paint_job_tools(&self, cv: &mut Cv, y0: f32, max_y: f32) -> f32 {
        let t = cv.t.clone();
        // the card is as wide as the person dragged it: what is inside takes that width
        let lw = crate::panes::split(self.panes.0, self.panes.1).0;
        let lines = self.tool_lines();
        let (drills, routes) = (
            lines.iter().filter(|l| l.prog == Program::Drill).count(),
            lines.iter().filter(|l| l.prog == Program::Route).count(),
        );
        let kind = match (drills > 0, routes > 0) {
            (true, true) => format!("{} + {}", self.tr(Text::Drilling), self.tr(Text::Routing)),
            (true, false) => self.tr(Text::Drilling).to_string(),
            (false, true) => self.tr(Text::Routing).to_string(),
            (false, false) => String::new(),
        };
        let _ = kind;
        {
            // the drilling and the routing of the job, each switched on or off; both on: one after the other
            let mut x = 38.0;
            for (n, (p, label)) in [
                (Program::Drill, self.tr(Text::Drilling)),
                (Program::Route, self.tr(Text::Routing)),
            ]
            .into_iter()
            .filter(|(p, _)| match p {
                Program::Drill => drills > 0,
                Program::Route => routes > 0,
            })
            .enumerate()
            {
                if n > 0 {
                    let r = cv.text(x, y0, Align2::LEFT_BOTTOM, "+", 13.0, col(t.dim));
                    x = r.max.x / cv.u + 6.0;
                }
                let on = match p {
                    Program::Drill => self.job_drill,
                    Program::Route => self.job_route,
                };
                let r = cv.text(
                    x,
                    y0,
                    Align2::LEFT_BOTTOM,
                    &if on {
                        label.to_string()
                    } else {
                        format!("({label})")
                    },
                    13.0,
                    if on { col(t.accent) } else { col(t.dim) },
                );
                cv.hits.push((r.expand(4.0), Act::JobPart(p)));
                x = r.max.x / cv.u + 6.0;
            }
        }
        cv.text(
            38.0,
            y0 + 20.0,
            Align2::LEFT_BOTTOM,
            &self.material_label(self.board.material()),
            13.0,
            col(t.text),
        );
        cv.text(
            38.0,
            y0 + 38.0,
            Align2::LEFT_BOTTOM,
            &if self.board.has_no_copper() {
                format!(
                    "{:.2} mm - {}",
                    self.board.thickness_mm,
                    self.tr(Text::LblNoCopper)
                )
            } else {
                format!(
                    "{:.2} mm - {:.0} um Cu - {}",
                    self.board.thickness_mm,
                    self.board.copper_um,
                    if self.board.layers == 1 {
                        self.tr(Text::LblOneSide)
                    } else {
                        self.tr(Text::LblTwoSides)
                    }
                )
            },
            12.0,
            col(t.dim),
        );
        cv.hits.push((
            cv.rect(30.0, y0 - 16.0, lw - 20.0, 60.0),
            Act::Show(Modal::Board),
        ));
        let working = self
            .running
            .and_then(|p| self.running_view().and_then(|v| v.tool).map(|n| (p, n)));
        // the rows that fit between here and the layers; with more tools than that the list scrolls (bar at its side, wheel over it)
        let first_y = y0 + 52.0;
        // on a model with the tool changer the button of the places of the tools in the bar goes under the list
        let reserve = if self.has_changer() { 38.0 } else { 0.0 };
        let fit = (((max_y - first_y - reserve) / 52.0).floor().max(1.0)) as usize;
        let total = lines.len();
        let shown = total.min(fit);
        let first = self.tool_scroll.min(total.saturating_sub(shown));
        let mut y = first_y;
        for l in lines.iter().skip(first).take(shown) {
            let c = col(t.size_color(l.color));
            let lit = working == Some((l.prog, l.tool));
            let r = cv.rect(38.0, y, lw - 36.0, 48.0);
            let (hover, down) = cv.touch(r);
            let base = if lit {
                // the tool that is working breathes
                let k = 0.25 + 0.2 * wave(cv.time, 1.8);
                let p = col(t.panel_raised);
                Color32::from_rgb(
                    (p.r() as f32 + (c.r() as f32 - p.r() as f32) * k) as u8,
                    (p.g() as f32 + (c.g() as f32 - p.g() as f32) * k) as u8,
                    (p.b() as f32 + (c.b() as f32 - p.b() as f32) * k) as u8,
                )
            } else {
                col(t.panel_raised)
            };
            cv.raised(r, 6.0 * cv.u, base, hover, down);
            if lit {
                cv.p.rect_stroke(
                    r,
                    6.0 * cv.u,
                    Stroke::new(1.6 * cv.u, c),
                    StrokeKind::Inside,
                );
            }
            let on = self.tool_is_on(l.prog, l.tool);
            paint_dot(cv, 56.0, y + 24.0, c, on);
            let tag = if l.prog == Program::Drill { "D" } else { "R" };
            cv.text(
                72.0,
                y + 20.0,
                Align2::LEFT_BOTTOM,
                &fit_text(
                    &format!("{tag}  T{:02}  {}", l.tool, l.main),
                    lw - 128.0,
                    15.0,
                ),
                15.0,
                if on { col(t.text) } else { col(t.dim) },
            );
            cv.text(
                72.0,
                y + 36.0,
                Align2::LEFT_BOTTOM,
                &fit_text(&l.detail, lw - 115.0, 11.0),
                11.0,
                col(t.dim),
            );
            // the count of what is done: holes of the drill, paths of the routing tool
            cv.text(
                lw - 2.0,
                y + 36.0,
                Align2::RIGHT_BOTTOM,
                &format!("{}/{}", l.count_done, l.count),
                12.0,
                if l.count_done >= l.count && l.count > 0 {
                    col(t.ok)
                } else if l.count_done > 0 {
                    col(t.accent)
                } else {
                    col(t.dim)
                },
            );
            cv.p.rect_filled(
                cv.rect(72.0, y + 40.0, lw - 80.0, 4.0),
                2.0 * cv.u,
                alpha(Color32::WHITE, 26),
            );
            if l.n > 0 {
                cv.p.rect_filled(
                    cv.rect(
                        72.0,
                        y + 40.0,
                        (lw - 80.0) * l.done as f32 / l.n as f32,
                        4.0,
                    ),
                    2.0 * cv.u,
                    c,
                );
            }
            y += 52.0;
        }
        // a click on a tool takes the plan view to its work; the dot at its side switches it on or off for the job
        for (i, l) in lines.iter().skip(first).take(shown).enumerate() {
            cv.hits.push((
                cv.rect(
                    80.0,
                    first_y + 52.0 * i as f32,
                    if total > shown { lw - 90.0 } else { lw - 78.0 },
                    48.0,
                ),
                Act::CenterTool(l.prog, l.tool),
            ));
            cv.hits.push((
                cv.rect(38.0, first_y + 52.0 * i as f32, 40.0, 48.0),
                Act::ToolOff(l.prog, l.tool),
            ));
        }
        for (i, l) in lines.iter().skip(first).take(shown).enumerate() {
            // start the job at this tool: the ones before it are left out
            cv.icon_chip(
                lw - 54.0,
                first_y + 52.0 * i as f32 + 3.0,
                26.0,
                24.0,
                Icon::Play,
                self.start_at.contains(&(l.prog, l.tool)),
                self.tr(Text::StartAtTool),
                Act::StartAt(l.prog, l.tool),
            );
            cv.icon_chip(
                lw - 26.0,
                first_y + 52.0 * i as f32 + 3.0,
                26.0,
                24.0,
                Icon::Trash,
                false,
                self.tr(Text::RemoveTool),
                Act::RemoveTool(l.prog, l.tool),
            );
        }
        cv.scrollbar(
            Bar::Tools,
            lw + 4.0,
            first_y,
            shown as f32 * 52.0 - 4.0,
            (30.0, first_y, lw - 18.0, shown as f32 * 52.0),
            total,
            shown,
            first,
        );
        if self.has_changer() {
            cv.chip(
                38.0,
                y + 2.0,
                lw - 36.0,
                32.0,
                self.tr(Text::SlotsTitle),
                self.modal == Some(Modal::Slots),
                Act::Show(Modal::Slots),
            );
            y += 36.0;
        }
        y
    }

    // ------------------------------------------------------------------------------------------ the board

    /// The board as it is on the table: its size is the one chosen or the one of the files.
    pub(crate) fn board_rect(&self) -> Option<(f64, f64, f64, f64)> {
        // the design moved alone over a board that stayed where it was
        if let Some(r) = self.board_frozen {
            return Some(r);
        }
        self.board_rect_following_design()
    }

    /// The size of the board in use: the chosen one or the one of the files.
    pub(crate) fn board_size_now(&self) -> Option<(f64, f64)> {
        self.board
            .size_mm
            .or_else(|| self.board_rect().map(|(a, b, c, e)| (c - a, e - b)))
    }

    /// The size of what the table has to hold: the board, or all the copies of it when the work is a panel (so a panel that is too big warns instead of going over the edge).
    pub(crate) fn work_size_now(&self) -> Option<(f64, f64)> {
        match self.panel_applied {
            Some(_) => self.panel_rect().map(|(a, b, c, e)| (c - a, e - b)),
            None => self.board_size_now(),
        }
    }

    /// The design cannot be changed while a job is in hand (see [`App::job_in_hand`]) or the quality check is looking at the board: a change writes the files of
    /// the job again and reads them. The views can still be moved and zoomed.
    pub(crate) fn design_locked(&self) -> bool {
        self.job_in_hand() || self.insp.running
    }

    /// Does the board in use fit the table of the active machine (turned 90 degrees too)?
    pub(crate) fn board_fit(&self) -> boards::Fit {
        boards::fit_on_table(
            self.work_size_now(),
            Some((self.table.width_mm, self.table.depth_mm)),
        )
    }

    /// The warning for a board that does not fit the table in either way: the headline, and the sizes of the board and of the table with
    /// the side that goes over.
    pub(crate) fn board_fit_warning(&self) -> Option<(String, String)> {
        let boards::Fit::TooBig { over_w, over_d } = self.board_fit() else {
            return None;
        };
        let (bw, bd) = self.work_size_now()?;
        let u = self.len_unit();
        let mut detail = format!(
            "{} {} x {} {u}  |  {} {} x {} {u}",
            self.tr(Text::BoardTitle),
            self.len_text(bw),
            self.len_text(bd),
            self.tr(Text::TableNoun),
            self.len_text(self.table.width_mm),
            self.len_text(self.table.depth_mm),
        );
        for (name, over) in [(Text::LblWidth, over_w), (Text::LblDepth, over_d)] {
            if over > 0.0 {
                detail.push_str(&format!(
                    "  |  {} +{} {u}",
                    self.tr(name),
                    self.len_text(over)
                ));
            }
        }
        Some((self.tr(Text::BoardTooBig).to_string(), detail))
    }

    /// Draws the warning of a board that does not fit (nothing when it fits), the headline in the colour of danger and the sizes under it.
    pub(super) fn paint_fit_warning(&self, cv: &mut Cv, x: f32, y: f32) {
        let Some((head, detail)) = self.board_fit_warning() else {
            return;
        };
        let t = cv.t.clone();
        cv.text(x, y, Align2::LEFT_BOTTOM, &head, 15.0, col(t.danger));
        cv.text(x, y + 20.0, Align2::LEFT_BOTTOM, &detail, 13.0, col(t.dim));
    }

    /// What the views draw as the board: the board, and when the work is a panel, all the copies of it (the board of each copy is where its
    /// holes and paths are). The size of one board stays [`App::board_rect`].
    pub(crate) fn panel_rect(&self) -> Option<(f64, f64, f64, f64)> {
        let (x0, y0, x1, y1) = self.board_rect()?;
        Some(match self.panel_applied {
            Some((c, r, (px, py))) => {
                // the last copy ends where the design of the first one ends, a pitch for each copy; when the copies are a board apart that is the board
                // moved by the pitch, and when a bigger board (a sheet) holds them the sheet stays and the copies are inside it
                let (dx1, dy1) = self.design_rect().map_or((x1, y1), |d| (d.2, d.3));
                // a pitch of a whole board or more means each copy is a board: the last board ends a pitch for each copy after the first one
                let end = |board_end: f64, design_end: f64, start: f64, n: u32, pitch: f64| {
                    let steps = n.saturating_sub(1) as f64;
                    if pitch >= board_end - start - 1e-9 {
                        board_end + steps * pitch
                    } else {
                        board_end.max(design_end + steps * pitch)
                    }
                };
                (x0, y0, end(x1, dx1, x0, c, px), end(y1, dy1, y0, r, py))
            }
            None => (x0, y0, x1, y1),
        })
    }

    /// The design of the files with the three millimetres of margin round it, whatever the size of the board is.
    pub(crate) fn design_rect(&self) -> Option<(f64, f64, f64, f64)> {
        let mut all = self.drill.base.clone();
        all.overlay(&self.route.base);
        let (x0, y0, x1, y1) = all.bounds()?;
        Some((x0 - 3.0, y0 - 3.0, x1 + 3.0, y1 + 3.0))
    }

    /// The board as the files and the chosen size make it: it starts three millimetres before the work.
    pub(crate) fn board_rect_following_design(&self) -> Option<(f64, f64, f64, f64)> {
        let mut all = self.drill.base.clone();
        all.overlay(&self.route.base);
        let (x0, y0, x1, y1) = all.bounds().unwrap_or((0.0, 0.0, 0.0, 0.0));
        match self.board.size_mm {
            Some((w, d)) => Some((x0 - 3.0, y0 - 3.0, x0 - 3.0 + w, y0 - 3.0 + d)),
            None => all
                .bounds()
                .map(|_| (x0 - 3.0, y0 - 3.0, x1 + 3.0, y1 + 3.0)),
        }
    }

    fn apply_board(&mut self) {
        self.drill.engine.set_board(self.board.thickness_mm);
        self.route.engine.set_board(self.board.thickness_mm);
        self.settings.board = self.board;
        self.remember_settings();
    }

    /// The name of a maker in the language of the interface (only "Generic" is a word).
    pub(crate) fn maker_name(&self, maker: &str) -> String {
        boards::maker_text(maker).map_or_else(|| maker.to_string(), |t| self.tr(t).to_string())
    }

    /// The name of what the list of makers shows as chosen.
    pub(crate) fn shown_maker_name(&self) -> String {
        self.shown_maker().map_or_else(
            || self.tr(Text::AllMakers).to_string(),
            |m| self.maker_name(m),
        )
    }

    /// The name of a material in the language of the interface.
    pub(crate) fn material_name(&self, m: &boards::Material) -> String {
        m.name_text()
            .map_or_else(|| m.name.to_string(), |t| self.tr(t).to_string())
    }

    /// Maker and name of a material.
    pub(crate) fn material_label(&self, m: &boards::Material) -> String {
        format!("{} {}", self.maker_name(m.maker), self.material_name(m))
    }

    pub(crate) fn board_pick(&mut self, p: BoardPick) {
        let m = self.board.material();
        match p {
            BoardPick::Maker(i) => {
                self.maker = i;
                self.mat_scroll = 0;
                // the view is remembered with the other preferences: all the makers, or the maker the board's own
                self.settings.all_makers = i == 0;
                self.remember_settings();
                return;
            }
            BoardPick::Family(i) => {
                self.mat_family = i;
                self.mat_scroll = 0;
                return;
            }
            BoardPick::ClearSearch => {
                if self
                    .edit
                    .as_ref()
                    .is_some_and(|e| e.target == EditTarget::MaterialSearch)
                {
                    self.edit = None;
                }
                self.set_mat_query("");
                return;
            }
            BoardPick::ThicknessValue(v) => {
                self.board_set_value(true, v);
                return;
            }
            BoardPick::CopperValue(v) => {
                self.board_set_value(false, v);
                return;
            }
            BoardPick::Material(i) => {
                self.board = self.board.with_material(i);
                self.recall_material_values();
            }
            BoardPick::Thickness(i) => {
                if let Some(&v) = m.thickness_mm.get(i) {
                    self.board.thickness_mm = v;
                }
            }
            BoardPick::Copper(i) => {
                if let Some(&v) = m.copper_um.get(i) {
                    self.board.copper_um = v;
                }
            }
            BoardPick::Layers(n) => {
                if m.sides != Sides::NoCopper
                    && ((n == 1 && m.sides != Sides::Two) || (n == 2 && m.sides != Sides::One))
                {
                    self.board.layers = n;
                }
            }
            BoardPick::Size(None) => {
                self.board.size_mm = None;
                self.board_frozen = None;
            }
            BoardPick::Size(Some(i)) => {
                self.board.size_mm = m.formats_mm.get(i).copied();
                self.board_frozen = None;
            }
        }
        self.apply_board();
    }

    /// The text of a family in the list of types.
    pub(crate) fn family_text(&self, f: boards::Family) -> Text {
        match f {
            boards::Family::Laminate => Text::MatTypeLaminate,
            boards::Family::Rf => Text::MatTypeRf,
            boards::Family::Ceramic => Text::MatTypeCeramic,
            boards::Family::MetalCore => Text::MatTypeMetal,
            boards::Family::Sheet => Text::MatTypeSheet,
        }
    }

    /// The family the list is narrowed to (`None`: every type).
    pub(crate) fn shown_family(&self) -> Option<boards::Family> {
        self.mat_family
            .checked_sub(1)
            .and_then(|i| boards::Family::ALL.get(i).copied())
    }

    /// Takes the words typed to search the list (one line, at most sixty letters); the list starts again from its first row.
    pub(crate) fn set_mat_query(&mut self, text: &str) {
        let t: String = text.replace(['\r', '\n'], " ").chars().take(60).collect();
        if t != self.mat_query {
            self.mat_query = t;
            self.mat_scroll = 0;
        }
    }

    /// The thickness (mm) or the copper (um) of the board, written by the person for a material whose maker gives none.
    pub(crate) fn board_set_value(&mut self, thickness: bool, v: f64) {
        if self.design_locked() || !v.is_finite() {
            return;
        }
        if thickness {
            self.board.thickness_mm = (v.clamp(0.05, 10.0) * 1000.0).round() / 1000.0;
        } else {
            self.board.copper_um = v.clamp(1.0, 500.0).round();
        }
        let m = self.board.material();
        if m.no_data() {
            self.settings.remember_material_values(
                m.maker,
                m.name,
                self.board.thickness_mm,
                self.board.copper_um,
            );
        }
        self.apply_board();
    }

    /// A material whose maker gives no thickness or no copper takes back what the person typed for it the last time.
    fn recall_material_values(&mut self) {
        let m = self.board.material();
        if let Some((t, c)) = self.settings.material_values_of(m.maker, m.name) {
            if m.needs_thickness() {
                self.board.thickness_mm = t;
            }
            if m.needs_copper() {
                self.board.copper_um = c;
            }
        }
    }

    /// The maker whose materials the list shows (`None`: all the makers mixed). The first entry of the list of makers is "all makers".
    pub(crate) fn shown_maker(&self) -> Option<&'static str> {
        let makers = boards::makers();
        match self.maker {
            0 => None,
            i => Some(makers[(i - 1).min(makers.len() - 1)]),
        }
    }

    /// The materials the list shows now (the maker, the type and the words that narrow it), in alphabetical order of the names in the language of the interface.
    pub(crate) fn materials_shown(&self) -> Vec<(usize, &'static boards::Material)> {
        let filter = boards::Filter {
            maker: self.shown_maker(),
            family: self.shown_family(),
            text: &self.mat_query,
        };
        boards::materials_view(&filter, &|m| self.material_name(m))
    }

    pub(crate) fn mat_scroll_by(&mut self, delta: i32) {
        let of_maker = self.materials_shown().len();
        let max = of_maker.saturating_sub(MAT_ROWS);
        self.mat_scroll = (self.mat_scroll as i64 + delta as i64).clamp(0, max as i64) as usize;
    }

    /// Turns the board a quarter on the table: its width and its depth change places and the design stays where it is. A board that is the size of the files has no
    /// size of its own yet, so it takes the one it shows. A board that stayed where it was keeps its middle.
    pub(crate) fn board_swap(&mut self) {
        if self.design_locked() {
            return;
        }
        let Some((w, d)) = self.board_size_now() else {
            return;
        };
        if (w - d).abs() < 1e-9 {
            return;
        }
        self.board.size_mm = Some((d, w));
        if let Some(r) = self.board_frozen.as_mut() {
            let c = ((r.0 + r.2) / 2.0, (r.1 + r.3) / 2.0);
            *r = (c.0 - d / 2.0, c.1 - w / 2.0, c.0 + d / 2.0, c.1 + w / 2.0);
        }
        self.apply_board();
    }

    pub(crate) fn board_adjust(&mut self, width: bool, d: f32) {
        if self.design_locked() {
            return;
        }
        let d = self.len_from_display(d as f64) as f32;
        let (w, h) = self.board.size_mm.unwrap_or_else(|| {
            self.board_rect()
                .map_or((100.0, 80.0), |(a, b, c, e)| (c - a, e - b))
        });
        let d = d as f64;
        self.board.size_mm = Some(if width {
            ((w + d).clamp(10.0, 2000.0), h)
        } else {
            (w, (h + d).clamp(10.0, 2000.0))
        });
        // a board that stayed where it was keeps its corner and takes the new size
        if let (Some(r), Some((nw, nh))) = (self.board_frozen.as_mut(), self.board.size_mm) {
            r.2 = r.0 + nw;
            r.3 = r.1 + nh;
        }
        self.apply_board();
    }

    // ------------------------------------------------------------------------------------------ the tools

    pub(crate) fn tool_adjust(&mut self, p: Program, row: usize, col_i: usize, dir: f32) {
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
        let Some(cell) = r.cells.get_mut(col_i) else {
            return;
        };
        let v: f64 = cell.trim().parse().unwrap_or(spec.min);
        let nv = (v + spec.step * dir as f64).clamp(spec.min, spec.max);
        *cell = if spec.decimals {
            format!("{nv:.2}")
        } else {
            format!("{nv:.0}")
        };
        self.side_mut(p).engine.apply_tool_rows(&[r]);
        self.saved = false;
        self.unsaved_tools = true;
    }

    pub(crate) fn tools_save(&mut self) {
        if self.restart_blocks() {
            return;
        }
        let a = self.drill.engine.save_tools();
        let b = self.route.engine.save_tools();
        match (a, b) {
            (Ok(_), Ok(_)) => {
                self.saved = true;
                self.unsaved_tools = false;
                self.message = None;
            }
            (Err(e), _) | (_, Err(e)) => self.message = Some(e),
        }
    }

    // ------------------------------------------------------------------------------------------ the windows

    pub(super) fn paint_board_modal(&self, cv: &mut Cv) {
        let t = cv.t.clone();
        let (x, y, w, h) = (150.0, 70.0, 1300.0, 770.0);
        cv.p.rect_filled(
            Rect::from_min_size(Pos2::ZERO, Vec2::new(10_000.0, 10_000.0)),
            0.0,
            alpha(Color32::BLACK, 170),
        );
        cv.card(x, y, w, h, true, None);
        cv.title(x + 30.0, y + 44.0, self.tr(Text::BoardTitle));
        let b = self.board;
        let m = b.material();
        // the makers and the types
        cv.text(
            x + 30.0,
            y + 74.0,
            Align2::LEFT_BOTTOM,
            &self.tr(Text::LblMaker).to_uppercase(),
            12.0,
            col(t.dim),
        );
        cv.combo(
            x + 30.0,
            y + 82.0,
            270.0,
            ComboId::Maker,
            &self.shown_maker_name(),
            self.combo.is_some_and(|c| c.id == ComboId::Maker),
        );
        cv.text(
            x + 316.0,
            y + 74.0,
            Align2::LEFT_BOTTOM,
            &self.tr(Text::ColType).to_uppercase(),
            12.0,
            col(t.dim),
        );
        let types = self.combo_items(ComboId::MatType);
        cv.combo(
            x + 316.0,
            y + 82.0,
            270.0,
            ComboId::MatType,
            &types[self.mat_family.min(types.len() - 1)],
            self.combo.is_some_and(|c| c.id == ComboId::MatType),
        );
        // the words to search: the box is written in with the keyboard and the list follows every letter
        let sy = y + 130.0;
        let searching = !self.mat_query.is_empty();
        let sw = if searching { 470.0 } else { 556.0 };
        let rs = cv.rect(x + 30.0, sy, sw, 38.0);
        cv.p.rect_stroke(
            rs,
            6.0 * cv.u,
            Stroke::new(cv.u, alpha(col(t.line), 70)),
            StrokeKind::Inside,
        );
        if !self
            .edit
            .as_ref()
            .is_some_and(|e| e.target == EditTarget::MaterialSearch)
        {
            cv.text(
                x + 44.0,
                sy + 27.0,
                Align2::LEFT_BOTTOM,
                if searching {
                    self.mat_query.as_str()
                } else {
                    self.tr(Text::MatSearch)
                },
                16.0,
                if searching { col(t.text) } else { col(t.dim) },
            );
        }
        cv.hits.push((
            rs,
            Act::Edit(EditTarget::MaterialSearch, x + 32.0, sy + 2.0, sw - 4.0),
        ));
        if searching {
            cv.chip(
                x + 508.0,
                sy,
                78.0,
                38.0,
                "x",
                false,
                Act::Board(BoardPick::ClearSearch),
            );
        }
        // the materials of the list
        let all_makers = self.shown_maker().is_none();
        let mut ly = sy + 38.0 + 12.0;
        let of_maker = self.materials_shown();
        let shown = self.mat_scroll.min(of_maker.len().saturating_sub(MAT_ROWS));
        if of_maker.len() > MAT_ROWS {
            cv.icon_chip(
                x + 592.0,
                ly,
                44.0,
                36.0,
                Icon::Up,
                false,
                "",
                Act::MatScroll(-3),
            );
            cv.icon_chip(
                x + 592.0,
                ly + 42.0,
                44.0,
                36.0,
                Icon::Down,
                false,
                "",
                Act::MatScroll(3),
            );
            // a page at a time, for a list of hundreds
            cv.chip(
                x + 592.0,
                ly + 84.0,
                44.0,
                36.0,
                &format!("-{MAT_ROWS}"),
                false,
                Act::MatScroll(-(MAT_ROWS as i32)),
            );
            cv.chip(
                x + 592.0,
                ly + 126.0,
                44.0,
                36.0,
                &format!("+{MAT_ROWS}"),
                false,
                Act::MatScroll(MAT_ROWS as i32),
            );
            cv.text(
                x + 592.0,
                ly + 190.0,
                Align2::LEFT_BOTTOM,
                &format!(
                    "{}/{}",
                    (shown + MAT_ROWS).min(of_maker.len()),
                    of_maker.len()
                ),
                12.0,
                col(t.dim),
            );
        }
        if of_maker.is_empty() {
            cv.text(
                x + 44.0,
                ly + 24.0,
                Align2::LEFT_BOTTOM,
                self.tr(Text::MatNoMatch),
                15.0,
                col(t.dim),
            );
        }
        for &(i, mat) in of_maker.iter().skip(shown).take(MAT_ROWS) {
            let on = i == b.material;
            let r = cv.rect(x + 30.0, ly, 556.0, 34.0);
            cv.p.rect_filled(
                r,
                6.0 * cv.u,
                if on {
                    alpha(col(t.accent), 90)
                } else {
                    col(t.panel_raised)
                },
            );
            cv.text(
                x + 44.0,
                ly + 24.0,
                Align2::LEFT_BOTTOM,
                &format!(
                    "{}{}  -  {}{}",
                    // in the view of all the makers each name comes with its maker
                    if all_makers {
                        format!("{} - ", self.maker_name(mat.maker))
                    } else {
                        String::new()
                    },
                    self.material_name(mat),
                    self.material_kind_text(mat),
                    if mat.no_data() {
                        format!("  -  {}", self.tr(Text::MatNoData))
                    } else {
                        mat.dk.map_or(String::new(), |d| format!("  Dk {d}"))
                    }
                ),
                15.0,
                if mat.no_data() {
                    col(t.warn)
                } else {
                    col(t.text)
                },
            );
            cv.hits.push((r, Act::Board(BoardPick::Material(i))));
            ly += 38.0;
        }
        // what the chosen material is
        let rx = x + 640.0;
        let mut ry = y + 70.0;
        cv.text(
            rx,
            ry + 14.0,
            Align2::LEFT_BOTTOM,
            &self.material_label(m),
            22.0,
            col(t.text),
        );
        ry += 28.0;
        let facts = format!(
            "{}{}{}{}",
            // the name of the material says what a plain sheet is made of; only the laminates show their core
            if m.sides == Sides::NoCopper {
                String::new()
            } else {
                self.material_kind_text(m)
            },
            m.tg_c
                .map_or(String::new(), |g| format!("  -  Tg {g:.0} C")),
            m.dk.map_or(String::new(), |d| format!("  -  Dk {d}")),
            m.df.map_or(String::new(), |d| format!("  -  Df {d}")),
        );
        cv.text(rx, ry + 14.0, Align2::LEFT_BOTTOM, &facts, 14.0, col(t.dim));
        ry += 22.0;
        if m.no_data() {
            // the maker gives no thickness or no copper for this one: the window says so and asks for them
            for l in wrap(self.tr(Text::MatNoData), 70)
                .into_iter()
                .chain(wrap(self.tr(Text::MatAskValues), 70))
            {
                cv.text(rx, ry + 14.0, Align2::LEFT_BOTTOM, &l, 13.0, col(t.warn));
                ry += 18.0;
            }
        }
        for l in wrap(m.note, 70) {
            cv.text(rx, ry + 14.0, Align2::LEFT_BOTTOM, &l, 13.0, col(t.dim));
            ry += 18.0;
        }
        if m.photoresist {
            cv.text(
                rx,
                ry + 14.0,
                Align2::LEFT_BOTTOM,
                self.tr(Text::LblPhotoresist),
                13.0,
                col(t.ok),
            );
            ry += 18.0;
        }
        ry += 14.0;
        cv.text(
            rx,
            ry + 14.0,
            Align2::LEFT_BOTTOM,
            &self.tr(Text::LblThickness).to_uppercase(),
            12.0,
            col(t.dim),
        );
        if m.needs_thickness() {
            cv.text(
                rx + 140.0,
                ry + 14.0,
                Align2::LEFT_BOTTOM,
                self.tr(Text::MatUsual),
                12.0,
                col(t.dim),
            );
        }
        ry += 20.0;
        if m.needs_thickness() {
            // no thickness of the maker: a box to write it in, and the usual ones to start from
            self.paint_typed_value(
                cv,
                rx,
                ry,
                &format!("{:.2} mm", b.thickness_mm),
                EditTarget::BoardThickness,
            );
            for (i, v) in [0.8f64, 1.0, 1.6, 2.0].into_iter().enumerate() {
                cv.chip(
                    rx + 150.0 + i as f32 * 76.0,
                    ry,
                    68.0,
                    38.0,
                    &format!("{v}"),
                    (b.thickness_mm - v).abs() < 1e-9,
                    Act::Board(BoardPick::ThicknessValue(v)),
                );
            }
        } else {
            let thick = self.combo_items(ComboId::Thickness);
            cv.combo(
                rx,
                ry,
                280.0,
                ComboId::Thickness,
                &thick[self.combo_current(ComboId::Thickness).min(thick.len() - 1)],
                self.combo.is_some_and(|c| c.id == ComboId::Thickness),
            );
        }
        ry += 38.0 + 14.0;
        cv.text(
            rx,
            ry + 14.0,
            Align2::LEFT_BOTTOM,
            &self.tr(Text::LblCopper).to_uppercase(),
            12.0,
            col(t.dim),
        );
        if m.needs_copper() {
            cv.text(
                rx + 140.0,
                ry + 14.0,
                Align2::LEFT_BOTTOM,
                self.tr(Text::MatUsual),
                12.0,
                col(t.dim),
            );
        }
        ry += 20.0;
        if m.needs_copper() {
            self.paint_typed_value(
                cv,
                rx,
                ry,
                &format!("{:.0} um", b.copper_um),
                EditTarget::BoardCopper,
            );
            for (i, v) in [18.0f64, 35.0, 70.0, 105.0].into_iter().enumerate() {
                cv.chip(
                    rx + 150.0 + i as f32 * 76.0,
                    ry,
                    68.0,
                    38.0,
                    &format!("{v}"),
                    (b.copper_um - v).abs() < 1e-9,
                    Act::Board(BoardPick::CopperValue(v)),
                );
            }
        }
        for (i, v) in m.copper_um.iter().enumerate() {
            cv.chip(
                rx + i as f32 * 92.0,
                ry,
                84.0,
                34.0,
                &format!("{v}"),
                (b.copper_um - v).abs() < 1e-9,
                Act::Board(BoardPick::Copper(i)),
            );
        }
        if b.has_no_copper() {
            // a plain sheet: the line says so, and there are no copper sides to choose
            cv.text(
                rx,
                ry + 24.0,
                Align2::LEFT_BOTTOM,
                self.tr(Text::LblNoCopper),
                15.0,
                col(t.text),
            );
        }
        ry += 54.0;
        if !b.has_no_copper() {
            cv.text(
                rx,
                ry + 14.0,
                Align2::LEFT_BOTTOM,
                &self.tr(Text::LblCopperSides).to_uppercase(),
                12.0,
                col(t.dim),
            );
            ry += 20.0;
            for (n, label) in [
                (1u8, self.tr(Text::LblOneSide)),
                (2u8, self.tr(Text::LblTwoSides)),
            ] {
                cv.chip(
                    rx + (n - 1) as f32 * 132.0,
                    ry,
                    124.0,
                    34.0,
                    label,
                    b.layers == n,
                    Act::Board(BoardPick::Layers(n)),
                );
            }
            ry += 54.0;
        }
        cv.text(
            rx,
            ry + 14.0,
            Align2::LEFT_BOTTOM,
            &self.tr(Text::LblSize).to_uppercase(),
            12.0,
            col(t.dim),
        );
        ry += 20.0;
        let sizes = self.combo_items(ComboId::BoardSize);
        cv.combo(
            rx,
            ry,
            280.0,
            ComboId::BoardSize,
            &sizes[self.combo_current(ComboId::BoardSize).min(sizes.len() - 1)],
            self.combo.is_some_and(|c| c.id == ComboId::BoardSize),
        );
        ry += 38.0 + 14.0;
        let (sw, sd) = b
            .size_mm
            .or_else(|| self.board_rect().map(|(a, bb, c, e)| (c - a, e - bb)))
            .unwrap_or((0.0, 0.0));
        for (k, (label, val, width)) in [
            (self.tr(Text::LblWidth).to_uppercase(), sw, true),
            (self.tr(Text::LblDepth).to_uppercase(), sd, false),
        ]
        .into_iter()
        .enumerate()
        {
            let yy = ry + k as f32 * 46.0;
            cv.text(
                rx,
                yy + 28.0,
                Align2::LEFT_BOTTOM,
                &label,
                15.0,
                col(t.text),
            );
            for (j, s) in [-10.0f32, -1.0, 1.0, 10.0].into_iter().enumerate() {
                let xx = rx + [130.0, 190.0, 380.0, 440.0][j];
                cv.chip(
                    xx,
                    yy,
                    54.0,
                    38.0,
                    &format!("{s:+}"),
                    false,
                    Act::BoardAdj(width, s),
                );
            }
            cv.text(
                rx + 320.0,
                yy + 28.0,
                Align2::CENTER_BOTTOM,
                &format!("{val:.1}"),
                20.0,
                col(t.text),
            );
            let rv = cv.rect(rx + 270.0, yy, 100.0, 38.0);
            cv.p.rect_stroke(
                rv,
                6.0 * cv.u,
                Stroke::new(cv.u, alpha(col(t.line), 70)),
                StrokeKind::Inside,
            );
            cv.hits.push((
                rv,
                Act::Edit(EditTarget::BoardSize(width), rx + 272.0, yy + 2.0, 96.0),
            ));
        }
        // width and depth change places with one touch, under the two fields: the board that does not go into the machine often does turned
        cv.chip(
            rx + 130.0,
            ry + 2.0 * 46.0 + 4.0,
            240.0,
            38.0,
            self.tr(Text::BoardSwap),
            false,
            Act::BoardSwap,
        );
        // a board that is bigger than the table of the active machine (turned 90 degrees too) is warned about; the choice is not stopped
        self.paint_fit_warning(cv, rx, ry + 2.0 * 46.0 + 4.0 + 38.0 + 24.0);
        cv.chip(
            x + w - 200.0,
            y + h - 60.0,
            170.0,
            42.0,
            self.tr(Text::Close),
            true,
            Act::CloseModal,
        );
    }

    /// The name of what the material is made of in the list and over it: the core of a material written by hand, the type of one that only the
    /// database has.
    pub(crate) fn material_kind_text(&self, m: &boards::Material) -> String {
        if m.curated {
            m.core.name().to_string()
        } else {
            self.tr(self.family_text(m.family())).to_string()
        }
    }

    /// A box with a value that is written with the keyboard (a click opens it).
    fn paint_typed_value(&self, cv: &mut Cv, x: f32, y: f32, shown: &str, target: EditTarget) {
        let t = cv.t.clone();
        let r = cv.rect(x, y, 140.0, 38.0);
        cv.p.rect_stroke(
            r,
            6.0 * cv.u,
            Stroke::new(cv.u, alpha(col(t.warn), 160)),
            StrokeKind::Inside,
        );
        if !self.edit.as_ref().is_some_and(|e| e.target == target) {
            cv.text(
                x + 70.0,
                y + 27.0,
                Align2::CENTER_BOTTOM,
                shown,
                18.0,
                col(t.text),
            );
        }
        cv.hits
            .push((r, Act::Edit(target, x + 2.0, y + 2.0, 136.0)));
    }

    pub(super) fn paint_tools_modal(&self, cv: &mut Cv) {
        let t = cv.t.clone();
        let (x, y, w, h) = (50.0, 90.0, 1500.0, 720.0);
        cv.p.rect_filled(
            Rect::from_min_size(Pos2::ZERO, Vec2::new(10_000.0, 10_000.0)),
            0.0,
            alpha(Color32::BLACK, 170),
        );
        cv.card(x, y, w, h, true, None);
        cv.title(x + 30.0, y + 44.0, self.tr(Text::Tools));
        cv.chip(
            x + 1010.0,
            y + 14.0,
            320.0,
            38.0,
            &crate::report::word(self.lang, "Title"),
            false,
            Act::Show(Modal::Report),
        );
        cv.text(
            x + 260.0,
            y + 44.0,
            Align2::LEFT_BOTTOM,
            &format!(
                "{}: {}",
                self.tr(Text::CatSpindleLbl),
                self.spindle_name(self.settings.spindle)
            ),
            15.0,
            col(t.dim),
        );
        let mut ry = y + 70.0;
        let mut index = 0;
        // the rows of both programs are one list: more than fit above the foot scroll (bar at its side, wheel over it)
        let total = self.used_tools(Program::Drill).len() + self.used_tools(Program::Route).len();
        let first = self
            .tools_win_scroll
            .min(total.saturating_sub(TOOL_WINDOW_ROWS));
        let shown = first..first + TOOL_WINDOW_ROWS;
        for p in [Program::Drill, Program::Route] {
            let kind = self.engine_of(p).kind();
            let sp = specs(kind);
            let rows = self.used_tools(p);
            if rows.is_empty() {
                continue;
            }
            // a program with none of its rows on view has no heading either
            if index + rows.len() <= shown.start || index >= shown.end {
                index += rows.len();
                continue;
            }
            let heading = if p == Program::Drill {
                self.tr(Text::Drilling)
            } else {
                self.tr(Text::Routing)
            };
            cv.checkbox(
                x + 24.0,
                ry - 10.0,
                196.0,
                &heading.to_uppercase(),
                match p {
                    Program::Drill => self.job_drill,
                    Program::Route => self.job_route,
                },
                Act::JobPart(p),
            );
            for (i, s) in sp.iter().enumerate() {
                cv.text(
                    x + 230.0 + i as f32 * 215.0 + 95.0,
                    ry + 16.0,
                    Align2::CENTER_BOTTOM,
                    self.tr(s.label),
                    12.0,
                    col(t.dim),
                );
            }
            if p == Program::Drill {
                cv.text(
                    x + 1250.0,
                    ry + 16.0,
                    Align2::RIGHT_BOTTOM,
                    self.tr(Text::HolesDrilled),
                    12.0,
                    col(t.dim),
                );
            }
            ry += 24.0;
            for (ri, r) in rows.iter().enumerate() {
                if !shown.contains(&index) {
                    index += 1;
                    continue;
                }
                let n = r.name.unwrap_or(0);
                let c = col(t.size_color(index));
                let tool_on = self.tool_is_on(p, n);
                paint_dot(cv, x + 44.0, ry + 20.0, c, tool_on);
                cv.hits
                    .push((cv.rect(x + 28.0, ry, 34.0, 38.0), Act::ToolOff(p, n)));
                let diameter = if p == Program::Drill {
                    let count = self
                        .drill
                        .scene
                        .holes
                        .iter()
                        .filter(|hh| hh.tool == n)
                        .count();
                    self.drill
                        .scene
                        .holes
                        .iter()
                        .find(|hh| hh.tool == n)
                        .map_or(String::new(), |hh| {
                            format!("  {:.2} mm  \u{d7}{count}", hh.diameter_mm)
                        })
                } else {
                    String::new()
                };
                cv.text(
                    x + 64.0,
                    ry + 28.0,
                    Align2::LEFT_BOTTOM,
                    &format!("T{n:02}{diameter}"),
                    17.0,
                    if tool_on { col(t.text) } else { col(t.dim) },
                );
                if self.tool_bit_unsuitable(p, n) {
                    cv.text_fit(
                        x + 64.0,
                        ry + 44.0,
                        Align2::LEFT_BOTTOM,
                        &format!("! {}", self.tr(Text::ToolBitWarn)),
                        11.5,
                        col(t.warn),
                        160.0,
                    );
                }
                for (ci, s) in sp.iter().enumerate() {
                    let v = r.cells.get(ci).map_or("", |c| c.trim());
                    let bx = x + 230.0 + ci as f32 * 215.0;
                    cv.chip(
                        bx,
                        ry,
                        40.0,
                        38.0,
                        "-",
                        false,
                        Act::ToolAdj(p, ri, ci, -1.0),
                    );
                    cv.text(
                        bx + 95.0,
                        ry + 28.0,
                        Align2::CENTER_BOTTOM,
                        v,
                        19.0,
                        col(t.text),
                    );
                    cv.chip(
                        bx + 150.0,
                        ry,
                        40.0,
                        38.0,
                        "+",
                        false,
                        Act::ToolAdj(p, ri, ci, 1.0),
                    );
                    let _ = s;
                    let rv = cv.rect(bx + 45.0, ry, 100.0, 38.0);
                    cv.p.rect_stroke(
                        rv,
                        6.0 * cv.u,
                        Stroke::new(cv.u, alpha(col(t.line), 70)),
                        StrokeKind::Inside,
                    );
                    cv.hits.push((
                        rv,
                        Act::Edit(EditTarget::ToolCell(p, ri, ci), bx + 47.0, ry + 2.0, 96.0),
                    ));
                }
                if p == Program::Drill {
                    let total = self.settings.holes_drilled.get(&n).copied().unwrap_or(0);
                    cv.text(
                        x + 1250.0,
                        ry + 28.0,
                        Align2::RIGHT_BOTTOM,
                        &total.to_string(),
                        19.0,
                        col(t.dim),
                    );
                }
                cv.chip(
                    x + 1290.0,
                    ry,
                    76.0,
                    38.0,
                    self.tr(Text::LblDefault),
                    false,
                    Act::ToolDefault(p, ri),
                );
                cv.chip(
                    x + 1372.0,
                    ry,
                    100.0,
                    38.0,
                    self.tr(Text::ToolFromCat),
                    false,
                    Act::ToolFromCat(p, ri),
                );
                ry += 46.0;
                index += 1;
            }
            ry += 16.0;
        }
        cv.scrollbar(
            Bar::ToolsWindow,
            x + w - 22.0,
            y + 94.0,
            h - 190.0,
            (x, y + 70.0, w, h - 160.0),
            total,
            total.min(TOOL_WINDOW_ROWS),
            first,
        );
        if index == 0 {
            cv.text(
                x + 30.0,
                y + 120.0,
                Align2::LEFT_BOTTOM,
                self.tr(Text::NoFile),
                20.0,
                col(t.dim),
            );
        }
        if self.saved {
            cv.text(
                x + 346.0,
                y + h - 30.0,
                Align2::LEFT_BOTTOM,
                self.tr(Text::Saved),
                18.0,
                col(t.ok),
            );
        }
        cv.text(
            x + 30.0,
            y + h - 74.0,
            Align2::LEFT_BOTTOM,
            &format!(
                "{}  -  {}",
                self.tr(Text::TypeValueHint),
                self.tr(Text::ToolOffHint)
            ),
            14.0,
            col(t.dim),
        );
        cv.chip(
            x + w - 860.0,
            y + h - 60.0,
            220.0,
            42.0,
            self.tr(Text::ResetCounts),
            false,
            Act::ResetHoles,
        );
        cv.chip(
            x + w - 620.0,
            y + h - 60.0,
            200.0,
            42.0,
            self.tr(Text::DefaultValues),
            false,
            Act::ToolsDefaults,
        );
        cv.chip(
            x + 30.0,
            y + h - 60.0,
            300.0,
            42.0,
            self.tr(Text::CatOpen),
            false,
            Act::Show(Modal::Catalogue),
        );
        cv.chip(
            x + w - 400.0,
            y + h - 60.0,
            170.0,
            42.0,
            self.tr(Text::Save),
            false,
            Act::ToolsSave,
        );
        cv.chip(
            x + w - 200.0,
            y + h - 60.0,
            170.0,
            42.0,
            self.tr(Text::Close),
            true,
            Act::CloseModal,
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------- the settings

/// The languages of the program with their names in their own language, in the order of the list.
pub(super) fn lang_names() -> &'static [(Lang, &'static str)] {
    static NAMES: std::sync::OnceLock<Vec<(Lang, &'static str)>> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| Lang::ALL.iter().map(|l| (*l, l.native_name())).collect())
}

impl App {
    pub(crate) fn set_theme(&mut self, id: ThemeId) {
        self.theme = Theme::for_id(id);
        self.remember_settings();
    }

    pub(crate) fn set_lang(&mut self, l: Lang) {
        self.lang = l;
        let dl = drill_lang(l);
        self.drill.engine.set_lang(dl);
        self.route.engine.set_lang(dl);
        self.remember_settings();
    }

    pub(crate) fn toggle_tools_on_open(&mut self) {
        self.settings.tools_on_open = !self.settings.tools_on_open;
        self.remember_settings();
    }

    pub(crate) fn toggle_ask(&mut self) {
        self.settings.ask_operator = !self.settings.ask_operator;
        self.remember_settings();
    }

    /// Opens this window directly the next time, or asks again at the launcher.
    pub(crate) fn toggle_skip(&mut self) {
        self.settings.choice = if self.settings.choice == Some(Choice::Modern) {
            None
        } else {
            Some(Choice::Modern)
        };
        self.remember_settings();
    }

    pub(super) fn paint_settings_modal(&self, cv: &mut Cv) {
        let t = cv.t.clone();
        let (x, y, w, h) = (380.0, 30.0, 840.0, 840.0);
        cv.p.rect_filled(
            Rect::from_min_size(Pos2::ZERO, Vec2::new(10_000.0, 10_000.0)),
            0.0,
            alpha(Color32::BLACK, 170),
        );
        cv.card(x, y, w, h, true, None);
        cv.title(x + 30.0, y + 44.0, self.tr(Text::SettingsTitle));
        // the tabs
        for (i, n) in [
            Text::TabGeneral,
            Text::LayerMachine,
            Text::TabJob,
            Text::LevTab,
        ]
        .into_iter()
        .enumerate()
        {
            cv.chip(
                x + 30.0 + i as f32 * 200.0,
                y + 62.0,
                192.0,
                40.0,
                self.tr(n),
                self.settings_tab as usize == i,
                Act::Tab(i as u8),
            );
        }
        // the format of the drill files that declare none, next to the title of the tab of the job
        if self.settings_tab == 2 {
            let lang = super::drill_lang(self.lang);
            let format = format!(
                "{}: {}",
                eh3d_drillpro::texts::tr(lang, eh3d_drillpro::texts::Text::FormatLabel),
                eh3d_drillpro::drill_format::label(lang, self.drill.engine.drill_format())
            );
            cv.chip(
                x + 430.0,
                y + 14.0,
                380.0,
                38.0,
                &format,
                false,
                Act::AskDrillFormat,
            );
        }
        let top = y + 120.0;
        match self.settings_tab {
            0 => {
                // the theme
                cv.text(
                    x + 30.0,
                    top + 8.0,
                    Align2::LEFT_BOTTOM,
                    &self.tr(Text::ThemeLabel).to_uppercase(),
                    12.0,
                    col(t.dim),
                );
                cv.combo(
                    x + 30.0,
                    top + 20.0,
                    380.0,
                    ComboId::Theme,
                    self.tr(self.theme.id.text()),
                    self.combo.is_some_and(|c| c.id == ComboId::Theme),
                );
                cv.text(
                    x + 430.0,
                    top + 8.0,
                    Align2::LEFT_BOTTOM,
                    &self.tr(Text::Language).to_uppercase(),
                    12.0,
                    col(t.dim),
                );
                let lang_name = lang_names()
                    .iter()
                    .find(|(l, _)| *l == self.lang)
                    .map_or("", |(_, n)| *n);
                cv.combo(
                    x + 430.0,
                    top + 20.0,
                    380.0,
                    ComboId::Lang,
                    lang_name,
                    self.combo.is_some_and(|c| c.id == ComboId::Lang),
                );
                // the units of the lengths on the screen
                let uy = top + 100.0;
                cv.text(
                    x + 30.0,
                    uy,
                    Align2::LEFT_BOTTOM,
                    &self.tr(Text::Units).to_uppercase(),
                    12.0,
                    col(t.dim),
                );
                cv.chip(
                    x + 30.0,
                    uy + 12.0,
                    380.0,
                    38.0,
                    self.tr(Text::UnitMm),
                    !self.settings.display_mil,
                    Act::DisplayMil(false),
                );
                cv.chip(
                    x + 420.0,
                    uy + 12.0,
                    380.0,
                    38.0,
                    self.tr(Text::UnitMil),
                    self.settings.display_mil,
                    Act::DisplayMil(true),
                );
                // the speed of the simulation
                let sy = uy + 78.0;
                cv.text(
                    x + 30.0,
                    sy,
                    Align2::LEFT_BOTTOM,
                    &self.tr(Text::SimSpeed).to_uppercase(),
                    12.0,
                    col(t.dim),
                );
                for (i, v) in [0.5f32, 1.0, 2.0, 5.0, 10.0, 50.0].into_iter().enumerate() {
                    cv.chip(
                        x + 30.0 + i as f32 * 130.0,
                        sy + 12.0,
                        122.0,
                        38.0,
                        &format!("x{v}"),
                        (self.settings.sim_speed - v).abs() < 1e-3,
                        Act::SetSpeed(v),
                    );
                }
                // the window fills the screen (F11 does the same)
                cv.chip(
                    x + 30.0,
                    sy + 78.0,
                    380.0,
                    38.0,
                    &format!(
                        "{}{}",
                        if self.settings.fullscreen {
                            "[X] "
                        } else {
                            "[ ] "
                        },
                        self.tr(Text::FullScreen)
                    ),
                    self.settings.fullscreen,
                    Act::ToggleFullscreen,
                );
                // the log of the program
                self.paint_log_section(cv, x, sy + 150.0);
            }
            1 => {
                // the model of the machine
                cv.text(
                    x + 30.0,
                    top + 8.0,
                    Align2::LEFT_BOTTOM,
                    &self.tr(Text::ModelLabel).to_uppercase(),
                    12.0,
                    col(t.dim),
                );
                let models = crate::machines::models();
                cv.combo(
                    x + 30.0,
                    top + 20.0,
                    230.0,
                    ComboId::Model,
                    &models[self.model().min(models.len() - 1)].name(),
                    self.combo.is_some_and(|c| c.id == ComboId::Model),
                );
                // the name and the make and model that the operator gives to this machine (free text, kept in the settings file)
                for (i, (label, value, target)) in [
                    (
                        Text::MachineNameLbl,
                        &self.settings.machine_name,
                        EditTarget::MachineName,
                    ),
                    (
                        Text::MachineMakeLbl,
                        &self.settings.machine_make,
                        EditTarget::MachineMake,
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    let fx = x + 280.0 + i as f32 * 270.0;
                    cv.text_fit(
                        fx,
                        top + 8.0,
                        Align2::LEFT_BOTTOM,
                        &self.tr(label).to_uppercase(),
                        12.0,
                        col(t.dim),
                        250.0,
                    );
                    let r = cv.rect(fx, top + 20.0, 250.0, 38.0);
                    cv.p.rect_stroke(
                        r,
                        6.0 * cv.u,
                        Stroke::new(1.0 * cv.u, alpha(col(t.line), 140)),
                        StrokeKind::Inside,
                    );
                    cv.text_fit(
                        fx + 10.0,
                        top + 46.0,
                        Align2::LEFT_BOTTOM,
                        if value.is_empty() { "-" } else { value },
                        15.0,
                        if value.is_empty() {
                            col(t.dim)
                        } else {
                            col(t.text)
                        },
                        230.0,
                    );
                    cv.hits
                        .push((r, Act::Edit(target, fx + 2.0, top + 22.0, 246.0)));
                }
                let m = models[self.model().min(models.len() - 1)];
                let pr = m.profile();
                // the bar of the tool changer: where its first and its last tool are
                if m.change == crate::machines::ToolChange::Automatic {
                    cv.chip(
                        x + 430.0,
                        top + 66.0,
                        280.0,
                        38.0,
                        self.tr(Text::RackSetupTitle),
                        false,
                        Act::Show(Modal::Bar),
                    );
                }
                let ty = top + 20.0 + 38.0 + 22.0;
                let tc = if m.change == crate::machines::ToolChange::Automatic {
                    self.tr(Text::TcAuto)
                } else {
                    self.tr(Text::TcManual)
                };
                cv.text(
                    x + 30.0,
                    ty + 16.0,
                    Align2::LEFT_BOTTOM,
                    &format!("{}: {}", self.tr(Text::ToolChange), tc),
                    16.0,
                    col(t.text),
                );
                let (ww, wd, wz) = pr.work_mm;
                let (ow, od, oz) = pr.overall_mm;
                cv.text(
                    x + 30.0,
                    ty + 40.0,
                    Align2::LEFT_BOTTOM,
                    &format!(
                        "{}: {} x {} x {} {u} | {}: {} x {} x {} {u} | {:.0} kg{}",
                        self.tr(Text::LblWorkArea),
                        self.len_text(ww),
                        self.len_text(wd),
                        self.len_text(wz),
                        self.tr(Text::LblWholeMachine),
                        self.len_text(ow),
                        self.len_text(od),
                        self.len_text(oz),
                        pr.weight_kg,
                        if m.rack_places() > 0 {
                            format!(" | {} {}", m.rack_places(), self.tr(Text::RackPlaces))
                        } else {
                            String::new()
                        },
                        u = self.len_unit()
                    ),
                    14.0,
                    col(t.dim),
                );
                // the rack of the machine file
                let rack = self.drill.engine.settings().map_or(0, |s| s.atc.len());
                if m.change == crate::machines::ToolChange::Automatic && rack == 0 {
                    cv.text(
                        x + 30.0,
                        ty + 64.0,
                        Align2::LEFT_BOTTOM,
                        self.tr(Text::LblNoRack),
                        14.0,
                        col(t.danger),
                    );
                }
                // the usable area, which can be bigger than the published one
                self.stepper(
                    cv,
                    ty + 80.0,
                    self.tr(Text::TableWidth),
                    &format!("{} {}", self.len_text(self.table.width_mm), self.len_unit()),
                    Field::TableW,
                    [-10.0, -1.0, 1.0, 10.0],
                    true,
                );
                self.stepper(
                    cv,
                    ty + 138.0,
                    self.tr(Text::TableDepth),
                    &format!("{} {}", self.len_text(self.table.depth_mm), self.len_unit()),
                    Field::TableD,
                    [-10.0, -1.0, 1.0, 10.0],
                    true,
                );
                // the unit of the coordinates of the files, as the classic programs have it
                let fy = ty + 232.0;
                cv.text(
                    x + 30.0,
                    fy,
                    Align2::LEFT_BOTTOM,
                    &self.tr(Text::LblFileCoords).to_uppercase(),
                    12.0,
                    col(t.dim),
                );
                let cur = self.file_unit();
                for (i, n) in ["0.1 mil", "1 mil", "0.025 mm", "0.01 mm"]
                    .into_iter()
                    .enumerate()
                {
                    cv.chip(
                        x + 30.0 + i as f32 * 196.0,
                        fy + 12.0,
                        188.0,
                        38.0,
                        n,
                        cur == Some(i as u8),
                        Act::FileUnit(i as u8),
                    );
                }
                cv.text(
                    x + 30.0,
                    fy + 76.0,
                    Align2::LEFT_BOTTOM,
                    &format!("{}: {}", self.tr(Text::Connection), self.connection),
                    15.0,
                    col(t.dim),
                );
                // the spindle the machine carries
                cv.text(
                    x + 30.0,
                    fy + 116.0,
                    Align2::LEFT_BOTTOM,
                    &self.tr(Text::SpindleLbl).to_uppercase(),
                    12.0,
                    col(t.dim),
                );
                for (i, s) in crate::spindle::SpindleId::ALL.into_iter().enumerate() {
                    cv.chip(
                        x + 30.0 + i as f32 * 396.0,
                        fy + 128.0,
                        388.0,
                        38.0,
                        self.spindle_name(s),
                        self.settings.spindle == s,
                        Act::SetSpindle(s),
                    );
                }
                let sp = self.settings.current_spindle();
                cv.text(
                    x + 30.0,
                    fy + 190.0,
                    Align2::LEFT_BOTTOM,
                    &format!(
                        "{}-{} rpm | {} W | XY {} | Z {} mm/min | {:.1} mm",
                        sp.min_rpm,
                        sp.max_rpm,
                        sp.power_w,
                        sp.max_xy_mm_min,
                        sp.max_z_mm_min,
                        sp.max_bit_mm
                    ),
                    14.0,
                    col(t.text),
                );
                for (i, l) in wrap(self.tr(Text::SpindleNote), 90)
                    .iter()
                    .take(3)
                    .enumerate()
                {
                    cv.text(
                        x + 30.0,
                        fy + 214.0 + i as f32 * 18.0,
                        Align2::LEFT_BOTTOM,
                        l,
                        13.0,
                        col(t.dim),
                    );
                }
                // every model but the CCD MTC has its own provisional copy of the limits of the MTC
                if self.settings.spindle_is_provisional() {
                    let per_line = if self.wide_script() { 48 } else { 100 };
                    for (i, l) in wrap(self.tr(Text::SpindleCopyNote), per_line)
                        .iter()
                        .take(4)
                        .enumerate()
                    {
                        cv.text(
                            x + 30.0,
                            fy + 276.0 + i as f32 * 16.0,
                            Align2::LEFT_BOTTOM,
                            l,
                            13.0,
                            col(t.warn),
                        );
                    }
                }
            }
            3 => self.paint_levelling(cv, x, top),
            _ => {
                cv.checkbox(
                    x + 30.0,
                    top + 10.0,
                    780.0,
                    self.tr(Text::SetAskOperator),
                    self.settings.ask_operator,
                    Act::ToggleAsk,
                );
                cv.checkbox(
                    x + 30.0,
                    top + 58.0,
                    780.0,
                    self.tr(Text::SetSkipLauncher),
                    self.settings.choice == Some(Choice::Modern),
                    Act::ToggleSkip,
                );
                cv.checkbox(
                    x + 30.0,
                    top + 106.0,
                    780.0,
                    self.tr(Text::EmergencyShow),
                    self.settings.emergency,
                    Act::ToggleEmergency,
                );
                cv.checkbox(
                    x + 30.0,
                    top + 154.0,
                    780.0,
                    self.tr(Text::SetToolsOnOpen),
                    self.settings.tools_on_open,
                    Act::ToggleToolsOnOpen,
                );
                // the sounds: a list of sixty for each event (and the standard tone, a file of the person's, or none)
                for (i, (cue, label)) in [
                    (Cue::Finished, Text::SoundFinish),
                    (Cue::ToolChange, Text::SoundTool),
                    (Cue::CheckOk, Text::SoundCheckOk),
                    (Cue::CheckNotOk, Text::SoundCheckBad),
                ]
                .into_iter()
                .enumerate()
                {
                    let yy = top + 202.0 + i as f32 * 84.0;
                    cv.text(
                        x + 30.0,
                        yy + 12.0,
                        Align2::LEFT_BOTTOM,
                        &self.tr(label).to_uppercase(),
                        12.0,
                        col(t.dim),
                    );
                    let row = self.combo_current(ComboId::Sound(cue));
                    let items = self.combo_items(ComboId::Sound(cue));
                    cv.combo(
                        x + 30.0,
                        yy + 20.0,
                        560.0,
                        ComboId::Sound(cue),
                        &items[row],
                        self.combo.is_some_and(|c| c.id == ComboId::Sound(cue)),
                    );
                    if self.sound_of(cue).is_on() {
                        cv.chip(
                            x + 610.0,
                            yy + 20.0,
                            160.0,
                            38.0,
                            self.tr(Text::SoundTest),
                            false,
                            Act::SoundTest(cue),
                        );
                    }
                }
                cv.text_fit(
                    x + 30.0,
                    top + 536.0,
                    Align2::LEFT_BOTTOM,
                    crate::tool_text::move_stop_hint(self.lang),
                    13.0,
                    col(t.dim),
                    780.0,
                );
                cv.text(
                    x + 30.0,
                    top + 560.0,
                    Align2::LEFT_BOTTOM,
                    &format!("{}: {}", self.tr(Text::BoardTitle), self.board.describe()),
                    15.0,
                    col(t.dim),
                );
                cv.text(
                    x + 30.0,
                    top + 584.0,
                    Align2::LEFT_BOTTOM,
                    &format!(
                        "{} - {}",
                        crate::launcher::settings_path().display(),
                        env!("CARGO_PKG_VERSION")
                    ),
                    12.0,
                    col(t.dim),
                );
            }
        }
        cv.text(
            x + 30.0,
            y + h - 90.0,
            Align2::LEFT_BOTTOM,
            self.tr(Text::TypeValueHint),
            13.0,
            col(t.dim),
        );
        if self.saved {
            cv.text(
                x + 30.0,
                y + h - 30.0,
                Align2::LEFT_BOTTOM,
                self.tr(Text::Saved),
                18.0,
                col(t.ok),
            );
        }
        cv.chip(
            x + 440.0,
            y + h - 66.0,
            180.0,
            44.0,
            self.tr(Text::Save),
            false,
            Act::SaveSettings,
        );
        cv.chip(
            x + 630.0,
            y + h - 66.0,
            180.0,
            44.0,
            self.tr(Text::Close),
            true,
            Act::CloseModal,
        );
    }

    /// The model of the machine in use.
    pub(crate) fn model(&self) -> usize {
        crate::machines::Model::from_name(&self.settings.model).unwrap_or(0)
    }

    /// The unit of the coordinates of the files in the machine file (0.1 mil, mil, plotter step, 0.01 mm), as an index.
    pub(crate) fn file_unit(&self) -> Option<u8> {
        self.drill.engine.settings().map(|s| s.unit.index() as u8)
    }

    /// Takes a model: the usable area becomes the published one, the tool change is the manual or the automatic one, and the choice is
    /// remembered. The rack positions are the machine file's own.
    pub(crate) fn apply_model(&mut self, i: usize) {
        self.apply_model_with(i, true);
    }

    /// The same, remembering the choice or not.
    pub(crate) fn apply_model_with(&mut self, i: usize, remember: bool) {
        let models = crate::machines::models();
        let Some(m) = models.get(i).copied() else {
            return;
        };
        if self.numbers_held() {
            return;
        }
        let (w, d) = m.profile().work_mm_xy();
        let automatic = m.change == crate::machines::ToolChange::Automatic;
        for (k, side) in [&mut self.drill, &mut self.route].into_iter().enumerate() {
            if let Some(s) = side.engine.settings_mut() {
                s.clip_mm = (w, d);
                // only the drilling program has the tool changer
                if k == 0 {
                    s.auto_change = automatic;
                }
            }
            side.engine.settings_changed();
        }
        // each model has its own spindle limits: the ones of the model that goes are kept and the ones of the new model are taken
        self.settings.switch_model(&m.name());
        self.table = Table::new(w, d);
        self.drill.scene.table = self.table;
        self.route.scene.table = self.table;
        // both views show the new table from the start: the zoom and the shift of the old machine would not fit it
        self.view2d = Default::default();
        self.view3d = Default::default();
        self.saved = false;
        self.apply_panel();
        if remember {
            self.remember_settings();
        }
    }

    /// Changes how the coordinates of the files are read (as the Parameter window of the classic programs does) and reads the files again.
    pub(crate) fn set_file_unit(&mut self, i: u8) {
        let Some(unit) = eh3d_drillpro::config::CoordUnit::from_index(i as u32) else {
            return;
        };
        if self.open_refused() {
            return;
        }
        for side in [&mut self.drill, &mut self.route] {
            if let Some(s) = side.engine.settings_mut() {
                s.unit = unit;
            }
            side.engine.settings_changed();
        }
        self.saved = false;
        self.reload_jobs();
    }

    /// Reads the files of the job again (after a change of the unit of the coordinates).
    pub(crate) fn reload_jobs(&mut self) {
        if let Some(p) = self.drill_path.clone() {
            self.load_drill(&p);
        }
        if let Some(p) = self.route_path.clone() {
            self.load_route(&p);
        }
        self.apply_panel();
    }

    /// A length as it is shown: millimetres with a decimal, or mils (0.001 inch) whole.
    pub(crate) fn len_text(&self, mm: f64) -> String {
        if self.settings.display_mil {
            format!("{:.0}", mm / 0.0254)
        } else {
            format!("{mm:.1}")
        }
    }

    pub(crate) fn len_unit(&self) -> &'static str {
        if self.settings.display_mil {
            "mil"
        } else {
            "mm"
        }
    }

    /// A typed length in the units on the screen, in millimetres.
    pub(crate) fn len_from_display(&self, v: f64) -> f64 {
        if self.settings.display_mil {
            v * 0.0254
        } else {
            v
        }
    }

    pub(crate) fn len_to_display(&self, mm: f64) -> f64 {
        if self.settings.display_mil {
            mm / 0.0254
        } else {
            mm
        }
    }
}

/// The text cut so that it fits `width` design units at the font size (an average letter is a little over half the size), with dots at the end.
pub(super) fn fit_text(text: &str, width: f32, size: f32) -> String {
    let max = ((width / (size * 0.58)).floor().max(4.0)) as usize;
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max - 1).collect();
    out.push('\u{2026}');
    out
}
