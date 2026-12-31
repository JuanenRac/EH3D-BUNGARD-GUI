// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/resume.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The job that was running when the window, the computer or the link went down: while a job runs, what it needs to go on is written to a file (see
//! [`crate::recovery`]); at the next start a window asks whether to go on from there or to leave it, and a job that ends or is stopped on purpose clears the file.

use super::extra::{wrap, PanelCfg, PanelMode};
use super::*;
use crate::recovery::Recovery;
use eh3d_drillpro::job::TabPlacement;

/// How often the file is written at the most while the job goes on (it is also written at once when the count of the work done changes).
const SAVE_EVERY: Duration = Duration::from_secs(2);

fn program_name(p: Program) -> &'static str {
    match p {
        Program::Drill => "drill",
        Program::Route => "route",
    }
}

impl App {
    /// The place of the file of the job that was running: next to the settings, and nowhere in the tests.
    pub(super) fn recovery_file() -> Option<PathBuf> {
        if cfg!(test) {
            return None;
        }
        launcher::settings_path()
            .parent()
            .map(|d| d.join("recovery.cfg"))
    }

    /// How much of the job is done: the holes drilled, or the paths of the routing that were reached to their end.
    pub(super) fn work_done(&self, p: Program) -> usize {
        let side = match p {
            Program::Drill => &self.drill,
            Program::Route => &self.route,
        };
        match p {
            Program::Drill => self.resume_skip + side.engine.done(),
            Program::Route => {
                let paths = &side.scene.paths;
                let whole = paths.iter().filter(|q| q.reached >= q.points.len()).count();
                let begun = paths
                    .iter()
                    .any(|q| q.reached > 0 && q.reached < q.points.len());
                // the head goes over a path once for each pass: one is done when the next is begun
                if begun || self.running != Some(Program::Route) {
                    whole
                } else {
                    whole.saturating_sub(1).max(self.resume_skip.min(whole))
                }
            }
        }
    }

    /// The programs of the job that wait after `p`: the queue and what is left of the loads of the rack.
    fn waiting_after(&self, p: Program) -> Vec<Program> {
        let mut all = self.job_queue.clone();
        if self.rack_active {
            all.extend(
                self.rack_pieces
                    .iter()
                    .chain(self.rack_loads.iter().flatten())
                    .map(|x| x.0),
            );
        }
        let mut out: Vec<Program> = Vec::new();
        for q in all {
            if q != p && !out.contains(&q) {
                out.push(q);
            }
        }
        out
    }

    /// Whether the count of paths done says which are done: the engine cuts in the order of the file only with one tool, one copy and no tabs.
    fn route_count_holds(&self) -> bool {
        let c = self.panel;
        let tools: std::collections::BTreeSet<u8> =
            self.route.scene.paths.iter().map(|q| q.tool).collect();
        !c.tabs_on && c.columns <= 1 && c.rows <= 1 && tools.len() <= 1
    }

    /// The fingerprint of what the work is made of: the files and the settings that decide the order of the holes and where they are.
    pub(super) fn work_fingerprint(
        &self,
        drill: Option<&PathBuf>,
        route: Option<&PathBuf>,
    ) -> String {
        let settings = self.drill.engine.settings().map_or(String::new(), |m| {
            format!(
                "{:?}|{:?}|{:?}|{:?}|{:?}",
                m.scale,
                m.offset_mm,
                m.clip_mm,
                m.unit.mm(),
                m.sorting
            )
        });
        let files: Vec<&std::path::Path> = [drill, route]
            .into_iter()
            .flatten()
            .map(|p| p.as_path())
            .collect();
        crate::recovery::fingerprint(&files, &settings)
    }

    /// What the job needs to go on from here.
    pub(super) fn recovery_now(&self, p: Program) -> Recovery {
        let side = match p {
            Program::Drill => &self.drill,
            Program::Route => &self.route,
        };
        let c = self.panel;
        let waiting = self.waiting_after(p);
        let keep_drill = (p == Program::Drill || waiting.contains(&Program::Drill))
            .then(|| self.drill_path.clone())
            .flatten();
        let keep_route = (p == Program::Route || waiting.contains(&Program::Route))
            .then(|| self.route_path.clone())
            .flatten();
        let named = |list: &[(Program, u8)]| -> Vec<(String, u8)> {
            list.iter()
                .map(|(q, t)| (program_name(*q).to_string(), *t))
                .collect()
        };
        Recovery {
            fingerprint: self.work_fingerprint(keep_drill.as_ref(), keep_route.as_ref()),
            program: match p {
                Program::Drill => "drill",
                Program::Route => "route",
            }
            .into(),
            // the file of a program that waits is kept too, to go on with it after this one
            drill: keep_drill,
            route: keep_route,
            start_at: named(&self.start_at),
            done_tools: named(&self.rack_done),
            rotation: self.rotation,
            offsets: [(Program::Drill, &self.drill), (Program::Route, &self.route)]
                .into_iter()
                .filter_map(|(q, side)| {
                    side.engine
                        .settings()
                        .map(|s| (program_name(q).to_string(), s.offset_mm.0, s.offset_mm.1))
                })
                .collect(),
            columns: c.columns,
            rows: c.rows,
            mode: match c.mode {
                PanelMode::Gap => "gap",
                PanelMode::Pitch => "pitch",
                PanelMode::Fit => "fit",
            }
            .into(),
            spacing: c.spacing,
            tabs_on: c.tabs_on,
            tab_count: c.tab_count,
            tab_width: c.tab_width,
            tab_place: match c.tab_place {
                TabPlacement::Even => "even",
                TabPlacement::Ends => "ends",
                TabPlacement::Middle => "middle",
            }
            .into(),
            done: self.work_done(p),
            total: match p {
                Program::Drill => side.scene.holes.len(),
                Program::Route => side.scene.paths.len(),
            },
            queue: waiting
                .iter()
                .map(|q| program_name(*q).to_string())
                .collect(),
            off: self
                .off_tools
                .iter()
                .map(|(q, t)| (program_name(*q).to_string(), *t))
                .collect(),
            drilled: side
                .scene
                .holes
                .iter()
                .filter(|h| h.done)
                .map(|h| (h.x_mm, h.y_mm))
                .collect(),
        }
    }

    /// Writes the file while a job runs, when the work done changed or some time has passed.
    pub(super) fn save_recovery(&mut self) {
        let (Some(path), Some(p)) = (self.recovery_path.clone(), self.running) else {
            return;
        };
        let done = self.work_done(p);
        let due = self.recovery_at.is_none_or(|t| t.elapsed() >= SAVE_EVERY);
        if done != self.recovery_done || due {
            if done != self.recovery_done || self.recovery_at.is_none() {
                match self.recovery_now(p).save(&path) {
                    Ok(()) => {
                        crate::applog::debug(
                            "recovery",
                            format!("recovery file saved: {done} done"),
                        );
                    }
                    Err(e) => {
                        crate::applog::error(
                            "recovery",
                            format!("cannot save {}: {e}", path.display()),
                        );
                        // said once for each job, not at every hole
                        if !self.recovery_failed {
                            self.message = Some(format!("{}: {e}", path.display()));
                        }
                        self.recovery_failed = true;
                    }
                }
                self.recovery_done = done;
            }
            self.recovery_at = Some(Instant::now());
        }
    }

    /// A job that ended, or that the person stopped: nothing is left to go on from.
    pub(super) fn clear_recovery(&mut self) {
        if let Some(path) = &self.recovery_path {
            Recovery::clear(path);
        }
        self.recovery_done = usize::MAX;
        self.recovery_at = None;
        self.recovery_failed = false;
        self.resume_skip = 0;
    }

    /// At the start: a job that was left in the middle is offered.
    pub(super) fn offer_resume(&mut self) {
        let Some(path) = self.recovery_path.clone() else {
            return;
        };
        match Recovery::load(&path) {
            Some(r)
                if r.panel_is_sane()
                    && r.drill
                        .as_ref()
                        .or(r.route.as_ref())
                        .is_some_and(|f| f.exists()) =>
            {
                crate::applog::info("recovery", "a job left in the middle is offered");
                self.resume = Some(r);
                self.screen = Screen::Viewer;
                self.modal = Some(Modal::Resume);
            }
            _ => Recovery::clear(&path),
        }
    }

    /// The person goes on with the job that was left: the files and the panel come back, what was drilled is marked and the job starts at the rest.
    pub(super) fn resume_job(&mut self) {
        // with the emergency stop on nothing is taken up: the question stays on the screen until the stop is released
        if self.resume.is_some() && (self.refuse_under_estop() || self.open_refused()) {
            return;
        }
        let Some(r) = self.resume.take() else { return };
        self.modal = None;
        self.screen = Screen::Viewer;
        // the board goes back to where it was, saved or not, and the work to the way it was turned
        let offsets_before =
            [&self.drill, &self.route].map(|side| side.engine.settings().map(|s| s.offset_mm));
        for (name, x, y) in &r.offsets {
            let side = if name == "route" {
                &mut self.route
            } else {
                &mut self.drill
            };
            if let Some(s) = side.engine.settings_mut() {
                s.offset_mm = (*x, *y);
            }
            side.engine.settings_changed();
        }
        // the holes done are counted in the order of the holes: with other files or other settings they are not the same holes, and the job does not go on
        if !r.fingerprint.is_empty()
            && r.fingerprint != self.work_fingerprint(r.drill.as_ref(), r.route.as_ref())
        {
            crate::applog::warn(
                "recovery",
                "the files or the settings changed: the job is not resumed",
            );
            self.message = Some(self.tr(Text::ResumeChanged).to_string());
            // the file stays: a file put back as it was can still go on
            for (side, before) in [&mut self.drill, &mut self.route]
                .into_iter()
                .zip(offsets_before)
            {
                if let (Some(s), Some(at)) = (side.engine.settings_mut(), before) {
                    s.offset_mm = at;
                }
                side.engine.settings_changed();
            }
            return;
        }
        let program = if r.program == "route" {
            Program::Route
        } else {
            Program::Drill
        };
        let named = |list: &[(String, u8)]| -> Vec<(Program, u8)> {
            list.iter()
                .map(|(q, t)| {
                    let p = if q == "route" {
                        Program::Route
                    } else {
                        Program::Drill
                    };
                    (p, *t)
                })
                .collect()
        };
        self.start_at = named(&r.start_at);
        self.rack_done = named(&r.done_tools);
        self.rotation = r.rotation;
        // a turn is about the middle of both files: both paths are known before either is read
        self.drill_path = r.drill.clone();
        self.route_path = r.route.clone();
        if let Some(f) = &r.drill {
            self.load_drill(f);
        }
        if let Some(f) = &r.route {
            self.load_route(f);
        }
        self.panel = PanelCfg {
            columns: r.columns.max(1),
            rows: r.rows.max(1),
            fill_tool_mm: self.panel.fill_tool_mm,
            spacing: r.spacing,
            mode: match r.mode.as_str() {
                "pitch" => PanelMode::Pitch,
                "fit" => PanelMode::Fit,
                _ => PanelMode::Gap,
            },
            tabs_on: r.tabs_on,
            tab_count: r.tab_count.max(1),
            tab_width: r.tab_width,
            tab_place: match r.tab_place.as_str() {
                "ends" => TabPlacement::Ends,
                "middle" => TabPlacement::Middle,
                _ => TabPlacement::Even,
            },
        };
        self.apply_panel();
        // a count that does not say which paths are done cuts them again rather than leave one out
        let done = if program == Program::Route && !self.route_count_holds() {
            0
        } else {
            r.done
        };
        let side = self.side_mut(program);
        match program {
            Program::Drill => {
                for (x, y) in &r.drilled {
                    let nearest = side
                        .scene
                        .holes
                        .iter()
                        .enumerate()
                        .filter(|(_, h)| !h.done)
                        .min_by(|a, b| {
                            let da = (a.1.x_mm - x).hypot(a.1.y_mm - y);
                            let db = (b.1.x_mm - x).hypot(b.1.y_mm - y);
                            da.total_cmp(&db)
                        })
                        .map(|(i, _)| i);
                    if let Some(i) = nearest {
                        side.scene.holes[i].done = true;
                    }
                }
            }
            Program::Route => {
                for q in side.scene.paths.iter_mut().take(done) {
                    q.reached = q.points.len();
                }
            }
        }
        // the tools that were off stay off, and the programs that were waiting their turn go on after this one
        self.off_tools = r
            .off
            .iter()
            .map(|(q, t)| {
                (
                    if q == "route" {
                        Program::Route
                    } else {
                        Program::Drill
                    },
                    *t,
                )
            })
            .collect();
        let mut programs = vec![program];
        for q in &r.queue {
            let next = if q == "route" {
                Program::Route
            } else {
                Program::Drill
            };
            if !programs.contains(&next) {
                programs.push(next);
            }
        }
        self.start_programs(programs, done);
        if done != r.done {
            self.message = Some(crate::care_text::routing_again(self.lang).to_string());
        }
    }

    /// The person leaves the job that was left.
    pub(super) fn resume_cancel(&mut self) {
        self.resume = None;
        self.modal = None;
        self.clear_recovery();
    }

    pub(super) fn paint_resume(&self, cv: &mut Cv) {
        let t = cv.t.clone();
        let (x, y) = self.modal_card(cv, self.tr(Text::ResumeTitle), 360.0);
        let Some(r) = &self.resume else { return };
        for (i, l) in wrap(self.tr(Text::ResumeBody), 62).iter().enumerate() {
            cv.text(
                x + 30.0,
                y + 100.0 + i as f32 * 26.0,
                Align2::LEFT_BOTTOM,
                l,
                18.0,
                col(t.text),
            );
        }
        let file = r.drill.as_ref().or(r.route.as_ref());
        cv.text(
            x + 30.0,
            y + 200.0,
            Align2::LEFT_BOTTOM,
            &file
                .and_then(|f| f.file_name())
                .map_or(String::new(), |n| n.to_string_lossy().to_string()),
            22.0,
            col(t.accent),
        );
        cv.text(
            x + 30.0,
            y + 236.0,
            Align2::LEFT_BOTTOM,
            &format!("{} / {}", r.done, r.total),
            22.0,
            col(t.text),
        );
        cv.chip(
            x + 30.0,
            y + 280.0,
            320.0,
            44.0,
            self.tr(Text::ResumeContinue),
            true,
            Act::ResumeContinue,
        );
        cv.chip(
            x + 370.0,
            y + 280.0,
            200.0,
            44.0,
            self.tr(Text::ResumeCancel),
            false,
            Act::ResumeCancel,
        );
    }
}
