// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/edit.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Editing the job from the plan view: choose holes and paths with a click or a box dragged over them (from left to right takes what is
//! wholly inside, from right to left takes whatever the box touches, as the drawing programs do; Ctrl or Shift adds to the choice),
//! copy, paste and delete them, and take a whole tool out of the job. An edit writes the file again (in a folder of its own, the original
//! is never touched) and reads it as any other file, so the engines, the views and the panel all see the same job.

use std::collections::BTreeSet;

use super::view2d::{rotated_drill_text, rotated_plot_text, Rotation};
use super::*;
use crate::jobs;

/// What was copied: the holes (position in mm and tool) and the paths (pen and points in mm).
#[derive(Debug, Clone, Default)]
pub(crate) struct Clip {
    pub holes: Vec<(f64, f64, u8)>,
    pub paths: Vec<(u8, Vec<(f64, f64)>)>,
}

/// How far a pasted copy lands from the original, in mm.
const PASTE_STEP: f64 = 5.0;

// ------------------------------------------------------------------------------------------- the fill of the closed shapes

/// The most tests of a line of the fill against a side of a shape, and the most lines of the fill.
const MAX_FILL_WORK: f64 = 2.0e7;
const MAX_FILL_LINES: usize = 20_000;

/// The x for which `lo <= k * x + c <= hi`.
fn solve(k: f64, c: f64, lo: f64, hi: f64) -> Option<(f64, f64)> {
    if k.abs() < 1e-12 {
        return (lo <= c && c <= hi).then_some((f64::NEG_INFINITY, f64::INFINITY));
    }
    let (p, q) = ((lo - c) / k, (hi - c) / k);
    Some((p.min(q), p.max(q)))
}

/// The run of the horizontal line `y` that is closer than `r` to the side from `a` to `b`, if there is one (what is within `r` of a
/// segment is convex, so it is one run).
fn near(a: (f64, f64), b: (f64, f64), y: f64, r: f64) -> Option<(f64, f64)> {
    let mut run: Option<(f64, f64)> = None;
    let mut add = |lo: f64, hi: f64| {
        if lo <= hi {
            run = Some(run.map_or((lo, hi), |(l, h)| (l.min(lo), h.max(hi))));
        }
    };
    for p in [a, b] {
        let dy = y - p.1;
        if dy.abs() <= r {
            let half = (r * r - dy * dy).sqrt();
            add(p.0 - half, p.0 + half);
        }
    }
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dy);
    if len > 0.0 {
        let (ux, uy) = (dx / len, dy / len);
        if let (Some(along), Some(across)) = (
            solve(ux, (y - a.1) * uy, 0.0, len),
            solve(-uy, (y - a.1) * ux, -r, r),
        ) {
            add(a.0 + along.0.max(across.0), a.0 + along.1.min(across.1));
        }
    }
    run
}

/// The straight cuts that fill the closed shapes of a plot (a shape inside another one is left standing), with a tool of diameter
/// `tool_mm` and lines no more than half of it apart, in the units of the plot: every end is a whole unit on the inner side, so the centre
/// of the tool is never closer to an outline than its radius. They take the pen of the first closed shape. `None` when it would be too much.
/// The same fill as the one of the drawings of EH3D-PHOENIX-CNC.
pub(crate) fn fill_lines(
    plot: &eh3d_routepro::hpgl::Plot,
    tool_mm: f64,
) -> Option<Vec<eh3d_routepro::hpgl::Polyline>> {
    let closed: Vec<&eh3d_routepro::hpgl::Polyline> = plot
        .paths
        .iter()
        .filter(|p| p.points.len() > 3 && p.points.first() == p.points.last())
        .collect();
    let Some(pen) = closed.first().map(|p| p.pen) else {
        return Some(Vec::new());
    };
    let sides: Vec<((f64, f64), (f64, f64))> = closed
        .iter()
        .flat_map(|p| p.points.windows(2))
        .map(|w| {
            (
                (f64::from(w[0].0), f64::from(w[0].1)),
                (f64::from(w[1].0), f64::from(w[1].1)),
            )
        })
        .collect();
    let (low, high) = sides
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), (a, _)| {
            (l.min(a.1), h.max(a.1))
        });
    let tool = tool_mm / eh3d_routepro::hpgl::UNIT_MM;
    let radius = tool / 2.0;
    let (first, last) = ((low + radius - 1e-6).ceil(), (high - radius + 1e-6).floor());
    let mut out = Vec::new();
    if tool <= 0.0 || last < first {
        return Some(out);
    }
    let span = last - first;
    let gaps = (span / radius.max(1.0) - 1e-9).ceil().max(0.0);
    if (gaps + 1.0) * sides.len() as f64 > MAX_FILL_WORK {
        return None;
    }
    // a cut may touch the outline: what is refused is coming closer than the radius
    let clear = radius - 1e-7;
    let mut before = f64::NEG_INFINITY;
    for line in 0..=gaps as usize {
        let part = if gaps > 0.0 { line as f64 / gaps } else { 0.0 };
        let y = (first + span * part).round();
        if y <= before {
            continue;
        }
        before = y;
        let mut crossings: Vec<f64> = sides
            .iter()
            .filter(|(a, b)| (a.1 <= y) != (b.1 <= y))
            .map(|(a, b)| a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1))
            .collect();
        crossings.sort_by(f64::total_cmp);
        let mut banned: Vec<(f64, f64)> = sides
            .iter()
            .filter_map(|&(a, b)| near(a, b, y, clear))
            .collect();
        banned.sort_by(|p, q| p.0.total_cmp(&q.0));
        for inside in crossings.as_chunks::<2>().0 {
            let mut from = inside[0];
            let end = (f64::INFINITY, f64::INFINITY);
            for &(lo, hi) in banned.iter().chain([&end]) {
                let to = lo.min(inside[1]);
                let (a, b) = ((from - 1e-6).ceil(), (to + 1e-6).floor());
                if b > a {
                    if out.len() >= MAX_FILL_LINES {
                        return None;
                    }
                    out.push(eh3d_routepro::hpgl::Polyline {
                        pen,
                        points: vec![(a as i32, y as i32), (b as i32, y as i32)],
                    });
                }
                from = from.max(hi);
                if from >= inside[1] {
                    break;
                }
            }
        }
    }
    Some(out)
}

/// Whether every cut of the fill of a plot is in it.
pub(super) fn fill_present(plot: &eh3d_routepro::hpgl::Plot, tool_mm: f64) -> bool {
    let Some(fill) = fill_lines(plot, tool_mm).filter(|f| !f.is_empty()) else {
        return false;
    };
    let have: std::collections::HashSet<(u8, &[(i32, i32)])> = plot
        .paths
        .iter()
        .map(|p| (p.pen, p.points.as_slice()))
        .collect();
    fill.iter()
        .all(|f| have.contains(&(f.pen, f.points.as_slice())))
}

// ----------------------------------------------------------------------------- which paths of a routing file are the fill

/// The file the window writes beside a routing file of its own to say which of its paths are the fill: a line with the width of the tool in
/// mm, and a line with the places of those paths. It follows the file through a turn of the work, an undo and a job taken up again, where the
/// cuts no longer lie flat or the width is no longer the one on the screen.
fn fill_note(plot: &Path) -> PathBuf {
    let mut name = plot.as_os_str().to_os_string();
    name.push(".fill");
    PathBuf::from(name)
}

fn read_fill_note(plot: &Path) -> Option<(f64, Vec<usize>)> {
    let text = std::fs::read_to_string(fill_note(plot)).ok()?;
    let mut lines = text.lines();
    let tool: f64 = lines.next()?.parse().ok()?;
    let places = lines
        .next()?
        .split_whitespace()
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<usize>>>()?;
    (0.1..=20.0).contains(&tool).then_some((tool, places))
}

/// Writes the note of a routing file, or takes it away when no path of it is the fill.
fn write_fill_note(plot: &Path, tool_mm: f64, mask: &[bool]) {
    let places: Vec<String> = (0..mask.len())
        .filter(|&i| mask[i])
        .map(|i| i.to_string())
        .collect();
    if places.is_empty() {
        let _ = std::fs::remove_file(fill_note(plot));
    } else if let Err(e) = std::fs::write(
        fill_note(plot),
        format!("{tool_mm}\n{}\n", places.join(" ")),
    ) {
        crate::applog::warn("file", format!("the note of the fill was not written: {e}"));
    }
}

/// For each path of a plot, whether it is a cut of the fill, and the width of the tool of that fill. The note of the file says it; a file with
/// no note holds a fill when all the cuts of the fill of its closed shapes with a tool of `tool_mm` are in it.
fn fill_mask(file: &Path, plot: &eh3d_routepro::hpgl::Plot, tool_mm: f64) -> (Vec<bool>, f64) {
    let mut mask = vec![false; plot.paths.len()];
    if let Some((tool, places)) = read_fill_note(file) {
        // every cut of a fill is one straight move: a note that says otherwise is not of this file
        if places
            .iter()
            .all(|&i| plot.paths.get(i).is_some_and(|p| p.points.len() == 2))
        {
            for i in places {
                mask[i] = true;
            }
            return (mask, tool);
        }
    }
    if fill_present(plot, tool_mm) {
        let fill = fill_lines(plot, tool_mm).unwrap_or_default();
        let lines: std::collections::HashSet<(u8, &[(i32, i32)])> =
            fill.iter().map(|f| (f.pen, f.points.as_slice())).collect();
        for (m, p) in mask.iter_mut().zip(&plot.paths) {
            *m = lines.contains(&(p.pen, p.points.as_slice()));
        }
    }
    (mask, tool_mm)
}

/// Keeps the paths `keep` says (by place and path), and what is known of each of them.
fn keep_paths(
    plot: &mut eh3d_routepro::hpgl::Plot,
    mask: &mut Vec<bool>,
    mut keep: impl FnMut(usize, &eh3d_routepro::hpgl::Polyline) -> bool,
) {
    let mut kept = Vec::with_capacity(mask.len());
    let mut i = 0;
    plot.paths.retain(|p| {
        let stays = keep(i, p);
        if stays {
            kept.push(mask.get(i).copied().unwrap_or(false));
        }
        i += 1;
        stays
    });
    *mask = kept;
}

/// The words of the two mirrors, in the order of the other words.
pub(super) fn mirror_words(lang: Lang, left_right: bool) -> &'static str {
    pick(
        lang,
        if left_right {
            [
                "Mirror left-right",
                "Espejo izq.-der.",
                "Spiegeln links-rechts",
                "Miroir gauche-droite",
                "Specchia sx-dx",
                "左右反転",
                "左右镜像",
                "Espelhar esq.-dir.",
            ]
        } else {
            [
                "Mirror top-bottom",
                "Espejo arriba-abajo",
                "Spiegeln oben-unten",
                "Miroir haut-bas",
                "Specchia alto-basso",
                "上下反転",
                "上下镜像",
                "Espelhar cima-baixo",
            ]
        },
    )
}

/// The words of the fill, in the order en, es, de, fr, it, ja, zh, pt.
fn pick(lang: Lang, row: [&'static str; 8]) -> &'static str {
    match lang {
        Lang::En => row[0],
        Lang::Es => row[1],
        Lang::De => row[2],
        Lang::Fr => row[3],
        Lang::It => row[4],
        Lang::Ja => row[5],
        Lang::Zh => row[6],
        Lang::Pt => row[7],
    }
}

pub(super) fn fill_words(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Fill closed shapes",
            "Rellenar figuras cerradas",
            "Geschlossene Formen füllen",
            "Remplir les formes fermées",
            "Riempi le figure chiuse",
            "閉じた形を塗りつぶす",
            "填充封闭图形",
            "Preencher figuras fechadas",
        ],
    )
}

fn no_fill_words(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Nothing was filled: there is no closed shape wider than the tool, or the fill would be too big.",
            "No se ha rellenado nada: no hay ninguna figura cerrada más ancha que la herramienta, o el relleno sería demasiado grande.",
            "Nichts gefüllt: Keine geschlossene Form ist breiter als das Werkzeug, oder die Füllung wäre zu groß.",
            "Rien n'a été rempli : aucune forme fermée n'est plus large que l'outil, ou le remplissage serait trop grand.",
            "Non è stato riempito nulla: nessuna figura chiusa è più larga dell'utensile, oppure il riempimento sarebbe troppo grande.",
            "塗りつぶしませんでした。工具より広い閉じた形がないか、塗りつぶしが大きすぎます。",
            "未填充任何内容：没有比刀具宽的封闭图形，或填充量过大。",
            "Nada foi preenchido: não há figura fechada mais larga do que a ferramenta, ou o preenchimento seria demasiado grande.",
        ],
    )
}

pub(super) fn capped_words(lang: Lang, columns: u32, rows: u32) -> String {
    pick(
        lang,
        [
            "Too many copies for this work: the panel is cut down to {c} x {r}.",
            "Demasiadas copias para este trabajo: el panel se recorta a {c} x {r}.",
            "Zu viele Kopien für diese Arbeit: Das Nutzen wird auf {c} x {r} gekürzt.",
            "Trop de copies pour ce travail : le panneau est réduit à {c} x {r}.",
            "Troppe copie per questo lavoro: il pannello è ridotto a {c} x {r}.",
            "この作業にはコピーが多すぎます。面付けを {c} x {r} に減らしました。",
            "此作业的副本过多：拼板缩减为 {c} x {r}。",
            "Cópias a mais para este trabalho: o painel é reduzido a {c} x {r}.",
        ],
    )
    .replace("{c}", &columns.to_string())
    .replace("{r}", &rows.to_string())
}

/// The state of the job to come back to: its two files and the turn of the work.
#[derive(Debug, Clone)]
pub(crate) struct Snapshot {
    pub drill: Option<PathBuf>,
    pub route: Option<PathBuf>,
    pub rotation: u8,
}

fn identity() -> Rotation {
    Rotation {
        quarters: 0,
        center: (0.0, 0.0),
        shift: (0.0, 0.0),
    }
}

/// Does the segment touch the box?
fn segment_in_box(a: (f64, f64), b: (f64, f64), lo: (f64, f64), hi: (f64, f64)) -> bool {
    let inside = |p: (f64, f64)| p.0 >= lo.0 && p.0 <= hi.0 && p.1 >= lo.1 && p.1 <= hi.1;
    if inside(a) || inside(b) {
        return true;
    }
    // Liang-Barsky
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [
        (-dx, a.0 - lo.0),
        (dx, hi.0 - a.0),
        (-dy, a.1 - lo.1),
        (dy, hi.1 - a.1),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return false;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                t0 = t0.max(r);
            } else {
                t1 = t1.min(r);
            }
            if t0 > t1 {
                return false;
            }
        }
    }
    true
}

fn dist_to_segment(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 <= 1e-12 {
        0.0
    } else {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
    };
    ((p.0 - (a.0 + t * dx)).powi(2) + (p.1 - (a.1 + t * dy)).powi(2)).sqrt()
}

impl App {
    /// A point of the screen as a point of the table in mm (the plan view as it was drawn last).
    pub(crate) fn plan_point(&self, pos: Pos2) -> Option<(f64, f64)> {
        let (scale, ox, oy, vx, vy) = self.plan_xf.get();
        if scale <= 0.0 || self.screen != Screen::Viewer {
            return None;
        }
        let u = self.ui_scale.max(0.01) as f64;
        let px = (pos.x - self.ui_origin.x) as f64 / u - vx;
        let py = (pos.y - self.ui_origin.y) as f64 / u - vy;
        Some(((px - ox) / scale, self.table.depth_mm - (py - oy) / scale))
    }

    pub(crate) fn selection_count(&self) -> usize {
        self.sel_holes.len() + self.sel_paths.len()
    }

    pub(crate) fn clear_selection(&mut self) {
        self.sel_holes.clear();
        self.sel_paths.clear();
        self.band = None;
    }

    pub(crate) fn toggle_select_mode(&mut self) {
        self.select_mode = !self.select_mode;
        if self.select_mode {
            self.move_board = false;
            self.move_design = false;
        } else {
            self.band = None;
        }
    }

    pub(crate) fn select_all(&mut self) {
        self.sel_holes = (0..self.drill.scene.holes.len()).collect();
        self.sel_paths = (0..self.route.scene.paths.len()).collect();
    }

    /// Chooses what a box takes; `crossing` takes whatever it touches, otherwise only what is wholly inside. `add` keeps the earlier choice.
    pub(crate) fn select_in_box(
        &mut self,
        a: (f64, f64),
        b: (f64, f64),
        crossing: bool,
        add: bool,
    ) {
        let lo = (a.0.min(b.0), a.1.min(b.1));
        let hi = (a.0.max(b.0), a.1.max(b.1));
        let inside = |p: (f64, f64)| p.0 >= lo.0 && p.0 <= hi.0 && p.1 >= lo.1 && p.1 <= hi.1;
        if !add {
            self.sel_holes.clear();
            self.sel_paths.clear();
        }
        if self.layers[0] {
            for (i, h) in self.drill.scene.holes.iter().enumerate() {
                if inside((h.x_mm, h.y_mm)) {
                    self.sel_holes.insert(i);
                }
            }
        }
        if self.layers[1] {
            for (i, p) in self.route.scene.paths.iter().enumerate() {
                let hit = if crossing {
                    p.points.iter().any(|&q| inside(q))
                        || p.points
                            .windows(2)
                            .any(|w| segment_in_box(w[0], w[1], lo, hi))
                } else {
                    !p.points.is_empty() && p.points.iter().all(|&q| inside(q))
                };
                if hit {
                    self.sel_paths.insert(i);
                }
            }
        }
    }

    /// A click: the nearest hole or path within a few pixels is chosen (with `add`, it is added or taken away); a click on nothing clears the choice.
    pub(crate) fn select_at(&mut self, p: (f64, f64), add: bool) {
        let scale = self.plan_xf.get().0.max(1e-6);
        let tol = 7.0 / scale;
        let mut best: Option<(f64, bool, usize)> = None;
        if self.layers[0] {
            for (i, h) in self.drill.scene.holes.iter().enumerate() {
                let d =
                    ((h.x_mm - p.0).powi(2) + (h.y_mm - p.1).powi(2)).sqrt() - h.diameter_mm / 2.0;
                if d <= tol && best.is_none_or(|b| d < b.0) {
                    best = Some((d, true, i));
                }
            }
        }
        if self.layers[1] {
            for (i, path) in self.route.scene.paths.iter().enumerate() {
                for w in path.points.windows(2) {
                    let d = dist_to_segment(p, w[0], w[1]);
                    if d <= tol && best.is_none_or(|b| d < b.0) {
                        best = Some((d, false, i));
                    }
                }
            }
        }
        match best {
            None => {
                if !add {
                    self.sel_holes.clear();
                    self.sel_paths.clear();
                }
            }
            Some((_, hole, i)) => {
                if !add {
                    self.sel_holes.clear();
                    self.sel_paths.clear();
                }
                let set = if hole {
                    &mut self.sel_holes
                } else {
                    &mut self.sel_paths
                };
                if !set.remove(&i) || !add {
                    set.insert(i);
                }
            }
        }
    }

    /// The hole or path nearest to a point of the table within a few pixels: (is a hole, index).
    fn nearest(&self, p: (f64, f64)) -> Option<(bool, usize)> {
        let tol = 7.0 / self.plan_xf.get().0.max(1e-6);
        let mut best: Option<(f64, bool, usize)> = None;
        if self.layers[0] {
            for (i, h) in self.drill.scene.holes.iter().enumerate() {
                let d =
                    ((h.x_mm - p.0).powi(2) + (h.y_mm - p.1).powi(2)).sqrt() - h.diameter_mm / 2.0;
                if d <= tol && best.is_none_or(|b| d < b.0) {
                    best = Some((d, true, i));
                }
            }
        }
        if self.layers[1] {
            for (i, path) in self.route.scene.paths.iter().enumerate() {
                for w in path.points.windows(2) {
                    let d = dist_to_segment(p, w[0], w[1]);
                    if d <= tol && best.is_none_or(|b| d < b.0) {
                        best = Some((d, false, i));
                    }
                }
            }
        }
        best.map(|(_, hole, i)| (hole, i))
    }

    /// Is the point over something of the choice? (A drag that starts there moves the choice; anywhere else it draws a box.)
    pub(crate) fn is_over_choice(&self, p: (f64, f64)) -> bool {
        match self.nearest(p) {
            Some((true, i)) => self.sel_holes.contains(&i),
            Some((false, i)) => self.sel_paths.contains(&i),
            None => false,
        }
    }

    /// The holes and paths of the board file (not of the copies of the panel) that the choice stands for: a panel repeats the board, so a hole of any copy
    /// is the same hole of the file. Paths are left out when the tabs have cut them into pieces.
    fn file_sets(&self) -> (BTreeSet<usize>, BTreeSet<usize>) {
        let (bh, bp) = (self.drill.base.holes.len(), self.route.base.paths.len());
        let holes = self
            .sel_holes
            .iter()
            .filter(|_| bh > 0)
            .map(|i| i % bh)
            .collect();
        let copies = self
            .panel_applied
            .map_or(1, |(c, r, _)| (c * r).max(1) as usize);
        let paths = if bp > 0 && self.route.scene.paths.len() == bp * copies {
            self.sel_paths.iter().map(|i| i % bp).collect()
        } else {
            BTreeSet::new()
        };
        (holes, paths)
    }

    /// Where the copy of the panel that holds item `i` of a scene of `n` items per board sits, in mm.
    fn copy_offset(&self, i: usize, n: usize) -> (f64, f64) {
        match self.panel_applied {
            Some((c, _, pitch)) if n > 0 && c > 0 => {
                let copy = (i / n) as u32;
                ((copy % c) as f64 * pitch.0, (copy / c) as f64 * pitch.1)
            }
            _ => (0.0, 0.0),
        }
    }

    /// Takes the state of the job as it is now, to come back to it.
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            drill: self.drill_path.clone(),
            route: self.route_path.clone(),
            rotation: self.rotation,
        }
    }

    pub(super) fn push_undo(&mut self) {
        let s = self.snapshot();
        self.undo.push(s);
        self.redo.clear();
        if self.undo.len() > 50 {
            self.undo.remove(0);
        }
    }

    pub(super) fn restore(&mut self, s: Snapshot) {
        let (had_drill, had_route) = (self.drill_path.is_some(), self.route_path.is_some());
        self.drill_path = s.drill;
        self.route_path = s.route;
        self.rotation = s.rotation;
        // a job that had no file of one kind before something was added to it: going back leaves that side empty
        if had_drill && self.drill_path.is_none() {
            self.drill.scene = Scene::new(self.table);
            self.drill.base = Scene::new(self.table);
            self.job_drill = false;
        }
        if had_route && self.route_path.is_none() {
            self.route.scene = Scene::new(self.table);
            self.route.base = Scene::new(self.table);
            self.job_route = false;
        }
        self.reload_jobs();
        self.job_drill |= !had_drill && self.drill_path.is_some();
        self.job_route |= !had_route && self.route_path.is_some();
        self.clear_selection();
        self.saved = false;
    }

    pub(crate) fn undo_edit(&mut self) {
        if self.design_locked() {
            return;
        }
        if let Some(s) = self.undo.pop() {
            let now = self.snapshot();
            self.redo.push(now);
            self.restore(s);
        }
    }

    pub(crate) fn redo_edit(&mut self) {
        if self.design_locked() {
            return;
        }
        if let Some(s) = self.redo.pop() {
            let now = self.snapshot();
            self.undo.push(now);
            self.restore(s);
        }
    }

    /// Moves what is chosen by this much (mm): the holes and paths change place in the file; the choice stays.
    pub(crate) fn move_selection(&mut self, dx: f64, dy: f64) {
        if self.design_locked() {
            return;
        }
        let (holes, paths) = self.file_sets();
        if holes.is_empty() && paths.is_empty() {
            return;
        }
        self.push_undo();
        let mut changed = false;
        if !holes.is_empty() {
            changed |= self.edit_drill(|f, (ux, uy), _| {
                for (i, h) in f.holes.iter_mut().enumerate() {
                    if holes.contains(&i) {
                        h.x_mil += (dx / ux).round() as i32;
                        h.y_mil += (dy / uy).round() as i32;
                    }
                }
            });
        }
        if !paths.is_empty() {
            changed |= self.edit_route(|p, _, _| {
                let u = eh3d_routepro::hpgl::UNIT_MM;
                for (i, q) in p.paths.iter_mut().enumerate() {
                    if paths.contains(&i) {
                        for pt in &mut q.points {
                            pt.0 += (dx / u).round() as i32;
                            pt.1 += (dy / u).round() as i32;
                        }
                    }
                }
            });
        }
        if changed {
            self.saved = false;
            self.refit_table();
            self.apply_panel();
        }
    }

    pub(crate) fn copy_selection(&mut self) {
        if self.selection_count() == 0 {
            return;
        }
        let mut c = Clip::default();
        let (bh, bp) = (self.drill.base.holes.len(), self.route.base.paths.len());
        for &i in &self.sel_holes {
            if let Some(h) = self.drill.scene.holes.get(i) {
                // in the place of the board, not of the copy of the panel it was chosen in
                let (ox, oy) = self.copy_offset(i, bh);
                c.holes.push((h.x_mm - ox, h.y_mm - oy, h.tool));
            }
        }
        for &i in &self.sel_paths {
            if let Some(p) = self.route.scene.paths.get(i) {
                let (ox, oy) = self.copy_offset(i, bp);
                c.paths.push((
                    p.tool,
                    p.points.iter().map(|&(x, y)| (x - ox, y - oy)).collect(),
                ));
            }
        }
        self.clip = c;
        self.paste_n = 0;
    }

    pub(crate) fn cut_selection(&mut self) {
        if self.design_locked() {
            return;
        }
        self.copy_selection();
        self.delete_selection();
    }

    /// A folder of its own for the next file written by an edit.
    pub(super) fn edit_dir(&mut self) -> PathBuf {
        // the folder is the program's own (two windows, or two tests, never write the same file)
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
        self.edit_serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst) as u32;
        let d = self.archive_dir.join(format!(
            "edited-{}-{}",
            std::process::id(),
            self.edit_serial
        ));
        let _ = std::fs::create_dir_all(&d);
        d
    }

    /// The turn of the work becomes part of the files, so that an edit and the positions on the screen agree.
    fn bake_rotation(&mut self) {
        if self.rotation == 0 {
            return;
        }
        let d = self.drill_path.clone().map(|p| self.source_for(&p, true));
        // known from the file before the turn, and written beside the turned one
        let fill = self.route_path.as_ref().map(|p| self.fill_of_file(p));
        let r = self.route_path.clone().map(|p| self.source_for(&p, false));
        let mut keep = |from: Option<PathBuf>| -> Option<PathBuf> {
            let from = from?;
            let to = self.edit_dir().join(from.file_name()?);
            std::fs::copy(&from, &to).ok().map(|_| to)
        };
        let (d, r) = (keep(d), keep(r));
        if d.is_some() {
            self.drill_path = d;
        }
        if let (Some(to), Some((mask, tool))) = (&r, fill) {
            write_fill_note(to, tool, &mask);
        }
        if r.is_some() {
            self.route_path = r;
        }
        self.rotation = 0;
    }

    /// Which paths of a routing file as it is (not turned) are the fill, and the width of its tool.
    pub(super) fn fill_of_file(&self, path: &Path) -> (Vec<bool>, f64) {
        let plot = jobs::read_latin1(path).ok().and_then(|t| {
            eh3d_routepro::hpgl::parse_limited(&t, self.route_segments(), &ReaderLimits::default())
                .ok()
        });
        plot.map_or((Vec::new(), self.panel.fill_tool_mm), |(p, _)| {
            fill_mask(path, &p, self.panel.fill_tool_mm)
        })
    }

    /// Reads the drilling file, lets `f` change it (with the unit of its coordinates and the offset of the machine), writes it again and loads it.
    pub(super) fn edit_drill(
        &mut self,
        f: impl FnOnce(&mut eh3d_drillpro::ncd::DrillFile, (f64, f64), (f64, f64)),
    ) -> bool {
        self.bake_rotation();
        let Some(path) = self.drill_path.clone() else {
            return false;
        };
        let Some(mut file) = jobs::read_latin1(&path)
            .ok()
            .and_then(|t| jobs::whole_drill_as(&t, self.drill.engine.drill_format()))
        else {
            return false;
        };
        let (unit, offset, scale) = self
            .drill
            .engine
            .settings()
            .map_or((0.0254, (0.0, 0.0), (1.0, 1.0)), |s| {
                (s.unit.mm(), s.offset_mm, s.scale)
            });
        let was_empty = self.drill.scene.holes.is_empty();
        // what one unit of the file is on the table: the scale of the machine is applied again when it is read
        let ok = |k: f64| if k > 0.0 { k } else { 1.0 };
        f(&mut file, (unit * ok(scale.0), unit * ok(scale.1)), offset);
        let Some(name) = path.file_name() else {
            return false;
        };
        let out = self.edit_dir().join(name);
        if std::fs::write(&out, rotated_drill_text(&file, &identity(), unit)).is_err() {
            return false;
        }
        self.load_drill(&out);
        if self.drill.scene.holes.is_empty() {
            self.job_drill = false;
        } else if was_empty {
            self.job_drill = true;
        }
        true
    }

    /// The same for the routing file; `f` also has, for each path, whether it is a cut of the fill, and keeps it in step with the paths.
    pub(super) fn edit_route(
        &mut self,
        f: impl FnOnce(&mut eh3d_routepro::hpgl::Plot, &mut Vec<bool>, (f64, f64)),
    ) -> bool {
        self.bake_rotation();
        let Some(path) = self.route_path.clone() else {
            return false;
        };
        let Some(mut plot) = jobs::read_latin1(&path)
            .ok()
            .filter(|t| jobs::unread_plot(t).is_none())
            .map(|t| eh3d_routepro::hpgl::parse_with(&t, self.route_segments()))
        else {
            return false;
        };
        let offset = self
            .route
            .engine
            .settings()
            .map_or((0.0, 0.0), |s| s.offset_mm);
        let was_empty = self.route.scene.paths.is_empty();
        let (mut mask, tool) = fill_mask(&path, &plot, self.panel.fill_tool_mm);
        f(&mut plot, &mut mask, offset);
        mask.resize(plot.paths.len(), false);
        let Some(name) = path.file_name() else {
            return false;
        };
        let out = self.edit_dir().join(name);
        if std::fs::write(&out, rotated_plot_text(&plot, &identity())).is_err() {
            return false;
        }
        write_fill_note(&out, tool, &mask);
        self.load_route(&out);
        if self.route.scene.paths.is_empty() {
            self.job_route = false;
        } else if was_empty {
            self.job_route = true;
        }
        true
    }

    /// Fills the closed shapes of the routing file with straight cuts, before the other paths, or takes that fill away. It is an edit like
    /// any other: the file is written again in a folder of its own and it can be undone. Nothing is filled until it is asked for.
    pub(crate) fn toggle_fill(&mut self) {
        if self.design_locked() {
            return;
        }
        let (tool, take) = (self.panel.fill_tool_mm, self.fill_on);
        self.push_undo();
        let mut done = false;
        let written = self.edit_route(|p, mask, _| {
            if take {
                // the cuts that are the fill, wherever a turn or a move has taken them
                let was = mask.clone();
                keep_paths(p, mask, |i, _| !was.get(i).copied().unwrap_or(false));
                done = was.contains(&true);
                return;
            }
            let Some(fill) = fill_lines(p, tool).filter(|f| !f.is_empty()) else {
                return;
            };
            let lines: std::collections::HashSet<(u8, Vec<(i32, i32)>)> =
                fill.iter().map(|f| (f.pen, f.points.clone())).collect();
            keep_paths(p, mask, |_, q| !lines.contains(&(q.pen, q.points.clone())));
            let mut marks = vec![true; fill.len()];
            marks.append(mask);
            *mask = marks;
            let mut all = fill;
            all.append(&mut p.paths);
            p.paths = all;
            done = true;
        });
        if written && done {
            self.clear_selection();
            self.edited();
        } else {
            // nothing changed: the step is not one to come back from
            self.undo.pop();
            self.message = Some(no_fill_words(self.lang).to_string());
        }
    }

    /// Mirrors the work, left to right or top to bottom, for the second side of a board: about the line of the fixing holes when the job has
    /// them (see [`crate::fixing`]) and else on its own middle. Both files about the same line, so the holes and the paths stay on one
    /// another. It is an edit like any other: the original is never touched and it can be undone.
    pub(crate) fn mirror_work(&mut self, left_right: bool) {
        if self.design_locked() {
            return;
        }
        let Some(b) = self.board() else { return };
        let holes: Vec<(f64, f64, f64)> = self
            .drill
            .base
            .holes
            .iter()
            .map(|h| (h.x_mm, h.y_mm, h.diameter_mm))
            .collect();
        let cuts: Vec<(f64, f64)> = self
            .route
            .base
            .paths
            .iter()
            .flat_map(|p| p.points.iter().copied())
            .collect();
        let pins = crate::fixing::mirror_axis(&holes, &cuts, left_right);
        let (mut cx, mut cy) = ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0);
        if let Some(axis) = pins {
            if left_right {
                cx = axis;
            } else {
                cy = axis;
            }
        }
        self.push_undo();
        // a coordinate of a file becomes `k - coordinate`, with `k` whole: nothing is rounded twice, and mirrored again it is where it was
        let k =
            move |off: f64, middle: f64, unit: f64| (2.0 * (middle - off) / unit).round() as i32;
        let mut whole = true;
        if self.drill_path.is_some() {
            whole = self.edit_drill(|f, (ux, uy), off| {
                let (kx, ky) = (k(off.0, cx, ux), k(off.1, cy, uy));
                for h in &mut f.holes {
                    if left_right {
                        h.x_mil = kx.saturating_sub(h.x_mil);
                    } else {
                        h.y_mil = ky.saturating_sub(h.y_mil);
                    }
                }
            });
        }
        if whole && self.route_path.is_some() {
            whole = self.edit_route(|p, _, off| {
                let u = eh3d_routepro::hpgl::UNIT_MM;
                let (kx, ky) = (k(off.0, cx, u), k(off.1, cy, u));
                for pt in p.paths.iter_mut().flat_map(|q| &mut q.points) {
                    if left_right {
                        pt.0 = kx.saturating_sub(pt.0);
                    } else {
                        pt.1 = ky.saturating_sub(pt.1);
                    }
                }
            });
        }
        if whole {
            self.clear_selection();
            self.edited();
            if self.message.is_none() {
                let said = if pins.is_some() {
                    crate::tool_text::mirrored_on_pins(self.lang)
                } else {
                    crate::tool_text::mirrored_on_middle(self.lang)
                };
                self.message = Some(said.to_string());
            }
        } else if let Some(before) = self.undo.pop() {
            // one of the two could not be written again: neither is left mirrored
            self.restore(before);
        }
    }

    /// What has to be done after an edit so that everything shows the new job.
    pub(super) fn edited(&mut self) {
        self.saved = false;
        self.refit_table();
        self.apply_panel();
    }

    pub(crate) fn delete_selection(&mut self) {
        if self.design_locked() {
            return;
        }
        let (holes, paths) = self.file_sets();
        if holes.is_empty() && paths.is_empty() {
            return;
        }
        self.push_undo();
        let mut changed = false;
        if !holes.is_empty() {
            changed |= self.edit_drill(|f, _, _| {
                let mut i = 0;
                f.holes.retain(|_| {
                    i += 1;
                    !holes.contains(&(i - 1))
                });
            });
        }
        if !paths.is_empty() {
            changed |= self.edit_route(|p, mask, _| {
                keep_paths(p, mask, |i, _| !paths.contains(&i));
            });
        }
        self.clear_selection();
        if changed {
            self.edited();
        }
    }

    /// Takes a whole tool out of the job: its holes or its paths go from the file, the views and the panel.
    pub(crate) fn remove_tool(&mut self, prog: Program, tool: u8) {
        if self.design_locked() {
            return;
        }
        self.push_undo();
        let changed = match prog {
            Program::Drill => self.edit_drill(|f, _, _| {
                f.holes.retain(|h| h.tool != tool);
                f.tools.retain(|t| *t != tool);
                f.diameters.retain(|(t, _)| *t != tool);
            }),
            Program::Route => {
                self.edit_route(|p, mask, _| keep_paths(p, mask, |_, q| q.pen != tool))
            }
        };
        self.off_tools.retain(|x| *x != (prog, tool));
        self.start_at.retain(|x| *x != (prog, tool));
        self.clear_selection();
        if changed {
            self.edited();
        }
    }

    /// Pastes the copy a few millimetres from where it was (each paste a step further), and chooses the new ones.
    pub(crate) fn paste_clip(&mut self) {
        if self.design_locked() {
            return;
        }
        let clip = self.clip.clone();
        if clip.holes.is_empty() && clip.paths.is_empty() {
            return;
        }
        self.push_undo();
        self.paste_n += 1;
        let (dx, dy) = (
            PASTE_STEP * self.paste_n as f64,
            -PASTE_STEP * self.paste_n as f64,
        );
        let (mut new_holes, mut new_paths) = (BTreeSet::new(), BTreeSet::new());
        let mut changed = false;
        if !clip.holes.is_empty() {
            let before = self.drill.base.holes.len();
            changed |= self.edit_drill(|f, (ux, uy), off| {
                for &(x, y, tool) in &clip.holes {
                    f.holes.push(eh3d_drillpro::ncd::Hole {
                        tool,
                        x_mil: ((x + dx - off.0) / ux).round() as i32,
                        y_mil: ((y + dy - off.1) / uy).round() as i32,
                    });
                    if !f.tools.contains(&tool) {
                        f.tools.push(tool);
                    }
                }
            });
            new_holes.extend(before..self.drill.base.holes.len());
        }
        if !clip.paths.is_empty() {
            let before = self.route.base.paths.len();
            changed |= self.edit_route(|p, _, off| {
                let u = eh3d_routepro::hpgl::UNIT_MM;
                for (pen, pts) in &clip.paths {
                    p.paths.push(eh3d_routepro::hpgl::Polyline {
                        pen: *pen,
                        points: pts
                            .iter()
                            .map(|&(x, y)| {
                                (
                                    ((x + dx - off.0) / u).round() as i32,
                                    ((y + dy - off.1) / u).round() as i32,
                                )
                            })
                            .collect(),
                    });
                }
            });
            new_paths.extend(before..self.route.base.paths.len());
        }
        if changed {
            self.sel_holes = new_holes;
            self.sel_paths = new_paths;
            self.edited();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;

    fn app() -> App {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("eh3d-bg-edit-{}-{n}", std::process::id()));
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
        a.open_path(&dir.join("05_small_board.ncd"));
        a.open_path(&dir.join("05_board_outline.plt"));
        a
    }

    /// The plot shared with EH3D-PHOENIX-CNC: a square of 20 mm with a square hole of 10 mm in its middle, and one open line.
    const COMMON_PLOT: &str = "IN;SP1;PU400,400;PD1200,400,1200,1200,400,1200,400,400;PU;PU600,600;PD1000,600,1000,1000,600,1000,600,600;PU;PU0,0;PD200,0;PU;";

    #[test]
    fn the_common_plot_is_filled_as_in_the_other_programs() {
        let plot = eh3d_routepro::hpgl::parse(COMMON_PLOT);
        assert_eq!(
            plot.paths.len(),
            3,
            "without the fill the plan is the one of the file"
        );
        assert!(!fill_present(&plot, 2.0));
        let fill = fill_lines(&plot, 2.0).unwrap();
        let mm = |v: i32| f64::from(v) * eh3d_routepro::hpgl::UNIT_MM;
        let got: Vec<[f64; 3]> = fill
            .iter()
            .map(|f| [mm(f.points[0].1), mm(f.points[0].0), mm(f.points[1].0)])
            .collect();
        // a line each millimetre from 11 to 29, those from 15 to 25 stopped by the island: the cuts EH3D-PHOENIX-CNC makes of this file with a
        // tool of 2 mm and a step of 1 mm
        assert_eq!(got.len(), 30);
        assert_eq!(got[0], [11.0, 11.0, 29.0]);
        assert_eq!(got[29], [29.0, 11.0, 29.0]);
        let middle: Vec<_> = got.iter().filter(|c| c[0] == 20.0).collect();
        assert_eq!(middle, [&[20.0, 11.0, 14.0], &[20.0, 26.0, 29.0]]);
        let mut filled = eh3d_routepro::hpgl::parse(COMMON_PLOT);
        filled.paths.splice(0..0, fill);
        assert!(fill_present(&filled, 2.0));
        assert!(fill_lines(&plot, 25.0).unwrap().is_empty());
    }

    #[test]
    fn the_fill_is_switched_on_and_off_and_is_off_at_first() {
        let dir = std::env::temp_dir().join(format!("eh3d-bg-fill-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("common.plt");
        std::fs::write(&file, COMMON_PLOT).unwrap();
        let mut a = app();
        a.open_path(&file);
        let plain = a.route.base.paths.len();
        assert!(!a.fill_on);
        a.act(Act::ToggleFill);
        assert!(a.fill_on, "{:?}", a.message);
        assert!(a.route.base.paths.len() > plain);
        a.act(Act::ToggleFill);
        assert!(!a.fill_on);
        assert_eq!(a.route.base.paths.len(), plain);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_fill_switch_stays_on_after_a_turn_and_takes_every_cut_away() {
        let dir = std::env::temp_dir().join(format!("eh3d-bg-fill-turn-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("common.plt");
        std::fs::write(&file, COMMON_PLOT).unwrap();
        for quarters in [1, 2, 3] {
            let mut a = app();
            a.open_path(&file);
            let plain = a.route.base.paths.len();
            a.panel.fill_tool_mm = 2.0;
            a.act(Act::ToggleFill);
            let filled = a.route.base.paths.len();
            a.act(Act::Rotate(quarters));
            assert!(a.fill_on, "turned {quarters}");
            // an edit of the turned work keeps it too
            a.act(Act::Mirror(true));
            assert!(a.fill_on, "turned {quarters} and mirrored");
            assert_eq!(a.route.base.paths.len(), filled);
            a.act(Act::ToggleFill);
            assert!(!a.fill_on, "{:?}", a.message);
            assert_eq!(a.route.base.paths.len(), plain);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_fill_made_with_another_width_is_still_known_when_its_file_is_read_again() {
        let dir = std::env::temp_dir().join(format!("eh3d-bg-fill-again-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("common.plt");
        std::fs::write(&file, COMMON_PLOT).unwrap();
        let mut a = app();
        a.open_path(&file);
        let plain = a.route.base.paths.len();
        a.panel.fill_tool_mm = 2.0;
        a.act(Act::ToggleFill);
        let written = a.route_path.clone().unwrap();
        // another window, with the width it starts with, as when a job is taken up after a stop
        let mut b = app();
        b.open_path(&written);
        assert!(b.fill_on);
        assert_eq!(b.panel.fill_tool_mm, 2.0);
        b.act(Act::ToggleFill);
        assert_eq!(b.route.base.paths.len(), plain);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mirrored_twice_the_work_is_where_it_was() {
        let mut a = app();
        let (holes, paths) = (a.drill.scene.holes.clone(), a.route.scene.paths.clone());
        let before = a.board().unwrap();
        for left_right in [true, false] {
            a.act(Act::Mirror(left_right));
            assert_ne!(a.drill.scene.holes, holes);
            let after = a.board().unwrap();
            assert!((after.0 - before.0).abs() < 0.1 && (after.3 - before.3).abs() < 0.1);
            a.act(Act::Mirror(left_right));
            for (h, was) in a.drill.scene.holes.iter().zip(&holes) {
                assert!((h.x_mm - was.x_mm).abs() < 0.06 && (h.y_mm - was.y_mm).abs() < 0.06);
            }
            assert_eq!(a.route.scene.paths.len(), paths.len());
        }
    }

    #[test]
    fn a_box_chooses_holes_and_paths_and_delete_takes_them_out_of_the_job() {
        let mut a = app();
        let (nh, np) = (a.drill.scene.holes.len(), a.route.scene.paths.len());
        assert!(nh > 2 && np > 0);
        // a box over everything, from right to left (it touches), takes it all
        a.select_in_box((-1e4, -1e4), (1e4, 1e4), true, false);
        assert_eq!((a.sel_holes.len(), a.sel_paths.len()), (nh, np));
        // a small box takes the first hole only
        let h0 = a.drill.scene.holes[0].clone();
        a.select_in_box(
            (h0.x_mm - 0.05, h0.y_mm - 0.05),
            (h0.x_mm + 0.05, h0.y_mm + 0.05),
            false,
            false,
        );
        assert!(a.sel_holes.contains(&0) && a.sel_paths.is_empty());
        a.delete_selection();
        assert!(a.drill.scene.holes.len() < nh);
        assert_eq!(a.selection_count(), 0);
    }

    #[test]
    fn copy_and_paste_make_new_holes_further_on_and_choose_them() {
        let mut a = app();
        let nh = a.drill.scene.holes.len();
        a.select_in_box((-1e4, -1e4), (1e4, 1e4), true, false);
        a.sel_paths.clear();
        a.copy_selection();
        a.paste_clip();
        assert_eq!(a.drill.scene.holes.len(), nh * 2);
        assert_eq!(a.sel_holes.len(), nh);
        let (o, c) = (&a.drill.scene.holes[0], &a.drill.scene.holes[nh]);
        assert!((c.x_mm - o.x_mm - 5.0).abs() < 0.1 && (o.y_mm - c.y_mm - 5.0).abs() < 0.1);
        assert_eq!(o.tool, c.tool);
    }

    #[test]
    fn a_tool_removed_leaves_the_job_and_the_views() {
        let mut a = app();
        let tool = a.drill.scene.holes[0].tool;
        let with = a
            .drill
            .scene
            .holes
            .iter()
            .filter(|h| h.tool == tool)
            .count();
        let total = a.drill.scene.holes.len();
        a.remove_tool(Program::Drill, tool);
        assert_eq!(a.drill.scene.holes.len(), total - with);
        assert!(a.drill.scene.holes.iter().all(|h| h.tool != tool));
        assert!(a
            .tool_lines()
            .iter()
            .all(|l| !(l.prog == Program::Drill && l.tool == tool)));
    }

    #[test]
    fn while_the_machine_works_the_design_cannot_be_changed_and_it_can_again_when_it_stops() {
        use super::super::extra::Field;
        let mut a = app();
        let holes = a.drill.scene.holes.clone();
        let paths = a.route.scene.paths.clone();
        let rect = a.board_rect();
        a.sel_holes.insert(0);
        a.running = Some(Program::Drill);
        assert!(a.design_locked());
        a.move_selection(3.0, 3.0);
        a.shift_board(5.0, 5.0);
        a.shift_design(5.0, 5.0);
        a.rotate_work(1);
        a.act(Act::Rotate(1));
        a.act(Act::BoardSwap);
        a.adjust(Field::Columns, 1.0);
        a.adjust(Field::Rows, 1.0);
        a.act(Act::ToggleTabs);
        a.board_adjust(true, 10.0);
        a.delete_selection();
        a.cut_selection();
        a.paste_clip();
        a.undo_edit();
        a.remove_tool(Program::Drill, holes[0].tool);
        assert_eq!(a.drill.scene.holes, holes);
        assert_eq!(a.route.scene.paths, paths);
        assert_eq!(a.board_rect(), rect);
        assert_eq!(a.panel_applied, None);
        // the view is not the design: the zoom still works
        let z = a.view2d.zoom;
        a.zoom(Zone::Plan, 100.0);
        assert!(a.view2d.zoom != z);
        // stopped: the same edits work
        a.running = None;
        assert!(!a.design_locked());
        a.move_selection(3.0, 3.0);
        assert_ne!(a.drill.scene.holes, holes);
        a.adjust(Field::Columns, 1.0);
        assert!(a.panel_applied.is_some());
    }

    #[test]
    fn what_is_chosen_can_be_moved_and_every_edit_can_be_undone_and_redone() {
        let mut a = app();
        let (nh, h0) = (a.drill.scene.holes.len(), a.drill.scene.holes[0].clone());
        a.sel_holes.insert(0);
        a.move_selection(2.0, -1.0);
        assert_eq!(a.drill.scene.holes.len(), nh);
        let h = &a.drill.scene.holes[0];
        assert!((h.x_mm - h0.x_mm - 2.0).abs() < 0.05 && (h.y_mm - h0.y_mm + 1.0).abs() < 0.05);
        assert!(a.sel_holes.contains(&0), "the choice stays on what moved");
        a.delete_selection();
        assert_eq!(a.drill.scene.holes.len(), nh - 1);
        a.undo_edit();
        assert_eq!(a.drill.scene.holes.len(), nh);
        a.undo_edit();
        let h = &a.drill.scene.holes[0];
        assert!((h.x_mm - h0.x_mm).abs() < 0.05 && (h.y_mm - h0.y_mm).abs() < 0.05);
        a.redo_edit();
        a.redo_edit();
        assert_eq!(a.drill.scene.holes.len(), nh - 1);
        // nothing left to undo or redo
        a.redo_edit();
        assert_eq!(a.drill.scene.holes.len(), nh - 1);
    }

    #[test]
    fn a_panel_edits_the_board_and_every_copy_follows() {
        let mut a = app();
        let nh = a.drill.scene.holes.len();
        a.panel.columns = 2;
        a.panel.rows = 1;
        a.apply_panel();
        assert_eq!(a.drill.scene.holes.len(), nh * 2);
        // a hole of the second copy is the same hole of the file
        a.sel_holes.insert(nh);
        a.delete_selection();
        assert_eq!(a.drill.scene.holes.len(), (nh - 1) * 2);
    }

    #[test]
    fn a_job_that_starts_at_a_tool_leaves_out_the_ones_before_it() {
        let mut a = app();
        let order = a.job_tool_order(Program::Drill);
        assert!(order.len() >= 3);
        a.toggle_start_at(Program::Drill, order[2]);
        assert_eq!(a.tools_off(Program::Drill), vec![order[0], order[1]]);
        a.toggle_start_at(Program::Drill, order[2]);
        assert!(a.tools_off(Program::Drill).is_empty());
    }

    #[test]
    fn a_job_emptied_of_holes_still_loads() {
        let mut a = app();
        a.select_all();
        a.delete_selection();
        assert!(a.drill.scene.holes.is_empty() && a.route.scene.paths.is_empty());
        assert!(!a.job_drill && !a.job_route);
    }
}
