// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/controls.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The controls that have life: the check boxes (the box fills and the mark is drawn when it is switched, and it answers to the pointer),
//! the text boxes (they take the colours of the theme and light up when they are the focus), the buttons that cannot be pressed now, and
//! the emergency button, which can be dragged to wherever the operator wants it.

use super::extra::Zone;
use super::*;
use eh3d_drillpro::protocol::sound::{Cue, SoundSetting};

/// The colours of the text boxes of egui, made from the theme: the box is the colour of the raised panels, its edge is the accent colour
/// and brightens under the pointer and in the focus, and the selected text has the accent colour behind it.
pub(crate) fn apply_visuals(ctx: &egui::Context, t: &Theme) {
    let mut v = egui::Visuals::dark();
    let (bg, text, accent) = (col(t.panel_raised), col(t.text), col(t.accent));
    v.extreme_bg_color = bg;
    v.override_text_color = Some(text);
    v.selection.bg_fill = alpha(accent, 110);
    v.selection.stroke = Stroke::new(2.0, accent);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, alpha(accent, 120));
    v.widgets.hovered.bg_stroke = Stroke::new(1.6, shade(accent, 1.15));
    v.widgets.active.bg_stroke = Stroke::new(2.0, accent);
    v.widgets.inactive.corner_radius = 8.0.into();
    v.widgets.hovered.corner_radius = 8.0.into();
    v.widgets.active.corner_radius = 8.0.into();
    v.text_cursor.stroke = Stroke::new(2.0, accent);
    ctx.set_visuals(v);
}

impl<'a> Cv<'a> {
    /// A button that cannot be pressed now: dim, flat, with no answer to the pointer.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn button_off(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, c: Color32) {
        let rect = self.rect(x, y, w, h);
        let r = if self.t.corner == Corner::Round {
            12.0 * self.u
        } else {
            0.0
        };
        self.p.rect_filled(rect, r, alpha(shade(c, 0.45), 120));
        self.p.rect_stroke(
            rect,
            r,
            Stroke::new(self.u, alpha(c, 50)),
            StrokeKind::Inside,
        );
        self.text_fit(
            x + w / 2.0,
            y + h / 2.0 + 6.0,
            Align2::CENTER_BOTTOM,
            &label.to_uppercase(),
            17.0,
            alpha(col(self.t.text), 90),
            w - 16.0,
        );
    }

    /// A check box with its label: the box fills and the mark is drawn in a moment when it is switched, it grows and glows under the pointer
    /// and sinks when it is pressed.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn checkbox(&mut self, x: f32, y: f32, w: f32, label: &str, on: bool, act: Act) {
        let row = self.rect(x, y, w, 36.0);
        let (hover, down) = self.touch(row);
        let ctx = self.p.ctx().clone();
        let id = egui::Id::unique(("checkbox", label));
        let k = ctx.animate_bool_with_time(id, on, 0.2);
        let h =
            ctx.animate_bool_with_time(egui::Id::unique(("checkbox-hover", label)), hover, 0.12);
        let accent = col(self.t.accent);
        // the row lights up under the pointer
        if h > 0.0 {
            self.p
                .rect_filled(row, 8.0 * self.u, alpha(accent, (28.0 * h) as u8));
        }
        let grow = 1.0 + 0.08 * h - if down { 0.1 } else { 0.0 };
        let (bx, by, bs) = (x + 6.0, y + 5.0, 26.0);
        let c = (bx + bs / 2.0, by + bs / 2.0);
        let half = bs / 2.0 * grow;
        let boxr = self.rect(c.0 - half, c.1 - half, half * 2.0, half * 2.0);
        let r = if self.t.corner == Corner::Square {
            0.0
        } else {
            7.0 * self.u
        };
        // the glow
        if h > 0.0 || k > 0.0 {
            self.p.rect_filled(
                boxr.expand(4.0 * self.u),
                r + 4.0 * self.u,
                alpha(accent, (50.0 * h.max(k * 0.5)) as u8),
            );
        }
        let off = col(self.t.panel_raised);
        let fill = Color32::from_rgb(
            (off.r() as f32 + (accent.r() as f32 - off.r() as f32) * k) as u8,
            (off.g() as f32 + (accent.g() as f32 - off.g() as f32) * k) as u8,
            (off.b() as f32 + (accent.b() as f32 - off.b() as f32) * k) as u8,
        );
        // a box in relief when it is on, sunk into the panel when it is off
        if k > 0.5 {
            self.raised(boxr, r, fill, hover, down);
        } else {
            self.sunk(boxr, r, fill, hover);
        }
        // the mark is drawn as it is switched: first the short stroke and then the long one
        if k > 0.0 {
            let ink = col(self.t.background.0);
            let (a, b, d) = (
                (c.0 - 8.0 * grow, c.1 + 0.5 * grow),
                (c.0 - 2.5 * grow, c.1 + 6.0 * grow),
                (c.0 + 8.5 * grow, c.1 - 6.5 * grow),
            );
            let first = (k * 2.0).min(1.0);
            let second = (k * 2.0 - 1.0).clamp(0.0, 1.0);
            let mid = (a.0 + (b.0 - a.0) * first, a.1 + (b.1 - a.1) * first);
            self.line(a, mid, 3.0, ink);
            if second > 0.0 {
                let end = (b.0 + (d.0 - b.0) * second, b.1 + (d.1 - b.1) * second);
                self.line(b, end, 3.0, ink);
            }
        }
        self.text_fit(
            x + 44.0,
            y + 25.0,
            Align2::LEFT_BOTTOM,
            label,
            16.0,
            if on || hover {
                col(self.t.text)
            } else {
                alpha(col(self.t.text), 200)
            },
            w - 52.0,
        );
        self.hits.push((row, act));
    }
}

impl App {
    /// Gives the engines the connection and the sounds of the window as they are now.
    pub(crate) fn apply_conn(&mut self) {
        self.drill.engine.set_connection(self.conn.clone());
        self.route.engine.set_connection(self.conn.clone());
        self.connection = self.conn.describe();
    }

    fn sound_mut(&mut self, cue: Cue) -> &mut SoundSetting {
        match cue {
            Cue::Finished => &mut self.conn.sound_finish,
            Cue::ToolChange => &mut self.conn.sound_tool_change,
            Cue::CheckOk => &mut self.conn.sound_check_ok,
            Cue::CheckNotOk => &mut self.conn.sound_check_bad,
        }
    }

    /// The sound chosen in its list: none, the standard tone, a file of the person's or one of the catalogue. Choosing never plays it: it is heard with the Test button.
    pub(crate) fn sound_choose(&mut self, cue: Cue, setting: SoundSetting) {
        *self.sound_mut(cue) = setting;
        self.saved = false;
        self.apply_conn();
    }

    /// The path typed for a sound: empty is the default tone.
    pub(crate) fn sound_set_path(&mut self, cue: Cue, text: &str) {
        let t = text.trim();
        let s = self.sound_mut(cue);
        if matches!(s, SoundSetting::Default | SoundSetting::File(_)) {
            *s = if t.is_empty() {
                SoundSetting::Default
            } else {
                SoundSetting::File(PathBuf::from(t))
            };
        }
        self.saved = false;
        self.apply_conn();
    }

    /// Plays a sound to hear it.
    pub(crate) fn sound_test(&self, cue: Cue) {
        let s = match cue {
            Cue::Finished => &self.conn.sound_finish,
            Cue::ToolChange => &self.conn.sound_tool_change,
            Cue::CheckOk => &self.conn.sound_check_ok,
            Cue::CheckNotOk => &self.conn.sound_check_bad,
        };
        crate::applog::info("sound", format!("test of the sound {cue:?}"));
        eh3d_drillpro::protocol::sound::play(s, cue);
    }

    /// The boxes of the paths of the sounds, over the Job tab of the settings.
    pub(super) fn sound_fields(&mut self, ctx: &egui::Context) {
        let u = self.ui_scale;
        let (x, y) = (380.0, 30.0 + 120.0);
        for (i, cue) in [
            Cue::Finished,
            Cue::ToolChange,
            Cue::CheckOk,
            Cue::CheckNotOk,
        ]
        .into_iter()
        .enumerate()
        {
            let s = match cue {
                Cue::Finished => self.conn.sound_finish.clone(),
                Cue::ToolChange => self.conn.sound_tool_change.clone(),
                Cue::CheckOk => self.conn.sound_check_ok.clone(),
                Cue::CheckNotOk => self.conn.sound_check_bad.clone(),
            };
            // the box of the path is there only while the sound is a file of the person's
            if !matches!(s, SoundSetting::File(_)) {
                continue;
            }
            let mut text = match &s {
                SoundSetting::File(p) => p.display().to_string(),
                _ => String::new(),
            };
            let before = text.clone();
            let pos = Pos2::new(
                self.ui_origin.x + (x + 60.0) * u,
                self.ui_origin.y + (y + 202.0 + 50.0 + i as f32 * 84.0) * u,
            );
            egui::Area::new(egui::Id::unique(("sound-path", i)))
                .fixed_pos(pos)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    super::look::text_box(
                        ui,
                        egui::TextEdit::singleline(&mut text)
                            .desired_width(560.0 * u)
                            .hint_text(self.tr(Text::SoundFileHint))
                            .font(FontId::proportional(16.0 * u)),
                    );
                });
            if text != before {
                self.sound_set_path(cue, &text);
            }
        }
    }

    /// The state of the buttons of the job: Start works when nothing runs or the job is paused; Pause and Stop only while it runs.
    pub(super) fn job_buttons(&self) -> (bool, bool, bool) {
        let busy = self.job_busy();
        let (start, pause) = crate::jobflow::pause_buttons(busy, self.hold());
        // a job that waits for the head can be stopped and not paused: nothing of it runs yet
        (
            start && !self.estop,
            pause && self.running.is_some(),
            busy || self.stage_wait,
        )
    }

    /// The emergency button: a red cap on a yellow plate, with a shadow and a ring that glows under the pointer and pulses when the stop is
    /// on. It is moved to where the operator wants it (the place is remembered) by the handle beside it, or with the right button on it.
    pub(super) fn paint_estop(&self, cv: &mut Cv) {
        if !self.settings.emergency && !self.estop_on_top() {
            return;
        }
        let t = cv.t.clone();
        // a place saved on a wider window is brought inside this one
        let (ex, ey) = super::extra::estop_inside(self.settings.estop_pos);
        let r = 46.0;
        let rect = cv.rect(ex - r, ey - r, r * 2.0, r * 2.0);
        let (hover, down) = cv.touch(rect);
        let centre = cv.pt(ex, ey);
        let pulse = if self.estop {
            let time = cv.p.ctx().input(|i| i.time) as f32;
            0.5 + 0.5 * (time * 6.0).sin()
        } else {
            0.0
        };
        cv.p.circle_filled(
            centre + Vec2::new(0.0, 4.0 * cv.u),
            (r + 8.0) * cv.u,
            alpha(Color32::BLACK, 110),
        );
        if hover || self.estop {
            cv.p.circle_filled(
                centre,
                (r + 14.0 + 6.0 * pulse) * cv.u,
                alpha(
                    col(t.danger),
                    (50.0 + 90.0 * pulse.max(if hover { 0.4 } else { 0.0 })) as u8,
                ),
            );
        }
        // the yellow plate and the dark ring
        cv.p.circle_filled(centre, (r + 6.0) * cv.u, Color32::from_rgb(244, 196, 36));
        cv.p.circle_stroke(
            centre,
            (r + 6.0) * cv.u,
            Stroke::new(1.5 * cv.u, Color32::from_rgb(120, 90, 0)),
        );
        cv.p.circle_filled(centre, (r - 2.0) * cv.u, Color32::from_rgb(40, 38, 34));
        // the red cap sinks when it is pressed
        let cap = if down { r - 13.0 } else { r - 8.0 };
        let red = if self.estop {
            Color32::from_rgb(120, 20, 20)
        } else if down {
            Color32::from_rgb(150, 20, 28)
        } else if hover {
            Color32::from_rgb(255, 60, 60)
        } else {
            Color32::from_rgb(220, 34, 40)
        };
        cv.p.circle_filled(
            centre + Vec2::new(0.0, if down { 2.0 } else { 0.0 } * cv.u),
            cap * cv.u,
            red,
        );
        cv.p.circle_stroke(
            centre,
            cap * cv.u,
            Stroke::new(1.2 * cv.u, alpha(Color32::WHITE, 70)),
        );
        cv.p.circle_filled(
            centre - Vec2::new(cap * 0.3, cap * 0.35) * cv.u,
            (cap * 0.28) * cv.u,
            alpha(Color32::WHITE, if down { 20 } else { 60 }),
        );
        cv.draw_icon(ex, ey + 1.0, 30.0, Icon::Alert, Color32::WHITE);
        // while the button is held to release the stop, a ring closes round it
        if let Some((since, _)) = self.estop_hold {
            let time = cv.p.ctx().input(|i| i.time);
            let done = ((time - since) as f32 / self.settings.estop_release_hold_s).clamp(0.0, 1.0);
            let ring = (r + 10.0) * cv.u;
            let points: Vec<Pos2> = (0..=48)
                .map(|k| {
                    let a = std::f32::consts::TAU * (done * k as f32 / 48.0 - 0.25);
                    centre + Vec2::new(a.cos(), a.sin()) * ring
                })
                .collect();
            cv.p.add(eframe::egui::Shape::line(
                points,
                Stroke::new(5.0 * cv.u, Color32::WHITE),
            ));
        }
        cv.zones.push((rect, Zone::Estop));
        cv.hits.push((rect, Act::Emergency));
        self.paint_estop_grip(cv, (ex, ey));
        if self.estop {
            cv.text(
                ex,
                ey - r - 16.0,
                Align2::CENTER_BOTTOM,
                self.tr(Text::EmergencyStop),
                14.0,
                col(t.danger),
            );
            // how to release it: under the button, or over its name when the button is at the foot of the window
            let below = ey + r + 32.0 <= DESIGN_H;
            cv.text(
                ex,
                if below { ey + r + 14.0 } else { ey - r - 34.0 },
                if below {
                    Align2::CENTER_TOP
                } else {
                    Align2::CENTER_BOTTOM
                },
                crate::care_text::hold_to_release(self.lang),
                13.0,
                col(t.danger),
            );
        }
    }

    /// The handle the button is moved by, only while the machine is at rest and no window or list is open: the button itself keeps one meaning, stop.
    fn paint_estop_grip(&self, cv: &mut Cv, at: (f32, f32)) {
        if !self.settings.emergency
            || self.screen != Screen::Viewer
            || self.modal.is_some()
            || self.combo.is_some()
            || self.machine_at_work()
        {
            return;
        }
        let t = cv.t.clone();
        let (gx, gy) = super::extra::estop_grip_at(at);
        let side = super::extra::ESTOP_GRIP;
        let rect = cv.rect(gx - side / 2.0, gy - side / 2.0, side, side);
        let (hover, down) = cv.touch(rect);
        cv.raised(rect, 12.0 * cv.u, col(t.panel_raised), hover, down);
        cv.draw_icon(gx, gy, 28.0, Icon::Jog, col(t.dim));
        cv.zones.push((rect, Zone::EstopGrip));
    }

    /// Whether something moves or may move, or the emergency stop is on.
    pub(super) fn machine_at_work(&self) -> bool {
        self.job_busy()
            || self.stage_wait
            || self.estop
            || self.server_job.is_some()
            || self.hand_busy()
            || self.jog_ui.live
            || self.jog_ui.jog.busy()
            || self.insp.running
    }

    /// Whether the emergency button is drawn over everything else: while the machine works or the stop is on, and over the window of the spindle by hand. A
    /// person who hid the button gets it all the same over a window or an open list, where the Stop button cannot be reached.
    pub(super) fn estop_on_top(&self) -> bool {
        if self.screen != Screen::Viewer {
            return false;
        }
        // a stop that is on keeps its button: it is the only thing that releases it
        if self.estop {
            return true;
        }
        let at_work = self.machine_at_work();
        let covered = self.modal.is_some() || self.combo.is_some();
        (at_work && (covered || self.settings.emergency))
            || (self.modal == Some(Modal::Hand) && self.settings.emergency)
    }

    /// The buttons that stop act when the main button of the mouse goes down, however long it is held and if the pointer moves: a click that is only
    /// complete on the release would stop nothing for a hand that holds or slides. Releasing a stop that is on takes the button held down (estop_hold_tick).
    pub(super) fn stop_presses(&mut self, ctx: &egui::Context) {
        let mut presses: Vec<(egui::PointerButton, Pos2)> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::PointerButton {
                        pos,
                        button,
                        pressed: true,
                        ..
                    } => Some((*button, *pos)),
                    _ => None,
                })
                .collect()
        });
        // only the first finger stands in for the mouse: any other one that lands on a stop button comes as a touch alone
        let fingers: Vec<Pos2> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Touch {
                        phase: egui::TouchPhase::Start,
                        pos,
                        ..
                    } => Some(*pos),
                    _ => None,
                })
                .collect()
        });
        let pointer = presses.len();
        for pos in fingers {
            if !presses[..pointer].iter().any(|(_, p)| *p == pos) {
                presses.push((egui::PointerButton::Primary, pos));
            }
        }
        for (n, (button, pos)) in presses.into_iter().enumerate() {
            if n < pointer {
                self.press_used = false;
            }
            if button != egui::PointerButton::Primary {
                continue;
            }
            let found = self
                .hits
                .get(self.modal_from..)
                .unwrap_or(&[])
                .iter()
                .rev()
                .find(|(r, _)| r.contains(pos))
                .map(|(r, a)| (*r, *a));
            let hit = found.map(|(_, a)| a);
            let stop = match hit {
                Some(Act::Emergency) if self.estop => {
                    // the pointer only, never a second finger: the release is one deliberate hold
                    if n < pointer {
                        let now = ctx.input(|i| i.time);
                        self.estop_hold = found.map(|(r, _)| (now, r));
                    }
                    false
                }
                Some(Act::Emergency) => true,
                Some(Act::Stop | Act::HandStop | Act::Answer(false) | Act::Jog(JogAct::Stop)) => {
                    true
                }
                _ => false,
            };
            if let (true, Some(a)) = (stop, hit) {
                self.press_used = true;
                self.act(a);
            }
        }
    }

    /// Releases a stop that is on once the main button has been held on the emergency button for the time of the settings. Letting go, leaving the
    /// button, or a window that loses the focus or is put away starts the count again.
    pub(super) fn estop_hold_tick(&mut self, ctx: &egui::Context) {
        let Some((since, rect)) = self.estop_hold else {
            return;
        };
        let (held, now) = ctx.input(|i| {
            let let_go = i.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::PointerButton {
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        ..
                    } | egui::Event::PointerGone
                )
            });
            let held = !let_go
                && i.focused
                && i.viewport().minimized != Some(true)
                && i.pointer.primary_down()
                && i.pointer.latest_pos().is_some_and(|p| rect.contains(p));
            (held, i.time)
        });
        if !held || !self.estop || self.screen != Screen::Viewer {
            self.estop_hold = None;
            return;
        }
        if now - since < f64::from(self.settings.estop_release_hold_s) {
            ctx.request_repaint_after(Duration::from_millis(16));
            return;
        }
        self.estop_hold = None;
        // the button is still down: the click it ends in must not put the stop on again
        self.press_used = true;
        self.act(Act::Emergency);
    }

    /// Whether a job may not start because the emergency stop is on; says so on the screen and in the log. Every way to start a job (the Start button, the resume of a job that was
    /// left, the answer to the summary and the next program of a queue) asks this before it moves anything, so a stop that is on holds whichever way the start comes.
    pub(crate) fn refuse_under_estop(&mut self) -> bool {
        if !self.estop {
            return false;
        }
        crate::applog::warn("safety", "a start was refused: the emergency stop is on");
        self.message = Some(self.tr(Text::EmergencyStop).to_string());
        true
    }

    /// The emergency stop: the job and the machine stop at once; the stop must be released (the button held down) before a job can start.
    pub(crate) fn emergency(&mut self) {
        crate::applog::warn(
            "safety",
            format!(
                "emergency stop button pressed; it was {}, running {:?}",
                if self.estop { "on" } else { "off" },
                self.running
            ),
        );
        self.estop_hold = None;
        if self.estop {
            self.estop = false;
            self.message = None;
            return;
        }
        self.estop = true;
        self.stop_job();
        self.hand_stop();
        // the machine moved by hand stops too, and a question that waits is dropped
        self.jog_abort();
        self.jog_ui.ask = None;
        // what the stop said about the tool left in the board stays beside the name of the stop
        let real = crate::care_text::stopped_real(self.lang);
        self.message = Some(match self.message.as_deref() {
            Some(m) if m == real => format!("{} - {real}", self.tr(Text::EmergencyStop)),
            _ => self.tr(Text::EmergencyStop).to_string(),
        });
    }
}

/// The pictures of the buttons that start, pause and stop the job and of the emergency button: drawn with shapes, so they scale with the window and take the
/// colour of the theme.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Icon {
    Play,
    Pause,
    Stop,
    /// A warning triangle with an exclamation mark, for the emergency button.
    Alert,
    Select,
    Copy,
    Paste,
    Trash,
    Rotate,
    TurnBoard,
    FitBoard,
    FitTable,
    Target,
    Enlarge,
    Back,
    Up,
    Cut,
    Undo,
    Redo,
    Next,
    Down,
    /// The buttons of the top bar: a folder, the board, a drill, a grid of copies, sliders, a plug, a net of nodes and an information sign.
    Folder,
    BoardWin,
    DrillWin,
    GridWin,
    Sliders,
    Plug,
    Nodes,
    Info,
    /// A circular arrow with an arrow pointing down inside it: the window of the updates.
    Update,
    /// A cross of four arrows: the panel that moves the machine.
    Jog,
    /// A plus sign: the window that adds by hand.
    Plus,
    /// A spindle with its bit: the window of the spindle and the tool changer.
    Spindle,
}

impl Cv<'_> {
    /// The icon centred at (`cx`, `cy`), `size` canvas units high, in colour `c`.
    pub(crate) fn draw_icon(&self, cx: f32, cy: f32, size: f32, icon: Icon, c: Color32) {
        let h = size / 2.0;
        match icon {
            Icon::Play => {
                // a triangle pointing right, its centre of weight on the centre of the button
                self.poly(
                    &[
                        (cx - h * 0.62, cy - h),
                        (cx - h * 0.62, cy + h),
                        (cx + h * 0.95, cy),
                    ],
                    c,
                    Stroke::NONE,
                );
            }
            Icon::Pause => {
                for dx in [-0.52_f32, 0.52] {
                    let x = cx + dx * h;
                    self.poly(
                        &[
                            (x - h * 0.34, cy - h),
                            (x + h * 0.34, cy - h),
                            (x + h * 0.34, cy + h),
                            (x - h * 0.34, cy + h),
                        ],
                        c,
                        Stroke::NONE,
                    );
                }
            }
            Icon::Stop => {
                let s = h * 0.92;
                self.poly(
                    &[
                        (cx - s, cy - s),
                        (cx + s, cy - s),
                        (cx + s, cy + s),
                        (cx - s, cy + s),
                    ],
                    c,
                    Stroke::NONE,
                );
            }
            Icon::Alert => {
                // the triangle, an outline, and the exclamation mark inside it
                let top = (cx, cy - h * 1.05);
                let (l, r, b) = (
                    (cx - h * 1.15, cy + h * 0.85),
                    (cx + h * 1.15, cy + h * 0.85),
                    cy + h * 0.85,
                );
                self.polyline(&[top, r, l, top], 3.0, c, false);
                self.poly(
                    &[
                        (cx - h * 0.1, cy - h * 0.42),
                        (cx + h * 0.1, cy - h * 0.42),
                        (cx + h * 0.07, cy + h * 0.28),
                        (cx - h * 0.07, cy + h * 0.28),
                    ],
                    c,
                    Stroke::NONE,
                );
                let dot = self.pt(cx, b - h * 0.32);
                self.p.circle_filled(dot, h * 0.1 * self.u, c);
            }
            other => self.draw_more_icon(cx, cy, size, other, c),
        }
    }

    /// A button with a picture in place of its label (see [`Cv::button`]); the picture sinks with the button when it is pressed.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn icon_button(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        icon: Icon,
        c: Color32,
        act: Act,
    ) {
        self.button(x, y, w, h, "", c, act);
        let (_, down) = self.touch(self.rect(x, y, w, h));
        let ink = if self.t.corner == Corner::Square {
            Color32::BLACK
        } else {
            col(self.t.background.0)
        };
        self.draw_icon(
            x + w / 2.0,
            y + h / 2.0 + if down { 3.0 } else { 0.0 },
            34.0,
            icon,
            ink,
        );
    }

    /// The same button when it does not answer: dim, with the picture dim too.
    pub(crate) fn icon_button_off(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        icon: Icon,
        c: Color32,
    ) {
        self.button_off(x, y, w, h, "", c);
        self.draw_icon(
            x + w / 2.0,
            y + h / 2.0,
            34.0,
            icon,
            alpha(col(self.t.text), 90),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;
    use std::path::{Path, PathBuf};

    fn app() -> App {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir: PathBuf =
            std::env::temp_dir().join(format!("eh3d-bg-controls-{}-{n}", std::process::id()));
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
        a.fixed_dt = Some(0.05);
        a.open_path(&dir.join("05_small_board.ncd"));
        a
    }

    /// Paints a screen of the app in a language with no window and gives back the texts that did not fit their room, even made smaller.
    fn clipped_on(a: &mut App, ctx: &egui::Context) -> Vec<String> {
        clipped_in(a, ctx, Vec2::new(design_w(), DESIGN_H))
    }

    /// The same, for a window of the given size in pixels.
    fn clipped_in(a: &mut App, ctx: &egui::Context, size: Vec2) -> Vec<String> {
        CLIPPED.with(|c| c.borrow_mut().clear());
        let rect = Rect::from_min_size(Pos2::ZERO, size);
        let input = egui::RawInput {
            screen_rect: Some(rect),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let p = ui.ctx().layer_painter(egui::LayerId::background());
            a.paint(&p, rect);
        });
        out.textures_delta.clear();
        CLIPPED.with(|c| std::mem::take(&mut *c.borrow_mut()))
    }

    #[test]
    fn the_work_area_widens_on_a_wide_window_and_still_fits_a_small_one() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.animate = false;
        a.screen = Screen::Viewer;
        // (window, the board is wider than 1600 or not)
        for (w, h, wide) in [
            (1920.0, 1080.0, false),
            (1920.0, 1040.0, true),
            (2560.0, 1080.0, true),
            (1366.0, 768.0, false),
            (1024.0, 600.0, false),
            (900.0, 560.0, false),
            (1100.0, 900.0, false),
        ] {
            for _ in 0..2 {
                let clipped = clipped_in(&mut a, &ctx, Vec2::new(w, h));
                assert!(clipped.is_empty(), "{w}x{h}: {clipped:?}");
            }
            let bw = design_w();
            assert!(
                (1600.0 - 1e-3..=crate::panes::BOARD_W_MAX).contains(&bw),
                "{w}x{h}"
            );
            assert_eq!(bw > 1601.0, wide, "{w}x{h}: {bw}");
            // the board always fits the window: nothing is drawn past its edge
            let u = (w / bw).min(h / DESIGN_H);
            assert!(bw * u <= w + 1e-3 && DESIGN_H * u <= h + 1e-3);
            // the three panes share the board exactly, none under its least width, and the cards do not overlap
            let (l, m, r) = crate::panes::split(a.panes.0, a.panes.1);
            assert!((l + m + r + crate::panes::FRAME - bw).abs() < 1e-3);
            assert!(
                l >= crate::panes::MIN[0] && m >= crate::panes::MIN[1] && r >= crate::panes::MIN[2]
            );
            let (bl, br) = crate::panes::bars(a.panes.0, a.panes.1);
            assert!(bl < br && br < bw - 20.0 - r + 16.0);
            // every control is inside the board (the hits are in pixels of the window: they are taken back to the units of the board)
            let ox = (w - bw * u) / 2.0;
            for (rect, _) in &a.hits {
                let (x0, x1) = ((rect.min.x - ox) / u, (rect.max.x - ox) / u);
                assert!(x1 <= bw + 1.0 && x0 >= -1.0, "{w}x{h}: {rect:?}");
            }
        }
        crate::panes::set_board_width(crate::panes::BOARD_W);
    }

    #[test]
    fn the_buttons_of_the_top_bar_come_in_groups_apart_and_clear_of_the_theme_and_language() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.animate = false;
        a.screen = Screen::Viewer;
        clipped_on(&mut a, &ctx);
        clipped_on(&mut a, &ctx);
        let mut bar: Vec<(f32, f32, extra::Modal)> = a
            .hits
            .iter()
            .filter(|(r, _)| r.min.y < 64.0)
            .filter_map(|(r, act)| match act {
                Act::Show(m) => Some((r.min.x, r.max.x, *m)),
                _ => None,
            })
            .collect();
        bar.sort_by(|x, y| x.0.total_cmp(&y.0));
        let order: Vec<extra::Modal> = bar.iter().map(|b| b.2).collect();
        use extra::Modal::*;
        assert_eq!(
            order,
            [Open, Board, Tools, Panel, Settings, Connection, Fleet, About]
        );
        for w in bar.windows(2) {
            assert!(w[1].0 - w[0].1 >= 3.0, "{:?} touches {:?}", w[0], w[1]);
        }
        // the theme and the language are at the right: nothing of the bar goes over them, in any language and theme
        for lang in [Lang::En, Lang::De, Lang::Fr, Lang::Pt, Lang::Ja] {
            for id in ThemeId::ALL {
                a.set_lang(lang);
                a.set_theme(id);
                clipped_on(&mut a, &ctx);
                clipped_on(&mut a, &ctx);
                let end = a
                    .hits
                    .iter()
                    .filter(|(r, act)| r.min.y < 64.0 && matches!(act, Act::Show(_)))
                    .map(|(r, _)| r.max.x)
                    .fold(0.0_f32, f32::max);
                let labels = a
                    .hits
                    .iter()
                    .filter(|(_, act)| matches!(act, Act::NextTheme | Act::NextLang))
                    .map(|(r, _)| r.min.x)
                    .fold(f32::MAX, f32::min);
                assert!(
                    end < labels,
                    "{lang:?} {id:?}: the bar ends at {end}, the labels start at {labels}"
                );
            }
        }
        let launcher = {
            a.screen = Screen::Launcher;
            clipped_on(&mut a, &ctx);
            clipped_on(&mut a, &ctx);
            a.hits
                .iter()
                .filter(|(r, _)| r.min.y < 64.0)
                .filter(|(_, act)| matches!(act, Act::Show(_)))
                .count()
        };
        assert_eq!(
            launcher, 1,
            "the launcher has the button of the program only (about)"
        );
        // the update button lives inside the About window, not in the bar
        a.screen = Screen::Viewer;
        a.show_modal(extra::Modal::About);
        clipped_on(&mut a, &ctx);
        clipped_on(&mut a, &ctx);
        let (cx, cy, cw, _) = a.modal_card.expect("the About window has a card");
        let inside = a
            .hits
            .iter()
            .filter(|(r, act)| {
                matches!(act, Act::Show(extra::Modal::Update))
                    && r.min.y > a.ui_origin.y + cy * a.ui_scale
                    && r.min.x > a.ui_origin.x + cx * a.ui_scale
                    && r.max.x < a.ui_origin.x + (cx + cw) * a.ui_scale
            })
            .count();
        assert_eq!(inside, 1, "About has one button that opens the updates");
    }

    #[test]
    fn no_text_of_a_button_a_switch_or_a_list_is_cut_in_any_language() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.animate = false;
        // the tool changer: the window of the rack with the tools of the job in its slots
        a.settings.model = "CCD/2 ATC".to_string();
        a.rack_show = a.rack_plan(&[Program::Drill, Program::Route]).remove(0);
        a.rack_no = (2, 3);
        a.select_mode = true;
        let mut found: Vec<String> = Vec::new();
        for lang in Lang::ALL {
            a.set_lang(lang);
            let mut screens: Vec<(String, Option<extra::Modal>, Screen)> = vec![
                ("launcher".into(), None, Screen::Launcher),
                ("viewer".into(), None, Screen::Viewer),
            ];
            for m in [
                extra::Modal::About,
                extra::Modal::Update,
                extra::Modal::Open,
                extra::Modal::Panel,
                extra::Modal::Settings,
                extra::Modal::Connection,
                extra::Modal::Board,
                extra::Modal::Tools,
                extra::Modal::Catalogue,
                extra::Modal::Head,
                extra::Modal::Inspect,
                extra::Modal::InspectTune,
                extra::Modal::Rack,
                extra::Modal::Bar,
                extra::Modal::Add,
                extra::Modal::Hand,
            ] {
                screens.push((format!("{m:?}"), Some(m), Screen::Viewer));
            }
            for (_name, modal, screen) in screens {
                a.screen = screen;
                a.modal = None;
                if let Some(m) = modal {
                    a.show_modal(m);
                }
                // two frames: the first one draws what the second one needs to be settled
                clipped_on(&mut a, &ctx);
                for t in clipped_on(&mut a, &ctx) {
                    found.push(format!("{}: {t}", lang.code()));
                }
            }
            // the notices in red of the foot of the screen (the zone under the blocks of the viewer, the strip of the other screens), the longest ones joined as the job does
            a.modal = None;
            let notices = [
                a.tr(Text::JobOutsideTable).to_string(),
                a.tr(Text::JobNothingOn).to_string(),
                crate::jog_text::waiting_origin(a.lang).to_string(),
                crate::jog_text::open_refused(a.lang).to_string(),
                crate::jog_text::rack_left(a.lang).to_string(),
                crate::jog_text::check_running(a.lang).to_string(),
                a.tr(Text::JobFinishedRemove).to_string(),
                a.tr(Text::ClassicMissing).to_string(),
                a.tr(Text::StageDoneTitle).to_string(),
                format!(
                    "{}: {}",
                    a.tr(Text::BoardTooBig),
                    a.tr(Text::JobOutsideTable)
                ),
                format!("{}: {}", a.tr(Text::RackOutside), a.tr(Text::LblNoRack)),
                format!("x.ncd: {}", a.tr(Text::NotAnOutline)),
            ];
            for screen in [Screen::Viewer, Screen::Launcher] {
                a.screen = screen;
                for n in &notices {
                    a.message = Some(n.clone());
                    clipped_on(&mut a, &ctx);
                    for t in clipped_on(&mut a, &ctx) {
                        found.push(format!("{}: {t}", lang.code()));
                    }
                }
            }
            a.message = None;
        }
        found.sort();
        found.dedup();
        assert!(
            found.is_empty(),
            "{} texts are cut:\n{}",
            found.len(),
            found.join("\n")
        );
    }

    #[test]
    fn the_board_window_paints_the_sheets_without_copper_in_any_language() {
        use super::super::board::BoardPick;
        use super::super::combo::ComboId;
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.animate = false;
        a.screen = Screen::Viewer;
        // one of each kind of sheet without copper (empty copper list, no formats) and, between them, a laminate with copper
        let picks: Vec<usize> = crate::boards::materials()
            .iter()
            .enumerate()
            .filter(|(_, m)| m.sides == crate::boards::Sides::NoCopper)
            .map(|(i, _)| i)
            .collect();
        assert!(picks.len() >= 15);
        let copper = a.board.material;
        let mut found: Vec<String> = Vec::new();
        for lang in Lang::ALL {
            a.set_lang(lang);
            for &i in &picks {
                a.board = a.board.with_material(i);
                assert!(a.board.has_no_copper() && a.board.copper_um == 0.0);
                a.show_modal(extra::Modal::Board);
                clipped_on(&mut a, &ctx);
                for t in clipped_on(&mut a, &ctx) {
                    found.push(format!("{}: {t}", lang.code()));
                }
                // the lists of the window do not break with an empty copper or an empty size
                for id in [ComboId::Thickness, ComboId::BoardSize] {
                    let items = a.combo_items(id);
                    assert!(!items.is_empty());
                    assert!(a.combo_current(id) < items.len());
                }
                assert!(a.board.material().copper_um.is_empty());
                // the sides and the copper cannot be picked on a sheet without copper
                let before = a.board;
                a.board_pick(BoardPick::Layers(1));
                a.board_pick(BoardPick::Copper(0));
                assert_eq!(a.board.copper_um, before.copper_um);
                a.modal = None;
            }
            a.board = a.board.with_material(copper);
        }
        found.sort();
        found.dedup();
        assert!(
            found.is_empty(),
            "{} texts are cut:\n{}",
            found.len(),
            found.join("\n")
        );
    }

    #[test]
    fn the_open_window_paints_with_the_preview_on_and_off() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.animate = false;
        a.screen = Screen::Viewer;
        a.last_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("testdata");
        for on in [true, false, true] {
            a.settings.open_preview = on;
            a.show_modal(extra::Modal::Open);
            let i = a
                .browser
                .as_ref()
                .unwrap()
                .entries
                .iter()
                .position(|e| e.name == "05_small_board.ncd")
                .unwrap();
            a.browse(i);
            assert_eq!(a.browser.as_ref().unwrap().preview.is_some(), on);
            clipped_on(&mut a, &ctx);
            clipped_on(&mut a, &ctx);
            assert!(a.modal_card.is_some());
        }
    }

    #[test]
    fn every_theme_paints_the_relief_the_choice_and_the_icons() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.animate = false;
        a.screen = Screen::Viewer;
        // the slots of a tool changer, as its machine file has them
        a.settings.model = "CCD/2 ATC".to_string();
        if let Some(s) = a.drill.engine.settings_mut() {
            s.auto_change = true;
            s.atc = (0..=15)
                .map(|i| eh3d_bungard_formats::config::AtcSlot {
                    index: i,
                    x_mm: 330.0 + 5.0 * i as f64,
                    y_mm: 20.0 + 18.0 * i as f64,
                    z_mm: 30.0,
                })
                .collect();
        }
        for id in ThemeId::ALL {
            a.set_theme(id);
            a.select_mode = true;
            a.select_in_box((-1e4, -1e4), (1e4, 1e4), true, false);
            let _ = clipped_on(&mut a, &ctx);
            let _ = clipped_on(&mut a, &ctx);
            for m in [
                extra::Modal::Open,
                extra::Modal::Settings,
                extra::Modal::Board,
                extra::Modal::Tools,
                extra::Modal::Bar,
            ] {
                a.show_modal(m);
                let _ = clipped_on(&mut a, &ctx);
                let _ = clipped_on(&mut a, &ctx);
                assert!(a.modal_card.is_some(), "{id:?} {m:?}");
            }
            a.modal = None;
        }
    }

    #[test]
    fn the_connection_window_draws_the_two_buttons_of_the_whole_file_inside_its_card_in_every_language(
    ) {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.animate = false;
        a.screen = Screen::Viewer;
        for lang in Lang::ALL {
            a.lang = lang;
            a.show_modal(Modal::Connection);
            // the longest thing the buttons say, in the language of the window
            a.machine_note = Some((true, crate::machinefile_text::brought_back(lang, 123)));
            clipped_on(&mut a, &ctx);
            let clipped = clipped_on(&mut a, &ctx);
            let (_, cy, _, ch) = a.modal_card.expect("the card");
            for (name, act) in [
                ("copy", Act::MachineCopy),
                ("back", Act::MachineBack),
                ("all copy", Act::AllCopy),
                ("all back", Act::AllBack),
            ] {
                let hit = a
                    .hits
                    .iter()
                    .find(|(_, h)| std::mem::discriminant(h) == std::mem::discriminant(&act))
                    .unwrap_or_else(|| panic!("{lang:?}: no button {name}"));
                let s = a.ui_scale;
                let bottom = (cy + ch) * s + a.ui_origin.y;
                assert!(
                    hit.0.max.y <= bottom,
                    "{lang:?} {name}: {:?} under {bottom}",
                    hit.0
                );
            }
            for said in [
                crate::machinefile_text::copy_button(lang),
                crate::machinefile_text::back_button(lang),
                crate::machinefile_text::all_copy_button(lang),
                crate::machinefile_text::all_back_button(lang),
            ] {
                assert!(
                    !clipped.iter().any(|c| c.contains(said)),
                    "{lang:?}: {said} does not fit its button ({clipped:?})"
                );
            }
        }
        a.modal = None;
    }

    #[test]
    fn every_window_has_a_top_to_move_it_and_an_x_in_its_corner_to_close_it() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.animate = false;
        for m in [
            extra::Modal::About,
            extra::Modal::Update,
            extra::Modal::Open,
            extra::Modal::Panel,
            extra::Modal::Settings,
            extra::Modal::Connection,
            extra::Modal::Board,
            extra::Modal::Tools,
            extra::Modal::Catalogue,
            extra::Modal::Head,
            extra::Modal::Inspect,
            extra::Modal::InspectTune,
            extra::Modal::Bar,
            extra::Modal::DrillFormat,
            extra::Modal::Add,
            extra::Modal::Hand,
            extra::Modal::LeaveJob,
        ] {
            a.screen = Screen::Viewer;
            a.show_modal(m);
            clipped_on(&mut a, &ctx);
            clipped_on(&mut a, &ctx);
            let (x, y, w, _) = a.modal_card.unwrap_or_else(|| panic!("{m:?} has no card"));
            let drag = a
                .modal_drag
                .unwrap_or_else(|| panic!("{m:?} has no top to drag"));
            let s = a.ui_scale;
            let o = a.ui_origin;
            // the strip of the top is over the title and ends before the X
            assert!(
                (drag.min.x - (o.x + x * s)).abs() < 1.0
                    && (drag.min.y - (o.y + y * s)).abs() < 1.0,
                "{m:?}"
            );
            assert!(drag.max.x < o.x + (x + w) * s - 40.0 * s, "{m:?}");
            // the X is a button of the corner that closes the window
            let corner = Pos2::new(o.x + (x + w - 32.0) * s, o.y + (y + 28.0) * s);
            let close = a
                .hits
                .iter()
                .rev()
                .find(|(r, _)| r.contains(corner))
                .map(|(_, act)| *act);
            assert!(matches!(close, Some(Act::CloseModal)), "{m:?}: {close:?}");
            // dragged, the window is somewhere else and its X goes with it
            a.drag(Zone::ModalMove, (120.0, 60.0), false);
            clipped_on(&mut a, &ctx);
            let moved = Pos2::new(
                o.x + (x + w - 32.0 + 120.0) * s,
                o.y + (y + 28.0 + 60.0) * s,
            );
            let close = a
                .hits
                .iter()
                .rev()
                .find(|(r, _)| r.contains(moved))
                .map(|(_, act)| *act);
            assert!(
                matches!(close, Some(Act::CloseModal)),
                "{m:?} moved: {close:?}"
            );
            a.act(Act::CloseModal);
            assert!(a.modal.is_none());
        }
    }

    #[test]
    fn the_warning_of_a_catalogue_bit_and_the_notes_of_the_material_fit_in_every_language() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.animate = false;
        a.board = a
            .board
            .with_material(board_of(crate::boards::Core::Ceramic));
        let mut short = *a
            .cat_bits()
            .iter()
            .find(|b| b.kind.is_drill() && b.diameter_mm <= 1.0)
            .expect("a drill");
        short.flute_mm = 1.0;
        let tool = a.used_tools(Program::Drill)[0].name.unwrap();
        a.tool_bits.push((Program::Drill, tool, short));
        let mut found: Vec<String> = Vec::new();
        for lang in Lang::ALL {
            a.set_lang(lang);
            a.screen = Screen::Viewer;
            a.modal = None;
            a.show_modal(extra::Modal::Tools);
            clipped_on(&mut a, &ctx);
            for t in clipped_on(&mut a, &ctx) {
                found.push(format!("{}: {t}", lang.code()));
            }
        }
        found.sort();
        found.dedup();
        assert!(
            found.is_empty(),
            "texts cut:
{}",
            found.join(
                "
"
            )
        );
    }

    /// The string literals of the code that paints the interface (what is before the tests of each file) that look like words of the interface.
    fn words_in_literals(src: &str) -> Vec<String> {
        let code = src.split("\n#[cfg(test)]").next().unwrap_or(src);
        let mut found = Vec::new();
        let mut in_log_call = false;
        for line in code.lines() {
            let t = line.trim_start();
            // the literals of a call to the log are not for the screen, on the line of the call or on the ones that follow until it ends
            let after_log_call = in_log_call;
            if t.contains("applog::") {
                in_log_call = !t.trim_end().ends_with(';');
            } else if in_log_call && t.trim_end().ends_with(';') {
                in_log_call = false;
            }
            // messages of errors, of the log and of the checks are not for the screen
            if t.starts_with("//")
                || after_log_call
                || [
                    "expect(",
                    "assert",
                    "panic!",
                    "Err(",
                    "eprintln!",
                    "println!",
                    "write!",
                    "unreachable!",
                    "debug_assert",
                    "env!(",
                    "include_str!",
                    "tracing::",
                    "applog::",
                    "log::",
                ]
                .iter()
                .any(|k| t.contains(k))
            {
                continue;
            }
            let chars: Vec<char> = line.chars().collect();
            let mut i = 0;
            while i < chars.len() {
                if chars[i] == '"' {
                    let mut lit = String::new();
                    i += 1;
                    while i < chars.len() && chars[i] != '"' {
                        if chars[i] == '\\' {
                            i += 1;
                        }
                        if i < chars.len() {
                            lit.push(chars[i]);
                        }
                        i += 1;
                    }
                    let words: Vec<&str> = lit
                        .split(|c: char| !c.is_ascii_alphabetic())
                        .filter(|w| w.len() >= 2)
                        .collect();
                    let sentence = words.len() >= 2 && lit.contains(' ') && !lit.contains('{');
                    let shouting = lit.len() >= 3
                        && lit.chars().all(|c| c.is_ascii_uppercase() || c == ' ')
                        && !["MTC", "ATC", "CCD", "DTD", "DCF", "RTD", "RCF"]
                            .contains(&lit.as_str());
                    if sentence || shouting {
                        found.push(lit);
                    }
                }
                i += 1;
            }
        }
        found
    }

    #[test]
    fn no_word_of_the_interface_is_written_in_the_painting_code() {
        // the brand names and the units are the same in every language; everything else goes through the texts of eh3d-view
        let ok = ["MTC + ATC", "Z mm/min", "USERPROFILE", "HOME"];
        let files = [
            ("gui.rs", include_str!("../gui.rs")),
            ("board.rs", include_str!("board.rs")),
            ("catalogue.rs", include_str!("catalogue.rs")),
            ("combo.rs", include_str!("combo.rs")),
            ("controls.rs", include_str!("controls.rs")),
            ("extra.rs", include_str!("extra.rs")),
            ("fleet.rs", include_str!("fleet.rs")),
            ("head.rs", include_str!("head.rs")),
            ("inspect.rs", include_str!("inspect.rs")),
            ("levelling.rs", include_str!("levelling.rs")),
            ("logpane.rs", include_str!("logpane.rs")),
            ("machine3d.rs", include_str!("machine3d.rs")),
            ("numedit.rs", include_str!("numedit.rs")),
            ("opener.rs", include_str!("opener.rs")),
            ("reportpane.rs", include_str!("reportpane.rs")),
            ("resume.rs", include_str!("resume.rs")),
            ("view2d.rs", include_str!("view2d.rs")),
            ("jogpanel.rs", include_str!("jogpanel.rs")),
        ];
        let mut bad = Vec::new();
        for (name, src) in files {
            for lit in words_in_literals(src) {
                if !ok.contains(&lit.as_str()) {
                    bad.push(format!("{name}: \"{lit}\""));
                }
            }
        }
        assert!(
            bad.is_empty(),
            "words of the interface outside the texts:\n{}",
            bad.join("\n")
        );
    }

    #[test]
    fn a_bit_of_the_catalogue_goes_to_the_tool_with_the_numbers_the_spindle_can_give() {
        use crate::spindle::{Fit, SpindleId};
        let mut a = app();
        a.settings.spindle = SpindleId::Vfd;
        let bits = a.cat_bits();
        let (i, b) = bits
            .iter()
            .enumerate()
            .find(|(_, b)| {
                b.kind.is_drill()
                    && matches!(a.settings.current_spindle().fit(b), Fit::Adjusted { .. })
            })
            .expect("a drill that the VFD spindle takes with other numbers");
        let Fit::Adjusted { bit, .. } = a.settings.current_spindle().fit(b) else {
            unreachable!()
        };
        a.act(Act::ToolFromCat(Program::Drill, 0));
        assert_eq!(a.modal, Some(Modal::Catalogue));
        a.act(Act::CatSelect(i));
        a.act(Act::CatUse);
        assert_eq!(a.modal, Some(Modal::Tools));
        let row = &a.used_tools(Program::Drill)[0];
        let rpm: u32 = row.cells[2].trim().parse().unwrap();
        assert_eq!(rpm, bit.rpm);
        assert!(rpm <= 24_000);
        // a router does not go to a drill tool, and the catalogue forgets the target when opened alone
        a.act(Act::Show(Modal::Catalogue));
        assert!(a.cat_target.is_none());
    }

    fn board_of(core: crate::boards::Core) -> usize {
        crate::boards::materials()
            .iter()
            .position(|m| m.core == core)
            .expect("a material of the core")
    }

    #[test]
    fn a_bit_of_the_catalogue_takes_the_factors_of_the_material_of_the_board_to_the_tool() {
        use crate::boards::Core;
        use crate::spindle::SpindleId;
        let mut a = app();
        a.settings.spindle = SpindleId::Original;
        a.board = a.board.with_material(board_of(Core::Ptfe));
        let bits = a.cat_bits();
        let (i, b) = bits
            .iter()
            .enumerate()
            .find(|(_, b)| b.kind.is_drill() && b.rpm <= 60_000 && b.diameter_mm <= 1.0)
            .map(|(i, b)| (i, *b))
            .expect("a small drill");
        a.act(Act::ToolFromCat(Program::Drill, 0));
        a.act(Act::CatSelect(i));
        a.act(Act::CatUse);
        let row = &a.used_tools(Program::Drill)[0];
        let rpm: u32 = row.cells[2].trim().parse().unwrap();
        let feed: u32 = row.cells[1].trim().parse().unwrap();
        // PTFE wants 0.8 of the turns and of the feed
        assert!(
            (rpm as f64 - b.rpm as f64 * 0.8).abs() <= 500.0,
            "{rpm} {b:?}"
        );
        assert!(
            (feed as f64 - b.plunge_mm_min as f64 * 0.8).abs() <= 10.0,
            "{feed}"
        );
        assert!(rpm < b.rpm && feed < b.plunge_mm_min);
        // and the bit is remembered for the tool, to warn when it is not suitable
        let tool = row.name.unwrap();
        assert!(a
            .tool_bits
            .iter()
            .any(|(p, n, x)| *p == Program::Drill && *n == tool && *x == b));
    }

    #[test]
    fn a_router_of_the_catalogue_keeps_the_depth_of_the_tool_and_gets_its_passes_from_its_bite() {
        use crate::boards::Core;
        let mut a = app_with_both();
        a.board = a.board.with_material(board_of(Core::Fr4));
        a.board.thickness_mm = 1.6;
        let bits = a.cat_bits();
        let (i, b) = bits
            .iter()
            .enumerate()
            .find(|(_, b)| !b.kind.is_drill() && b.pass_mm > 0.0 && b.pass_mm < 1.0)
            .map(|(i, b)| (i, *b))
            .expect("a router with a small bite");
        a.tool_set(Program::Route, 0, 0, 1.9);
        a.act(Act::ToolFromCat(Program::Route, 0));
        a.act(Act::CatSelect(i));
        a.act(Act::CatUse);
        let row = &a.used_tools(Program::Route)[0];
        let depth: f64 = row.cells[0].trim().parse().unwrap();
        let passes: u32 = row.cells[1].trim().parse().unwrap();
        // the depth written stays as it was, and the passes cover it with the bite of the bit
        assert!((depth - 1.9).abs() < 1e-9, "{depth}");
        assert_eq!(passes, (depth / b.pass_mm).ceil() as u32, "{depth} {b:?}");
        assert!(passes as f64 * b.pass_mm >= depth - 1e-6);
    }

    #[test]
    fn a_tool_whose_catalogue_bit_does_not_suit_the_board_is_marked_and_the_default_clears_it() {
        let mut a = app();
        a.board.thickness_mm = 1.6;
        let mut short = *a
            .cat_bits()
            .iter()
            .find(|b| b.kind.is_drill() && b.diameter_mm <= 1.0)
            .expect("a drill");
        short.flute_mm = 1.0;
        let tool = a.used_tools(Program::Drill)[0].name.unwrap();
        assert!(!a.tool_bit_unsuitable(Program::Drill, tool));
        a.tool_bits.push((Program::Drill, tool, short));
        assert!(
            a.tool_bit_unsuitable(Program::Drill, tool),
            "the flute is shorter than the board"
        );
        // a longer cutting part is suitable on the same board, and a thin board is enough for the short one
        a.tool_bits[0].2.flute_mm = 6.0;
        assert!(!a.tool_bit_unsuitable(Program::Drill, tool));
        a.tool_bits[0].2.flute_mm = 1.0;
        a.board.thickness_mm = 0.4;
        assert!(!a.tool_bit_unsuitable(Program::Drill, tool));
        a.board.thickness_mm = 1.6;
        a.act(Act::ToolDefault(Program::Drill, 0));
        assert!(!a.tool_bit_unsuitable(Program::Drill, tool));
        assert!(a.tool_bits.is_empty());
    }

    #[test]
    fn a_bit_that_the_spindle_cannot_work_with_does_not_go_to_the_tool() {
        use crate::spindle::{Fit, SpindleId};
        let mut a = app();
        a.settings.spindle = SpindleId::Original;
        let bits = a.cat_bits();
        let Some((i, _)) = bits.iter().enumerate().find(|(_, b)| {
            matches!(a.settings.current_spindle().fit(b), Fit::Incompatible(_)) && b.kind.is_drill()
        }) else {
            return;
        };
        let before = a.used_tools(Program::Drill)[0].cells.clone();
        a.act(Act::ToolFromCat(Program::Drill, 0));
        a.act(Act::CatSelect(i));
        a.act(Act::CatUse);
        assert_eq!(a.modal, Some(Modal::Catalogue));
        assert_eq!(a.used_tools(Program::Drill)[0].cells, before);
    }

    #[test]
    fn the_spindle_of_the_machine_is_chosen_and_kept() {
        use crate::spindle::SpindleId;
        let mut a = app();
        a.act(Act::SetSpindle(SpindleId::Vfd));
        assert_eq!(a.settings.current_spindle().max_rpm, 24_000);
        a.act(Act::CatSpindle(1));
        assert_eq!(a.settings.spindle, SpindleId::Original);
        a.act(Act::CatSpindle(-1));
        assert_eq!(a.settings.spindle, SpindleId::Vfd);
    }

    #[test]
    fn the_machine_of_the_3d_view_does_not_follow_the_board_and_starts_before_it_works() {
        use super::super::machine3d::Phase;
        let mut a = app();
        let rest = a.head3d().unwrap();
        assert_eq!(a.m3d.phase(), Phase::Parked);
        // moving the design in the plan view never moves the machine, with a board or without it
        a.shift_design(25.0, 17.0);
        a.shift_design(-10.0, -5.0);
        assert_eq!(a.head3d().unwrap(), rest);
        // the job: the machine powers up, goes home and travels to the first point while the work waits
        a.auto_ok = true;
        a.act(Act::Start);
        assert_eq!(a.m3d.phase(), Phase::Startup);
        let done = |a: &App| a.drill.scene.holes.iter().filter(|h| h.done).count();
        for _ in 0..40 {
            a.tick();
        }
        assert_ne!(
            a.m3d.phase(),
            Phase::Working,
            "two seconds is not enough to start and travel"
        );
        assert_eq!(done(&a), 0, "no hole is drilled while the machine travels");
        for _ in 0..4000 {
            a.tick();
            if a.m3d.phase() == Phase::Working {
                break;
            }
        }
        assert_eq!(a.m3d.phase(), Phase::Working);
        // from then on the head is where the steps of the plan say (the reference runs first, then the trip to the first hole)
        let mut moved = false;
        for _ in 0..400_000 {
            a.tick();
            if a.head3d().unwrap() != rest {
                moved = true;
                break;
            }
        }
        assert!(moved, "the head left home along the plan");
        a.tick();
        let at = a.drill.engine.head_mm().expect("the job follows the steps");
        assert_eq!(a.head3d().unwrap(), (at.0, at.1));
        // moving the board in the plan view while the job runs does not make the machine jump either (its position is the job's)
        // and a stop sends the head home
        a.act(Act::Stop);
        assert_eq!(a.m3d.phase(), Phase::Returning);
        for _ in 0..4000 {
            a.tick();
        }
        assert_eq!((a.m3d.phase(), a.head3d().unwrap()), (Phase::Parked, rest));
    }

    #[test]
    fn start_goes_out_while_the_job_runs_and_comes_back_with_pause_or_stop() {
        let mut a = app();
        assert_eq!(a.job_buttons(), (true, false, false));
        a.auto_ok = true;
        a.act(Act::Start);
        assert_eq!(a.job_buttons(), (false, true, true));
        // the pause is asked and holds at the end of a hole; until then Pause takes it back
        a.act(Act::Pause);
        assert_eq!(a.job_buttons(), (false, true, true));
        a.fixed_dt = Some(0.2);
        for _ in 0..4000 {
            a.tick();
            if a.job_buttons().0 {
                break;
            }
        }
        assert_eq!(a.job_buttons(), (true, false, true));
        // Start while it is paused goes on
        a.act(Act::Start);
        assert_eq!(a.job_buttons(), (false, true, true));
        a.act(Act::Stop);
        assert_eq!(a.job_buttons(), (true, false, false));
    }

    #[test]
    fn the_emergency_stop_stops_the_job_and_blocks_the_start_until_it_is_released() {
        let mut a = app();
        a.auto_ok = true;
        a.act(Act::Start);
        assert!(a.running.is_some());
        a.act(Act::Emergency);
        assert!(a.running.is_none() && a.estop);
        assert!(!a.job_buttons().0);
        a.act(Act::Start);
        assert!(
            a.running.is_none(),
            "a job started with the emergency stop on"
        );
        a.act(Act::Emergency);
        assert!(!a.estop);
        a.act(Act::Start);
        assert!(a.running.is_some());
    }

    #[test]
    fn the_outline_of_a_gerber_board_opens_as_a_routing_job_and_a_layer_of_copper_does_not() {
        let mut a = app();
        let dir = std::env::temp_dir().join(format!("bungard-gerber-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let outline = "%FSLAX24Y24*%\n%MOMM*%\nG01*\nX0Y0D02*\nX500000Y0D01*\nX500000Y300000D01*\nX0Y300000D01*\nX0Y0D01*\nM02*\n";
        std::fs::write(dir.join("board.gko"), outline).unwrap();
        std::fs::write(dir.join("copper.gtl"), outline).unwrap();
        a.open_path(&dir.join("board.gko"));
        let (x0, y0, x1, y1) = a.route.scene.bounds().unwrap();
        assert!(((x1 - x0) - 50.0).abs() < 0.01 && ((y1 - y0) - 30.0).abs() < 0.01);
        // a copper layer is not an outline
        a.message = None;
        a.open_path(&dir.join("copper.gtl"));
        assert!(a.message.is_some());
        // the drawing of a board in DXF opens the same way
        let dxf = "0
SECTION
2
ENTITIES
0
LINE
10
0
20
0
11
40
21
0
0
LINE
10
40
20
0
11
40
21
20
0
ENDSEC
0
EOF
";
        std::fs::write(dir.join("board.dxf"), dxf).unwrap();
        a.open_path(&dir.join("board.dxf"));
        let (x0, y0, x1, y1) = a.route.scene.bounds().unwrap();
        assert!(((x1 - x0) - 40.0).abs() < 0.01 && ((y1 - y0) - 20.0).abs() < 0.01);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_circle_of_a_plotter_file_is_cut_by_the_chord_angle_of_the_configuration() {
        let mut a = app();
        let dir = std::env::temp_dir().join(format!("bungard-circle-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ring.plt"), "IN;SP1;PU2000,2000;CI400;").unwrap();
        a.open_path(&dir.join("ring.plt"));
        let segments = a.route_segments() as usize;
        assert!(segments >= 6);
        assert_eq!(a.route.scene.paths.len(), 1);
        assert_eq!(a.route.scene.paths[0].points.len(), segments + 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_holes_of_each_drill_are_counted_across_jobs_and_can_be_started_again() {
        let mut a = app();
        a.auto_ok = true;
        // a long step of time, not a faster simulation: the settings are saved and the other tests read them
        a.fixed_dt = Some(60.0);
        let holes = a.drill.scene.holes.len() as u64;
        assert!(holes > 0);
        for _ in 0..2 {
            a.act(Act::Start);
            for _ in 0..20_000 {
                if a.running.is_none() {
                    break;
                }
                a.tick();
            }
            assert!(a.running.is_none(), "the job did not end");
        }
        let total: u64 = a.settings.holes_drilled.values().sum();
        assert_eq!(total, 2 * holes);
        // what is counted stays after a restart: the settings file has it
        let back = crate::launcher::Settings::parse(&a.settings.to_text());
        assert_eq!(back.holes_drilled, a.settings.holes_drilled);
        a.act(Act::ResetHoles);
        assert!(a.settings.holes_drilled.is_empty());
    }

    #[test]
    fn the_professional_examples_open_with_their_tools_and_fit_the_table() {
        for (name, tools) in [
            ("10_mcu_board", 8),
            ("11_analog_frontend", 6),
            ("12_rf_lna_filter", 5),
            ("13_power_supply", 6),
        ] {
            let mut a = app();
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
            a.open_path(&dir.join(format!("{name}.ncd")));
            a.open_path(&dir.join(format!("{name}.plt")));
            assert!(a.drill.scene.holes.len() > 100, "{name}");
            assert!(!a.route.scene.paths.is_empty(), "{name}");
            let mut used: Vec<u8> = a.drill.scene.holes.iter().map(|h| h.tool).collect();
            used.sort_unstable();
            used.dedup();
            assert_eq!(used.len(), tools, "{name}");
            // the diameters are the declared ones (a via of 0.3 mm is not taken for a drill of 1 mm)
            for h in &a.drill.scene.holes {
                assert!(
                    (h.diameter_mm - h.tool as f64 / 10.0).abs() < 0.01,
                    "{name} T{}",
                    h.tool
                );
            }
            let (holes, paths) = a.drill.scene.outside_table();
            assert!(holes.is_empty() && paths.is_empty(), "{name}");
            assert!(a.route.scene.outside_table().1.is_empty(), "{name}");
        }
    }

    /// The distance from the head of the 3D view to the nearest hole (or path point) of the job as the views draw it.
    fn head_to_work(a: &App) -> f64 {
        let (hx, hy) = a.head3d().unwrap();
        let mut best = f64::MAX;
        for h in &a.drill.scene.holes {
            best = best.min((h.x_mm - hx).hypot(h.y_mm - hy));
        }
        for q in &a.route.scene.paths {
            for p in &q.points {
                best = best.min((p.0 - hx).hypot(p.1 - hy));
            }
        }
        best
    }

    fn run_until_working(a: &mut App) {
        a.auto_ok = true;
        a.fixed_dt = Some(0.05);
        a.act(Act::Start);
        for _ in 0..4000 {
            if a.m3d.phase() == super::super::machine3d::Phase::Working {
                break;
            }
            a.tick();
        }
        // the head follows the steps of the plan (the reference runs first): on until a hole is done, so that it is at the work
        for _ in 0..400_000 {
            if a.drill.scene.holes.iter().any(|h| h.done) {
                break;
            }
            a.tick();
        }
        for _ in 0..20 {
            a.tick();
        }
    }

    #[test]
    fn the_job_works_where_the_board_was_moved_to_and_where_it_was_turned() {
        // the board moved to the middle of the table
        let mut a = app_with_both();
        a.shift_board(150.0, 100.0);
        run_until_working(&mut a);
        let d = head_to_work(&a);
        assert!(
            d < 3.0,
            "the head is {d} mm from the work as drawn after moving the board"
        );
        a.act(Act::Stop);
        // and turned
        let mut b = app_with_both();
        b.rotate_work(1);
        b.shift_board(60.0, 40.0);
        run_until_working(&mut b);
        let d = head_to_work(&b);
        assert!(
            d < 3.0,
            "the head is {d} mm from the work as drawn after turning the board"
        );
    }

    fn work_bounds(a: &App) -> (f64, f64, f64, f64) {
        let mut all = a.drill.scene.clone();
        all.overlay(&a.route.scene);
        all.bounds().unwrap()
    }

    #[test]
    fn the_work_turns_on_its_own_middle_where_it_was_moved_to_and_stays_on_the_table() {
        let mut a = app_with_both();
        a.shift_board(150.0, 100.0);
        let b0 = work_bounds(&a);
        let c0 = ((b0.0 + b0.2) / 2.0, (b0.1 + b0.3) / 2.0);
        for _ in 0..4 {
            a.rotate_work(1);
            let b = work_bounds(&a);
            let c = ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0);
            assert!(
                (c.0 - c0.0).abs() < 0.6 && (c.1 - c0.1).abs() < 0.6,
                "the middle moved: {c0:?} -> {c:?}"
            );
            assert!(b.0 >= 0.0 && b.1 >= 0.0 && b.2 <= a.table.width_mm && b.3 <= a.table.depth_mm);
        }
        // at the edge of the table the turned work is brought back inside it
        let mut e = app_with_both();
        let w = e.table.width_mm;
        let b = work_bounds(&e);
        e.shift_board(w - b.2 - 1.0, 0.0);
        e.rotate_work(1);
        let b = work_bounds(&e);
        assert!(b.2 <= w + 1e-6 && b.0 >= 0.0, "{b:?}");
        // a board that stayed where it was does not turn with the design
        let mut f = app_with_both();
        f.toggle_move_design();
        let r0 = f.board_frozen.unwrap();
        f.rotate_work(1);
        let r1 = f.board_frozen.unwrap();
        assert_eq!(r1, r0);
    }

    #[test]
    fn a_window_is_moved_by_its_top_and_stays_on_the_canvas_and_a_new_one_starts_in_its_place() {
        let mut a = app();
        a.show_modal(Modal::Tools);
        a.modal_card = Some((430.0, 130.0, 740.0, 420.0));
        a.drag(Zone::ModalMove, (100.0, 50.0), false);
        assert_eq!(a.modal_off, (100.0, 50.0));
        // never out of the canvas: a hand of it stays in view
        a.drag(Zone::ModalMove, (50_000.0, 50_000.0), false);
        assert!(a.modal_off.0 < design_w() && a.modal_off.1 < DESIGN_H);
        assert!(430.0 + a.modal_off.0 <= design_w() - 160.0 + 1e-3);
        a.drag(Zone::ModalMove, (-90_000.0, -90_000.0), false);
        assert!(
            430.0 + 740.0 + a.modal_off.0 >= 160.0 - 1e-3 && 130.0 + a.modal_off.1 >= 70.0 - 1e-3
        );
        // the reset of the view puts it back, and so does opening another window
        a.reset_view(Zone::ModalMove);
        assert_eq!(a.modal_off, (0.0, 0.0));
        a.drag(Zone::ModalMove, (40.0, 40.0), false);
        a.show_modal(Modal::Catalogue);
        assert_eq!(a.modal_off, (0.0, 0.0));
    }

    #[test]
    fn nothing_of_the_catalogue_is_drawn_or_clicked_under_the_foot_with_the_close_button_in_any_language(
    ) {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.animate = false;
        a.screen = Screen::Viewer;
        for lang in [Lang::En, Lang::De, Lang::Fr, Lang::Pt, Lang::Ja, Lang::Zh] {
            a.lang = lang;
            a.show_modal(Modal::Catalogue);
            let n = a.cat_bits().len();
            for pick in [0, n / 2, n - 1] {
                a.act(Act::CatSelect(pick));
                a.cat_target = Some((Program::Drill, 0));
                clipped_on(&mut a, &ctx);
                clipped_on(&mut a, &ctx);
                // the description stops above the foot of the window: Close and the note on the spindle have their own room
                let foot_top = a.ui_origin.y + (50.0 + 800.0 - 80.0) * a.ui_scale;
                let area = a.cat_detail_area.get();
                assert!(
                    area.max.y <= foot_top + 0.5,
                    "{lang:?} {pick}: {area:?} reaches {foot_top}"
                );
                // what is clicked there is inside the area that is drawn
                for (r, act) in a.hits.iter() {
                    if matches!(act, Act::CatUse) {
                        assert!(
                            r.max.y <= area.max.y + 0.5 && r.min.y >= area.min.y - 0.5,
                            "{lang:?} {pick}: {r:?} {area:?}"
                        );
                    }
                }
                // what does not fit is reached by scrolling, and no further than its end
                a.cat_detail_scroll_by(1.0e6);
                assert!(a.cat_detail_scroll <= a.cat_detail_max.get() + 1e-3);
                clipped_on(&mut a, &ctx);
                a.cat_detail_scroll_by(-1.0e6);
                assert_eq!(a.cat_detail_scroll, 0.0);
            }
        }
    }

    #[test]
    fn the_emergency_stop_starts_clear_of_the_bar_of_numbers_and_of_the_buttons_of_the_job() {
        let (x, y) = crate::launcher::Settings::default().estop_pos;
        // the button is about a hundred wide; the bar of numbers begins at DESIGN_H - HUD_H - 20 and the buttons of the job are in it
        let hud_top = DESIGN_H - HUD_H - 20.0;
        assert!(
            y + 60.0 < hud_top,
            "the stop at y = {y} reaches the bar at {hud_top}"
        );
        // and it is inside the canvas, on the right side where the 3D view is
        assert!(x > design_w() / 2.0 && x + 60.0 < design_w());
        assert_eq!((x, y), crate::launcher::DEFAULT_ESTOP);
    }

    #[test]
    fn the_note_of_the_locked_design_is_at_the_top_right_of_the_plan_and_not_at_the_origin() {
        let (vx, vy, vw) = (330.0, 130.0, 600.0);
        let (lx, ly) = lock_label_anchor(vx, vy, vw);
        assert!(lx > vx + vw / 2.0 && lx <= vx + vw);
        assert!(ly < vy + 60.0);
        // the origin and the board are at the bottom left of the view
        assert!(ly < vy + 100.0 && lx > vx + 100.0);
    }

    fn app_with_both() -> App {
        let mut a = app();
        a.open_path(&Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/05_board_outline.plt"));
        a.auto_ok = true;
        a.fixed_dt = Some(60.0);
        a
    }

    fn run_to_the_end(a: &mut App) {
        for _ in 0..40_000 {
            if a.stage_wait {
                // the drilling is done: the routing is followed
                a.act(Act::Start);
            }
            if a.running.is_none() && a.job_queue.is_empty() && !a.stage_wait {
                return;
            }
            a.tick();
        }
        panic!("the job did not end");
    }

    #[test]
    fn the_drilling_and_the_routing_that_are_on_run_one_after_the_other() {
        let mut a = app_with_both();
        assert!(a.drill.engine.file_loaded() && a.route.engine.file_loaded());
        a.act(Act::Start);
        assert_eq!(a.running, Some(Program::Drill));
        assert_eq!(a.job_queue, vec![Program::Route]);
        let mut routed_after_drilling = false;
        for _ in 0..40_000 {
            if a.stage_wait {
                a.act(Act::Start);
            }
            if a.running == Some(Program::Route) {
                routed_after_drilling = a.drill.scene.holes.iter().all(|h| h.done);
                break;
            }
            a.tick();
        }
        assert!(
            routed_after_drilling,
            "the routing starts when the drilling is done"
        );
        run_to_the_end(&mut a);
        assert!(a
            .route
            .scene
            .paths
            .iter()
            .all(|q| q.reached == q.points.len()));
    }

    #[test]
    fn when_the_drilling_is_done_the_routing_waits_for_the_person_and_only_the_end_of_the_routing_says_the_board_can_be_taken_out(
    ) {
        let mut a = app_with_both();
        a.settings.holes_drilled.clear();
        a.act(Act::Start);
        let mut waited = false;
        for _ in 0..40_000 {
            if a.stage_wait {
                waited = true;
                break;
            }
            a.tick();
        }
        assert!(
            waited,
            "the drilling ended and nothing said the routing is next"
        );
        assert!(a.running.is_none());
        assert!(a.drill.scene.holes.iter().all(|h| h.done));
        assert!(a.route.scene.paths.iter().all(|q| q.reached == 0));
        assert_eq!(a.next_program(), Some(Program::Route));
        // the text is the one of the stage, not the one of the end of the job
        assert_eq!(a.message.as_deref(), Some(a.tr(Text::StageDoneTitle)));
        assert_ne!(a.tr(Text::StageDoneTitle), a.tr(Text::JobFinishedRemove));
        // nothing moves while it waits, and Stop leaves the routing (and the job) out
        for _ in 0..50 {
            a.tick();
        }
        assert!(a.stage_wait && a.running.is_none());
        assert!(a.job_buttons().2, "Stop works while the stage waits");
        // Start follows the routing
        a.act(Act::Start);
        assert!(!a.stage_wait);
        assert_eq!(a.running, Some(Program::Route));
        run_to_the_end(&mut a);
        assert!(a
            .route
            .scene
            .paths
            .iter()
            .all(|q| q.reached == q.points.len()));
        assert_eq!(a.message.as_deref(), Some(a.tr(Text::JobFinishedRemove)));
    }

    #[test]
    fn the_head_cuts_along_the_drawn_paths_and_the_paths_are_marked_as_it_goes() {
        let mut a = app_with_both();
        a.settings.holes_drilled.clear();
        // only the routing
        a.act(Act::JobPart(Program::Drill));
        a.fixed_dt = Some(0.2);
        a.act(Act::Start);
        assert_eq!(a.running, Some(Program::Route));
        let (mut cutting, mut partial, mut last) = (0usize, false, 0usize);
        let mut worst = 0.0f64;
        for _ in 0..400_000 {
            if a.running.is_none() {
                break;
            }
            a.tick();
            if let (Some(h), Some(d)) = (
                a.route.engine.head_mm(),
                a.route.engine.depth_below_surface_mm(),
            ) {
                if d >= a.settings.route_mark_min_depth_mm {
                    cutting += 1;
                    // the head is on a segment of what is drawn
                    let near = a
                        .route
                        .scene
                        .paths
                        .iter()
                        .flat_map(|q| q.points.windows(2))
                        .map(|w| crate::jobinfo::point_segment_dist((h.0, h.1), w[0], w[1]))
                        .fold(f64::MAX, f64::min);
                    worst = worst.max(near);
                }
            }
            let total: usize = a.route.scene.paths.iter().map(|q| q.reached).sum();
            assert!(total >= last, "a mark went back");
            last = total;
            partial |= a
                .route
                .scene
                .paths
                .iter()
                .any(|q| q.reached > 0 && q.reached < q.points.len());
        }
        assert!(a.running.is_none(), "the routing did not end");
        assert!(cutting > 3, "the head never cut: {cutting}");
        assert!(
            worst < 1.0,
            "the head cut {worst} mm away from the paths that are drawn"
        );
        assert!(partial, "no path was marked part by part while it was cut");
        assert!(a
            .route
            .scene
            .paths
            .iter()
            .all(|q| q.reached == q.points.len()));
    }

    #[test]
    fn stopping_at_the_stage_leaves_the_routing_undone() {
        let mut a = app_with_both();
        a.settings.holes_drilled.clear();
        a.act(Act::Start);
        for _ in 0..40_000 {
            if a.stage_wait {
                break;
            }
            a.tick();
        }
        assert!(a.stage_wait);
        a.act(Act::Stop);
        assert!(!a.stage_wait && a.running.is_none() && a.job_queue.is_empty());
        assert!(a.route.scene.paths.iter().all(|q| q.reached == 0));
    }

    #[test]
    fn a_drilling_that_nothing_follows_ends_the_job_with_no_stage() {
        let mut a = app_with_both();
        a.settings.holes_drilled.clear();
        a.act(Act::JobPart(Program::Route));
        a.act(Act::Start);
        for _ in 0..40_000 {
            assert!(
                !a.stage_wait,
                "a stage was announced with no routing after it"
            );
            if a.running.is_none() {
                break;
            }
            a.tick();
        }
        assert!(a.running.is_none());
        assert_eq!(a.message.as_deref(), Some(a.tr(Text::JobFinishedRemove)));
    }

    #[test]
    fn only_the_routing_or_only_the_drilling_can_be_done() {
        let mut a = app_with_both();
        a.act(Act::JobPart(Program::Drill));
        a.act(Act::Start);
        assert_eq!(a.running, Some(Program::Route));
        assert!(a.job_queue.is_empty());
        run_to_the_end(&mut a);
        assert!(
            a.drill.scene.holes.iter().all(|h| !h.done),
            "the drilling was left out"
        );
        // the other way round
        a.act(Act::JobPart(Program::Drill));
        a.act(Act::JobPart(Program::Route));
        for q in a.route.scene.paths.iter_mut() {
            q.reached = 0;
        }
        a.act(Act::Start);
        assert_eq!(a.running, Some(Program::Drill));
        run_to_the_end(&mut a);
        assert!(a.route.scene.paths.iter().all(|q| q.reached == 0));
        // everything off: nothing starts and the person is told
        a.act(Act::JobPart(Program::Drill));
        a.act(Act::Start);
        assert!(a.running.is_none() && a.message.is_some());
    }

    #[test]
    fn a_tool_that_is_off_is_left_out_of_the_job() {
        let mut a = app_with_both();
        a.settings.holes_drilled.clear();
        let tools: Vec<u8> = {
            let mut v: Vec<u8> = a.drill.scene.holes.iter().map(|h| h.tool).collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        assert!(tools.len() > 1);
        a.act(Act::ToolOff(Program::Drill, tools[0]));
        assert!(!a.tool_is_on(Program::Drill, tools[0]));
        a.act(Act::JobPart(Program::Route));
        a.act(Act::Start);
        run_to_the_end(&mut a);
        for h in &a.drill.scene.holes {
            assert_eq!(h.done, h.tool != tools[0], "tool {}", h.tool);
        }
        // switched on again
        a.act(Act::ToolOff(Program::Drill, tools[0]));
        assert!(a.tool_is_on(Program::Drill, tools[0]));
        // all the tools of the drilling off: the drilling has nothing to do
        for t in &tools {
            a.act(Act::ToolOff(Program::Drill, *t));
        }
        assert!(!a.program_runs(Program::Drill));
    }

    #[test]
    fn a_job_left_in_the_middle_is_offered_again_and_goes_on_from_where_it_was() {
        let mut a = app();
        let file = std::env::temp_dir().join(format!("eh3d-bg-resume-{}.cfg", std::process::id()));
        a.recovery_path = Some(file.clone());
        a.auto_ok = true;
        a.fixed_dt = Some(2.0);
        let holes = a.drill.scene.holes.len();
        assert!(holes > 4);
        a.act(Act::Start);
        // the file is there as soon as the job starts and follows the holes that are drilled
        assert!(file.exists());
        let mut done = 0;
        for _ in 0..20_000 {
            a.tick();
            done = a.drill.scene.holes.iter().filter(|h| h.done).count();
            if done >= 3 || a.running.is_none() {
                break;
            }
        }
        assert!(a.running.is_some() && done >= 3, "{done} holes");
        let saved = crate::recovery::Recovery::load(&file).expect("the file of the job");
        assert_eq!((saved.program.as_str(), saved.total), ("drill", holes));
        assert_eq!(saved.drilled.len(), done);
        // the window goes down: a new one finds the job and asks
        let mut b = app();
        b.recovery_path = Some(file.clone());
        b.offer_resume();
        assert_eq!(b.modal, Some(Modal::Resume));
        b.auto_ok = true;
        b.fixed_dt = Some(2.0);
        b.act(Act::ResumeContinue);
        assert!(b.running.is_some() && b.modal.is_none());
        // the holes that were drilled are marked and the job does only the rest
        assert_eq!(
            b.drill.scene.holes.iter().filter(|h| h.done).count(),
            saved.done
        );
        for _ in 0..20_000 {
            if b.running.is_none() {
                break;
            }
            b.tick();
        }
        assert!(b.running.is_none());
        assert!(b.drill.scene.holes.iter().all(|h| h.done));
        // a job that ended leaves nothing to go on from
        assert!(!file.exists());
        // and a job that is left can be cancelled
        let mut c = app();
        saved.save(&file);
        c.recovery_path = Some(file.clone());
        c.offer_resume();
        c.act(Act::ResumeCancel);
        assert!(c.modal.is_none() && !file.exists());
    }

    #[test]
    fn a_job_file_with_a_panel_that_cannot_be_made_is_not_offered_and_goes() {
        let mut a = app();
        let file = std::env::temp_dir().join(format!("eh3d-bg-insane-{}.cfg", std::process::id()));
        let job = crate::recovery::Recovery {
            program: "drill".into(),
            drill: Some(file.clone()),
            columns: 100_000,
            rows: 100_000,
            ..Default::default()
        };
        job.save(&file);
        assert!(file.exists());
        a.recovery_path = Some(file.clone());
        a.offer_resume();
        assert!(a.modal.is_none() && a.resume.is_none() && !file.exists());
    }

    #[test]
    fn a_job_left_in_the_middle_does_not_go_on_when_the_files_or_the_settings_are_not_the_same() {
        let mut a = app();
        let file = std::env::temp_dir().join(format!("eh3d-bg-changed-{}.cfg", std::process::id()));
        a.recovery_path = Some(file.clone());
        a.auto_ok = true;
        a.fixed_dt = Some(2.0);
        a.act(Act::Start);
        let mut saved = crate::recovery::Recovery::load(&file).expect("the file of the job");
        assert!(!saved.fingerprint.is_empty());
        // the same files and settings: the fingerprint is the one of now
        let drill = saved.drill.clone();
        assert_eq!(
            saved.fingerprint,
            a.work_fingerprint(drill.as_ref(), saved.route.as_ref())
        );
        // something changed since the job stopped (a file edited, the sorting or the offset of the machine): it does not go on and says why
        saved.fingerprint = "0123456789abcdef".into();
        saved.save(&file);
        let mut b = app();
        b.recovery_path = Some(file.clone());
        b.offer_resume();
        b.act(Act::ResumeContinue);
        assert!(b.running.is_none() && b.modal.is_none());
        assert_eq!(b.message.as_deref(), Some(b.tr(Text::ResumeChanged)));
        // the file stays for when the files are put back
        assert!(file.exists());
    }

    #[test]
    fn a_job_of_drilling_and_routing_left_in_the_middle_goes_on_with_the_rest_of_the_drilling_the_routing_and_the_tools_off(
    ) {
        let mut a = app_with_both();
        let file = std::env::temp_dir().join(format!("eh3d-bg-resume2-{}.cfg", std::process::id()));
        a.recovery_path = Some(file.clone());
        a.settings.holes_drilled.clear();
        a.auto_ok = true;
        a.fixed_dt = Some(2.0);
        let mut tools: Vec<u8> = a.drill.scene.holes.iter().map(|h| h.tool).collect();
        tools.sort_unstable();
        tools.dedup();
        assert!(tools.len() > 1);
        let off = tools[0];
        a.act(Act::ToolOff(Program::Drill, off));
        a.act(Act::Start);
        assert_eq!(
            (a.running, a.job_queue.clone()),
            (Some(Program::Drill), vec![Program::Route])
        );
        let mut done = 0;
        for _ in 0..40_000 {
            a.tick();
            done = a.drill.scene.holes.iter().filter(|h| h.done).count();
            if done >= 3 || a.running != Some(Program::Drill) {
                break;
            }
        }
        assert!(
            a.running == Some(Program::Drill) && done >= 3,
            "{done} holes"
        );
        let saved = crate::recovery::Recovery::load(&file).expect("the file of the job");
        assert_eq!(saved.queue, vec!["route".to_string()]);
        assert_eq!(saved.off, vec![("drill".to_string(), off)]);
        assert!(
            saved.drill.is_some() && saved.route.is_some(),
            "both files are kept"
        );
        // the window goes down: a new one goes on with the rest of the drilling, then the routing, and the tool stays off
        let mut b = app_with_both();
        b.recovery_path = Some(file.clone());
        b.settings.holes_drilled.clear();
        b.offer_resume();
        assert_eq!(b.modal, Some(Modal::Resume));
        b.auto_ok = true;
        b.fixed_dt = Some(2.0);
        b.act(Act::ResumeContinue);
        assert_eq!(
            (b.running, b.job_queue.clone()),
            (Some(Program::Drill), vec![Program::Route])
        );
        assert!(!b.tool_is_on(Program::Drill, off));
        let mut routed = false;
        for _ in 0..80_000 {
            if b.stage_wait {
                // the drilling is done: the routing is followed
                b.act(Act::Start);
            }
            if b.running.is_none() && !b.stage_wait {
                break;
            }
            if b.running == Some(Program::Route) {
                routed = true;
            }
            b.tick();
        }
        assert!(routed && b.running.is_none());
        for h in &b.drill.scene.holes {
            assert_eq!(h.done, h.tool != off, "tool {}", h.tool);
        }
        assert!(b
            .route
            .scene
            .paths
            .iter()
            .all(|q| q.reached == q.points.len()));
        assert!(
            !file.exists(),
            "a job that ended leaves nothing to go on from"
        );
    }

    #[test]
    fn the_probe_measures_the_table_point_by_point_and_the_map_says_how_it_is_tilted() {
        let mut a = app();
        a.fixed_dt = Some(1.0);
        a.level_reset(5, 4);
        assert_eq!(a.level.map.measured(), 0);
        a.act(Act::LevelToggle);
        assert!(a.level.measuring);
        a.tick();
        a.tick();
        assert_eq!(a.level.map.measured(), 2);
        // it can be stopped and goes on from the point it was at
        a.act(Act::LevelToggle);
        a.tick();
        assert_eq!(a.level.map.measured(), 2);
        a.act(Act::LevelToggle);
        for _ in 0..40 {
            a.tick();
        }
        assert!(a.level.map.is_complete() && !a.level.measuring);
        let (tx, ty) = a.level.map.tilt_mm_per_m().unwrap();
        assert!(tx > 0.0 && ty > 0.0);
        // more points: a new empty map; the map can be cleared
        a.adjust(Field::LevCols, 2.0);
        assert_eq!(
            (a.level.cols, a.level.map.grid.cols, a.level.map.measured()),
            (7, 7, 0)
        );
        a.act(Act::LevelClear);
        assert_eq!(a.level.map.measured(), 0);
    }

    #[test]
    fn a_map_that_is_complete_corrects_the_jobs_only_when_the_person_asks() {
        let mut a = app();
        a.fixed_dt = Some(60.0);
        a.auto_ok = true;
        a.level_reset(4, 3);
        assert!(a.level_for_jobs().is_none());
        a.act(Act::LevelToggle);
        for _ in 0..30 {
            a.tick();
        }
        assert!(a.level.map.is_complete());
        // measured, but not asked for
        assert!(a.level_for_jobs().is_none());
        a.act(Act::LevelApply);
        assert!(a.level_for_jobs().is_some());
        // a job on the corrected table goes to its end like any other
        a.act(Act::Start);
        for _ in 0..20_000 {
            if a.running.is_none() {
                break;
            }
            a.tick();
        }
        assert!(a.running.is_none());
        assert!(a.drill.scene.holes.iter().all(|h| h.done));
        // a map that is not complete is never used
        a.level_clear();
        assert!(a.level_for_jobs().is_none());
    }

    #[test]
    fn the_files_opened_are_the_recent_ones_and_open_again_from_the_list() {
        let mut a = app();
        let ncd = a.settings.recent.first().cloned().unwrap();
        assert!(ncd.ends_with("05_small_board.ncd"));
        let plt = Path::new(&ncd).with_file_name("05_board_outline.plt");
        a.open_path(&plt);
        assert!(a.settings.recent[0].ends_with("05_board_outline.plt"));
        assert!(a.settings.recent[1].ends_with("05_small_board.ncd"));
        // opened again, it comes to the head and is not listed twice
        a.open_path(Path::new(&ncd));
        assert!(a.settings.recent[0].ends_with("05_small_board.ncd"));
        // the list is the user's and the tests share it: only these two files are counted, by their whole path
        let listed = |full: &str| {
            a.settings
                .recent
                .iter()
                .filter(|p| p.as_str() == full)
                .count()
        };
        assert_eq!((listed(&ncd), listed(&plt.to_string_lossy())), (1, 1));
        // a click on the second one opens it
        a.act(Act::OpenRecent(1));
        assert!(a.settings.recent[0].ends_with("05_board_outline.plt"));
    }

    #[test]
    fn a_job_that_does_not_fit_on_the_table_is_refused_before_it_starts() {
        let mut a = app();
        a.auto_ok = true;
        a.drill.scene.holes[0].x_mm = -50.0;
        a.act(Act::Start);
        assert!(a.running.is_none(), "a job outside the table was started");
        assert_eq!(
            a.message.as_deref(),
            Some(a.tr(Text::JobOutsideTable)),
            "the operator was not told"
        );
        a.drill.scene.holes[0].x_mm = 10.0;
        a.message = None;
        a.act(Act::Start);
        assert!(a.running.is_some());
    }

    #[test]
    fn the_emergency_button_is_dragged_and_stays_inside_the_window() {
        let mut a = app();
        let (x, y) = a.settings.estop_pos;
        a.drag(Zone::Estop, (30.0, -20.0), false);
        assert_eq!(a.settings.estop_pos, (x + 30.0, y - 20.0));
        a.drag(Zone::Estop, (50_000.0, 50_000.0), false);
        let m = crate::gui::extra::ESTOP_MARGIN;
        assert_eq!(a.settings.estop_pos, (design_w() - m, DESIGN_H - m));
        a.drag(Zone::Estop, (-50_000.0, -50_000.0), false);
        assert_eq!(a.settings.estop_pos, (m, m));
    }

    #[test]
    fn the_emergency_button_can_be_dropped_anywhere_on_the_right_of_a_wide_window() {
        let mut a = app();
        let narrow = crate::panes::board_width();
        crate::panes::set_board_width(crate::panes::BOARD_W_MAX);
        let m = crate::gui::extra::ESTOP_MARGIN;
        // the old limit was 1550: the strip to the right of it is reachable now, down to the edge of the window
        a.settings.estop_pos = (1500.0, 300.0);
        a.drag(Zone::Estop, (900.0, 0.0), false);
        assert_eq!(a.settings.estop_pos, (crate::panes::BOARD_W_MAX - m, 300.0));
        a.drag(Zone::Estop, (0.0, 1000.0), false);
        assert_eq!(a.settings.estop_pos.1, DESIGN_H - m);
        // a place saved on the wide window is drawn inside a narrow one
        crate::panes::set_board_width(crate::panes::BOARD_W);
        let (x, y) = crate::gui::extra::estop_inside(a.settings.estop_pos);
        assert!(x <= crate::panes::BOARD_W - m && y <= DESIGN_H - m);
        // a number that is not a number does not lose the button
        assert_eq!(
            crate::gui::extra::estop_inside((f32::NAN, f32::INFINITY)),
            (m, m)
        );
        crate::panes::set_board_width(narrow);
    }

    #[test]
    fn a_model_sets_the_area_and_the_tool_change_and_the_file_unit_reads_the_files_again() {
        let mut a = app();
        a.view3d.zoom = 3.0;
        a.view2d.zoom = 2.0;
        let atc = crate::machines::Model::from_name("CCD/2 ATC").unwrap();
        a.apply_model(atc);
        // both views start again for the new table
        assert_eq!(
            (a.view2d, a.view3d),
            (Default::default(), Default::default())
        );
        assert_eq!((a.table.width_mm, a.table.depth_mm), (325.0, 270.0));
        assert!(a.drill.engine.settings().unwrap().auto_change);
        let mtc = crate::machines::Model::from_name("CCD MTC").unwrap();
        a.apply_model(mtc);
        assert!(!a.drill.engine.settings().unwrap().auto_change);
        assert_eq!(a.model(), mtc);
        // the coordinates of the file are read in another unit: the board gets another size
        let before = a.drill.scene.bounds().unwrap();
        a.set_file_unit(3);
        let after = a.drill.scene.bounds().unwrap();
        assert!(after.2 < before.2);
        a.set_file_unit(1);
        assert_eq!(a.drill.scene.bounds().unwrap(), before);
    }

    #[test]
    fn lengths_follow_the_units_on_the_screen() {
        let mut a = app();
        assert_eq!(a.len_text(25.4), "25.4");
        a.settings.display_mil = true;
        assert_eq!(a.len_text(25.4), "1000");
        assert!((a.len_from_display(1000.0) - 25.4).abs() < 1e-9);
        a.start_edit(EditTarget::Field(Field::TableW), 0.0, 0.0, 100.0);
        a.edit.as_mut().unwrap().text = "20000".into();
        a.commit_edit();
        assert!((a.table.width_mm - 508.0).abs() < 0.01);
    }

    #[test]
    fn the_library_is_big_and_the_list_of_a_maker_scrolls() {
        assert!(
            crate::boards::materials().len() >= 500,
            "{} materials",
            crate::boards::materials().len()
        );
        assert!(crate::boards::makers().len() >= 18);
        let mut a = app();
        let rogers = crate::boards::makers()
            .iter()
            .position(|m| *m == "Rogers")
            .unwrap()
            + 1; // the list of makers starts with "all makers"
        a.board_pick(super::super::board::BoardPick::Maker(rogers));
        a.mat_scroll_by(1000);
        let n = crate::boards::of_maker("Rogers").len();
        assert_eq!(a.mat_scroll, n - super::super::board::MAT_ROWS);
        a.mat_scroll_by(-1000);
        assert_eq!(a.mat_scroll, 0);
    }

    #[test]
    fn the_list_of_makers_starts_with_all_of_them_and_a_board_is_chosen_the_same_from_it() {
        use super::super::board::BoardPick;
        let mut a = app();
        let items = a.combo_items(super::super::combo::ComboId::Maker);
        assert_eq!(items[0], a.tr(Text::AllMakers));
        assert_eq!(items.len(), crate::boards::makers().len() + 1);
        a.board_pick(BoardPick::Maker(0));
        assert!(a.settings.all_makers);
        let all = a.materials_shown();
        assert_eq!(all.len(), crate::boards::materials().len());
        // the same board comes out of the view of all the makers as out of the view of its maker
        let (place, m) = all[all.len() / 2];
        a.board_pick(BoardPick::Material(place));
        let from_all = a.board;
        let maker = crate::boards::makers()
            .iter()
            .position(|k| *k == m.maker)
            .unwrap();
        a.board_pick(BoardPick::Maker(maker + 1));
        assert!(!a.settings.all_makers);
        assert!(a.materials_shown().iter().any(|(i, _)| *i == place));
        a.board_pick(BoardPick::Material(place));
        assert_eq!(a.board, from_all);
    }

    #[test]
    fn the_list_of_materials_is_narrowed_by_type_and_by_words() {
        use super::super::board::BoardPick;
        use super::super::combo::ComboId;
        let mut a = app();
        a.board_pick(BoardPick::Maker(0));
        let all = a.materials_shown().len();
        // the list of types starts with all of them and has the four families of boards and the plain sheets
        let items = a.combo_items(ComboId::MatType);
        assert_eq!(items.len(), crate::boards::Family::ALL.len() + 1);
        assert_eq!(items[0], a.tr(Text::MatTypeAll));
        let mut sum = 0;
        for (k, f) in crate::boards::Family::ALL.into_iter().enumerate() {
            a.mat_scroll = 7;
            a.board_pick(BoardPick::Family(k + 1));
            assert_eq!(a.mat_scroll, 0);
            assert_eq!(a.shown_family(), Some(f));
            let v = a.materials_shown();
            assert!(!v.is_empty() && v.iter().all(|(_, m)| m.family() == f));
            sum += v.len();
        }
        assert_eq!(sum, all);
        a.board_pick(BoardPick::Family(0));
        assert_eq!(a.materials_shown().len(), all);
        // the words typed narrow the list at every letter, with a click on the box and with the keyboard
        a.start_edit(EditTarget::MaterialSearch, 0.0, 0.0, 100.0);
        a.edit.as_mut().unwrap().text = "ro4350".into();
        a.commit_edit();
        assert_eq!(a.mat_query, "ro4350");
        let v = a.materials_shown();
        assert!(!v.is_empty() && v.len() < all);
        assert!(v.iter().any(|(_, m)| m.name == "RO4350B"));
        // a type and a maker narrow it further, and a search with no result says so
        a.board_pick(BoardPick::Family(crate::boards::Family::ALL.len()));
        assert!(a.materials_shown().is_empty());
        a.board_pick(BoardPick::ClearSearch);
        assert!(a.mat_query.is_empty());
        assert!(!a.materials_shown().is_empty());
        a.board_pick(BoardPick::Family(0));
        assert_eq!(a.materials_shown().len(), all);
    }

    #[test]
    fn a_material_with_no_data_of_the_maker_asks_for_the_thickness_and_the_copper() {
        use super::super::board::BoardPick;
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.animate = false;
        a.screen = Screen::Viewer;
        let both = crate::boards::materials()
            .iter()
            .position(|m| m.needs_thickness() && m.needs_copper())
            .expect("a material of the database with neither thickness nor copper");
        a.board_pick(BoardPick::Material(both));
        assert!(a.board.material().no_data());
        // the board keeps what it had until the person writes the values
        assert_eq!((a.board.thickness_mm, a.board.copper_um), (1.6, 35.0));
        a.start_edit(EditTarget::BoardThickness, 0.0, 0.0, 100.0);
        a.edit.as_mut().unwrap().text = "2,4".into();
        a.commit_edit();
        assert_eq!(a.board.thickness_mm, 2.4);
        a.start_edit(EditTarget::BoardCopper, 0.0, 0.0, 100.0);
        a.edit.as_mut().unwrap().text = "70".into();
        a.commit_edit();
        assert_eq!(a.board.copper_um, 70.0);
        // the usual values are a start, and the board comes back from its text with what was written
        a.board_pick(BoardPick::ThicknessValue(0.8));
        a.board_pick(BoardPick::CopperValue(18.0));
        assert_eq!((a.board.thickness_mm, a.board.copper_um), (0.8, 18.0));
        assert_eq!(
            crate::boards::from_text(&crate::boards::to_text(&a.board)),
            Some(a.board)
        );
        // a number that makes no sense is refused, and the window is painted in every language without cutting a text
        a.start_edit(EditTarget::BoardThickness, 0.0, 0.0, 100.0);
        a.edit.as_mut().unwrap().text = "abc".into();
        a.commit_edit();
        assert_eq!(a.board.thickness_mm, 0.8);
        let mut found: Vec<String> = Vec::new();
        for lang in Lang::ALL {
            a.set_lang(lang);
            a.show_modal(extra::Modal::Board);
            clipped_on(&mut a, &ctx);
            for t in clipped_on(&mut a, &ctx) {
                found.push(format!("{}: {t}", lang.code()));
            }
            a.modal = None;
        }
        found.sort();
        found.dedup();
        assert!(
            found.is_empty(),
            "{} texts are cut:
{}",
            found.len(),
            found.join(
                "
"
            )
        );
    }

    #[test]
    fn a_board_bigger_than_the_table_is_warned_about_and_the_warning_follows_the_machine() {
        let mut a = app();
        a.board.size_mm = Some((200.0, 100.0));
        assert!(a.board_fit_warning().is_none());
        // bigger than the table in both ways, even turned
        a.board.size_mm = Some((a.table.width_mm + 30.0, a.table.depth_mm + 30.0));
        let (head, detail) = a.board_fit_warning().expect("no warning");
        assert_eq!(head, a.tr(Text::BoardTooBig));
        assert!(detail.contains("30.0"), "{detail}");
        // a bigger table takes the warning away
        a.table.width_mm += 100.0;
        a.table.depth_mm += 100.0;
        assert!(a.board_fit_warning().is_none());
    }

    #[test]
    fn a_board_that_does_not_go_into_the_machine_is_turned_with_one_touch() {
        let mut a = app();
        let (w, d) = (120.0, 60.0);
        a.board.size_mm = Some((w, d));
        a.board_swap();
        assert_eq!(a.board.size_mm, Some((d, w)));
        // twice is the board as it was
        a.board_swap();
        assert_eq!(a.board.size_mm, Some((w, d)));
        // the middle of a board that stayed where it was does not move
        a.board_frozen = Some((10.0, 20.0, 10.0 + w, 20.0 + d));
        a.board_swap();
        let (x0, y0, x1, y1) = a.board_frozen.unwrap();
        assert!(((x0 + x1) / 2.0 - (10.0 + w / 2.0)).abs() < 1e-9);
        assert!(((y0 + y1) / 2.0 - (20.0 + d / 2.0)).abs() < 1e-9);
        assert!(((x1 - x0) - d).abs() < 1e-9 && ((y1 - y0) - w).abs() < 1e-9);
        // a square board has nothing to change
        a.board.size_mm = Some((50.0, 50.0));
        a.board_swap();
        assert_eq!(a.board.size_mm, Some((50.0, 50.0)));
    }

    #[test]
    fn the_sounds_are_switched_typed_and_written_to_the_machine_file() {
        use eh3d_drillpro::protocol::sound::{Cue, SoundSetting};
        let mut a = app();
        assert_eq!(a.conn.sound_finish, SoundSetting::Off);
        a.sound_choose(Cue::Finished, SoundSetting::Default);
        assert_eq!(a.conn.sound_finish, SoundSetting::Default);
        // typing a path while it is off does nothing; while it is on it becomes the file
        a.sound_set_path(Cue::ToolChange, "sounds/x.wav");
        assert_eq!(a.conn.sound_tool_change, SoundSetting::Off);
        a.sound_choose(Cue::ToolChange, SoundSetting::Default);
        a.sound_set_path(Cue::ToolChange, " sounds/x.wav ");
        assert_eq!(
            a.conn.sound_tool_change,
            SoundSetting::File(PathBuf::from("sounds/x.wav"))
        );
        a.sound_set_path(Cue::ToolChange, "");
        assert_eq!(a.conn.sound_tool_change, SoundSetting::Default);
        let text = crate::link::update("", &crate::link::pairs(&a.conn));
        assert!(
            text.contains("sound_finish = default") && text.contains("sound_tool_change = default")
        );
    }

    /// A server that answers one request with the fleet and goes away.
    fn fleet_server(body: &'static str) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        std::thread::spawn(move || {
            if let Ok((mut s, _)) = listener.accept() {
                let mut buf = [0u8; 2048];
                let _ = s.read(&mut buf);
                let reply = format!(
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
                    body.len()
                );
                let _ = s.write_all(reply.as_bytes());
            }
        });
        address
    }

    #[test]
    fn the_fleet_window_asks_the_server_and_chooses_the_machine_of_the_jobs() {
        let mut a = app();
        // the machine file of the test is its own: choosing a machine writes it, and it must never be the file of the user
        a.conn_path =
            std::env::temp_dir().join(format!("eh3d-bg-fleet-{}.cfg", std::process::id()));
        // the window says why there is nothing to show when the connection is not the server
        a.conn.kind = LinkKind::Demo;
        a.show_modal(Modal::Fleet);
        a.fleet_tick();
        assert!(a.fleet.fleet.is_none() && a.fleet.rx.is_none());

        a.conn.kind = LinkKind::Server;
        // the client of the suite asks the server for the fleet only with the token of the program
        a.conn.server_token = "program-token".to_string();
        a.conn.server_address = fleet_server(
            r#"{"stations":[{"id":"bench","machines":["m1","m2"]}],"machines":[
            {"id":"m1","name":"M1","station":"bench","connection":"demo","state":"busy","job":{"id":"j","name":"board","kind":"drill","items_done":1,"items_total":4,"percent":25},"ready":0},
            {"id":"m2","name":"M2","station":"bench","connection":"demo","state":"idle","job":null,"ready":2}]}"#,
        );
        a.fleet_tick();
        assert!(a.fleet.rx.is_some());
        // the answer comes from another thread (up to ten seconds: a busy machine can be slow to run it)
        for _ in 0..1000 {
            a.fleet_tick();
            if a.fleet.fleet.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let fleet = a
            .fleet
            .fleet
            .as_ref()
            .unwrap_or_else(|| panic!("the fleet was read: {:?}", a.fleet.error));
        assert_eq!(fleet.machines.len(), 2);
        assert!(a.fleet.error.is_none());

        // the second machine becomes the one the jobs go to
        a.fleet_use(1);
        assert_eq!(a.conn.server_machine, "m2");
        // an index that is not in the list changes nothing
        a.fleet_use(9);
        assert_eq!(a.conn.server_machine, "m2");
    }

    #[test]
    fn a_spoken_voice_is_in_the_list_and_is_chosen_for_each_event() {
        use super::super::combo::ComboId;
        use eh3d_drillpro::protocol::sound::{Cue, SoundSetting};
        let mut a = app();
        // the voices of the folder of the repository are found from the build folder
        let voices = a.voices();
        assert!(voices.len() >= 10, "{voices:?}");
        assert!(voices.contains(&("es", true)) && voices.contains(&("de", false)));
        let items = a.combo_items(ComboId::Sound(Cue::Finished));
        assert!(
            items[3].contains(" - ") && items[3].contains('('),
            "{}",
            items[3]
        );
        // the voice that is chosen is kept in the machine file as `voice:LANG:f|m`
        a.combo_open(ComboId::Sound(Cue::ToolChange));
        a.combo_pick(3);
        let (lang, female) = voices[0];
        assert_eq!(
            a.conn.sound_tool_change,
            SoundSetting::Voice {
                lang: lang.to_string(),
                female
            }
        );
        assert_eq!(a.combo_current(ComboId::Sound(Cue::ToolChange)), 3);
        assert!(a.conn.sound_tool_change.to_text().starts_with("voice:"));
        // the other event has its own voice
        a.combo_open(ComboId::Sound(Cue::Finished));
        a.combo_pick(4);
        assert_ne!(a.conn.sound_finish, a.conn.sound_tool_change);
        assert_eq!(a.combo_current(ComboId::Sound(Cue::Finished)), 4);
    }

    #[test]
    fn a_drop_down_list_opens_scrolls_and_chooses() {
        use super::super::combo::{ComboId, ROWS};
        use eh3d_drillpro::protocol::sound::{Cue, SoundSetting, TONES};
        let mut a = app();
        // the list of a sound has sixty sounds of the catalogue besides none, the standard tone and a file of the person's
        let items = a.combo_items(ComboId::Sound(Cue::Finished));
        // the spoken voices that are recorded come after the three fixed rows and before the sounds
        let v = a.voices().len();
        assert_eq!(items.len(), TONES + 3 + v);
        assert!(items.len() >= 50);
        assert!(
            items[3 + v].starts_with("01 ") && items[3 + v].contains("C7"),
            "{}",
            items[3 + v]
        );
        assert!(
            items[TONES + 2 + v].contains("C3"),
            "{}",
            items[TONES + 2 + v]
        );
        let tools = a.combo_items(ComboId::Sound(Cue::ToolChange));
        assert_ne!(items[5 + v], tools[5 + v]);
        // it opens with the chosen row in view, scrolls inside its limits and a second click on the box closes it
        a.combo_open(ComboId::Sound(Cue::Finished));
        assert_eq!(a.combo.unwrap().scroll, 0);
        a.combo_scroll(1000);
        assert_eq!(a.combo.unwrap().scroll, items.len() - ROWS);
        a.combo_scroll(-5000);
        assert_eq!(a.combo.unwrap().scroll, 0);
        a.combo_open(ComboId::Sound(Cue::Finished));
        assert!(a.combo.is_none());
        // a row is chosen: the list closes, the sound is the one of the catalogue and the choice is in the connection
        a.combo_open(ComboId::Sound(Cue::ToolChange));
        a.combo_pick(3 + v + 17);
        assert!(a.combo.is_none());
        assert_eq!(a.conn.sound_tool_change, SoundSetting::Tone(17));
        assert_eq!(a.combo_current(ComboId::Sound(Cue::ToolChange)), 20 + v);
        // the two events keep their own sound
        assert_eq!(a.conn.sound_finish, SoundSetting::Off);
        a.combo_open(ComboId::Sound(Cue::Finished));
        a.combo_pick(1);
        assert_eq!(a.conn.sound_finish, SoundSetting::Default);
        a.combo_open(ComboId::Sound(Cue::Finished));
        a.combo_pick(0);
        assert_eq!(a.conn.sound_finish, SoundSetting::Off);
        // the theme, the language and the model are chosen from their lists too
        a.combo_open(ComboId::Theme);
        a.combo_pick(2);
        assert_eq!(a.combo_current(ComboId::Theme), 2);
        a.combo_open(ComboId::Lang);
        a.combo_pick(1);
        assert_eq!(a.combo_current(ComboId::Lang), 1);
        let models = crate::machines::models().len();
        a.combo_open(ComboId::Model);
        a.combo_pick(models - 1);
        assert_eq!(a.model(), models - 1);
        // a row that is not in the list does nothing
        a.combo_open(ComboId::Model);
        a.combo_pick(999);
        assert_eq!(a.model(), models - 1);
    }

    fn has_act(a: &App, f: impl Fn(&Act) -> bool) -> bool {
        a.hits.iter().any(|(_, act)| f(act))
    }

    #[test]
    fn the_update_window_offers_only_what_can_be_done_and_never_installs_alone() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.animate = false;
        a.screen = Screen::Viewer;
        // the defaults are careful: updates allowed, never looked for at the start
        assert!(a.settings.updates_enabled && !a.settings.updates_at_start);
        a.show_modal(extra::Modal::Update);
        clipped_on(&mut a, &ctx);
        clipped_on(&mut a, &ctx);
        // before any look: one can look, but there is nothing to install, to undo or to restart
        assert!(has_act(&a, |x| matches!(x, Act::UpdCheck)));
        assert!(!has_act(&a, |x| matches!(
            x,
            Act::UpdInstall | Act::UpdUndo | Act::UpdRestart
        )));
        assert!(has_act(&a, |x| matches!(x, Act::UpdAllow)));
        assert!(has_act(&a, |x| matches!(x, Act::UpdAtStart)));
        // the install and the undo asked for anyway do nothing
        a.act(Act::UpdInstall);
        a.act(Act::UpdUndo);
        a.act(Act::UpdRestart);
        let v = a.upd.lock().unwrap().clone();
        assert!(!v.busy && v.steps.is_empty() && !v.restart_needed);
        // switched off, the program does not even look
        a.act(Act::UpdAllow);
        assert!(!a.settings.updates_enabled);
        a.act(Act::UpdCheck);
        assert!(!a.upd.lock().unwrap().busy);
        clipped_on(&mut a, &ctx);
        clipped_on(&mut a, &ctx);
        assert!(!has_act(&a, |x| matches!(x, Act::UpdCheck)));
        // and the switches are kept
        let back = Settings::load(&a.settings_path);
        assert!(!back.updates_enabled);
        a.act(Act::UpdAllow);
        a.act(Act::UpdAtStart);
        let back = Settings::load(&a.settings_path);
        assert!(back.updates_enabled && back.updates_at_start);
    }

    #[test]
    fn a_look_at_a_server_that_does_not_answer_is_told_and_remembered() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.animate = false;
        a.screen = Screen::Viewer;
        // an address of this computer where nobody listens (the tests never reach the network)
        let port = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            l.local_addr().unwrap().port()
        };
        a.settings.updates_api_url = format!("http://127.0.0.1:{port}/latest");
        a.settings.updates_timeout_s = 2;
        a.show_modal(extra::Modal::Update);
        a.act(Act::UpdCheck);
        for _ in 0..2400 {
            if !a.upd.lock().unwrap().busy {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        let v = a.upd.lock().unwrap().clone();
        assert!(v.checked && v.error.is_some() && v.release.is_none());
        // the end of the look is written down, so that the next start waits for the interval
        assert_eq!(a.settings.updates_last_check, 0);
        a.upd_poll();
        assert!(a.settings.updates_last_check > 0);
        assert!(Settings::load(&a.settings_path).updates_last_check > 0);
        // the window says what happened and still offers a new look
        clipped_on(&mut a, &ctx);
        clipped_on(&mut a, &ctx);
        assert!(has_act(&a, |x| matches!(x, Act::UpdCheck)));
        assert!(!has_act(&a, |x| matches!(x, Act::UpdInstall)));
    }

    #[test]
    fn the_start_looks_for_a_new_version_only_when_asked_and_when_the_interval_has_passed() {
        let mut a = app();
        let port = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            l.local_addr().unwrap().port()
        };
        a.settings.updates_api_url = format!("http://127.0.0.1:{port}/latest");
        a.settings.updates_timeout_s = 2;
        // not asked: nothing
        a.upd_start();
        let (busy, checked) = {
            let v = a.upd.lock().unwrap();
            (v.busy, v.checked)
        };
        assert!(!busy && !checked);
        // asked, and never looked before: it looks
        a.settings.updates_at_start = true;
        a.upd_start();
        let waits = |a: &App| {
            for _ in 0..2400 {
                if !a.upd.lock().unwrap().busy {
                    break;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
        };
        waits(&a);
        let checked = a.upd.lock().unwrap().checked;
        assert!(checked);
        // looked a moment ago: it does not look again before the interval
        a.upd.lock().unwrap().checked = false;
        a.settings.updates_last_check = crate::updates::now();
        a.upd_start();
        let (busy, checked) = {
            let v = a.upd.lock().unwrap();
            (v.busy, v.checked)
        };
        assert!(!busy && !checked);
    }

    #[test]
    fn the_main_window_tells_of_a_new_version_only_after_a_look_found_one() {
        let mut a = app();
        let found = |version: &str| crate::updates::Release {
            tag: format!("v{version}"),
            version: version.to_string(),
            notes: Vec::new(),
            page: String::new(),
            package: None,
        };
        // no look yet, and the start does not look unless asked
        a.upd_start();
        assert!(!a.upd.lock().unwrap().busy);
        assert_eq!(a.upd_notice(), None);
        // the version that is running is not news
        a.upd.lock().unwrap().release = Some(found(env!("CARGO_PKG_VERSION")));
        assert_eq!(a.upd_notice(), None);
        a.upd.lock().unwrap().release = Some(found("999.0.0"));
        assert!(a.upd_notice().is_some_and(|n| n.contains("999.0.0")));
        // switched off, or with a window open, nothing is said
        a.show_modal(extra::Modal::Update);
        assert_eq!(a.upd_notice(), None);
        a.modal = None;
        a.act(Act::UpdAllow);
        assert_eq!(a.upd_notice(), None);
    }

    #[test]
    fn no_way_of_starting_a_job_works_while_the_emergency_stop_is_on() {
        let mut a = app();
        a.estop = true;
        // the Start button
        a.act(Act::Start);
        assert!(a.running.is_none());
        // the start of the programs, called by anything else
        a.start_programs(vec![Program::Drill], 0);
        assert!(a.running.is_none());
        assert_eq!(a.message.as_deref(), Some(a.tr(Text::EmergencyStop)));
        // the answer to the summary of a job: the program that starts after it
        a.message = None;
        a.begin_program_with(Program::Drill, 0, true);
        assert!(a.running.is_none());
        assert!(a.message.is_some());
        // the resume of a job that was left: it stays asked and nothing starts
        a.message = None;
        a.resume = Some(crate::recovery::Recovery::default());
        a.act(Act::ResumeContinue);
        assert!(a.running.is_none());
        assert!(a.resume.is_some(), "the question is still there");
        assert!(a.message.is_some());
        // with the stop released the same start works again
        a.estop = false;
        a.resume = None;
        a.act(Act::Start);
        assert!(a.running.is_some() || a.summary_ask.is_some());
        // and pressing the stop while it runs stops it, and nothing starts again until it is released
        a.act(Act::Emergency);
        assert!(a.estop && a.running.is_none());
        a.start_programs(vec![Program::Drill], 0);
        assert!(a.running.is_none());
        a.act(Act::Emergency);
        assert!(!a.estop);
    }

    #[test]
    fn the_measuring_of_the_table_does_not_start_while_the_emergency_stop_is_on() {
        let mut a = app();
        a.estop = true;
        a.level_toggle();
        assert!(!a.level.measuring);
        assert!(a.message.is_some());
        a.estop = false;
        a.level_toggle();
        assert!(a.level.measuring);
        // stopping the measuring is never refused
        a.estop = true;
        a.level_toggle();
        assert!(!a.level.measuring);
    }
}
