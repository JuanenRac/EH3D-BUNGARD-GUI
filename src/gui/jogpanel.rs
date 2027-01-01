// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/jogpanel.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The panel that moves the machine by hand: a floating card with the cross of X and Y and the column of Z, the steps and the speeds, the position of the head
//! (of the machine and of the work), the zeros, home and four places to keep. What it does is in [`crate::jog`], which has no window and is tested on its own; here
//! it is only drawn and the presses are passed to it. The head it moves is the one the plan view and the 3D view draw, and on a real link the orders go to the
//! machine through the jog of the engines of the classic programs (the same the Offset window of DRILLPRO and ROUTEPRO uses).

use super::controls::Icon;
use super::extra::Zone;
use super::*;
use crate::jog::{Axis, Config, Dir, Gate, Jog, Limits, Order, Pos, Refusal, Speed};
use eh3d_drillpro::runner::TeachState;
use std::cell::{Cell, RefCell};

/// The size of the card, in units of the canvas, and where it sits when it is docked.
const W: f32 = 640.0;
const H: f32 = 504.0;
const DOCK: (f32, f32) = (24.0, 96.0);
/// How long a refusal stays on the card, and how long the ring of a press takes to fade, in seconds.
const REFUSAL_S: f32 = 3.0;
const PULSE_S: f32 = 0.35;
/// How long closing the program waits for a moving head to stop, and how long it gives a session that cannot say when it has.
const SHUTDOWN_WAIT: Duration = Duration::from_secs(2);
const SHUTDOWN_GRACE: Duration = Duration::from_millis(300);
/// The width of each of the two columns of the card.
const COL_W: f32 = 296.0;
/// The side of an arrow button and the gap between two of them.
const CELL: f32 = 60.0;
const GAP: f32 = 8.0;

/// The keys that move the head: the arrows across the table (when nothing is chosen in the plan view, which they would move instead) and the page keys in Z.
const ARROW_KEYS: [(egui::Key, Dir); 4] = [
    (egui::Key::ArrowLeft, Dir::XMinus),
    (egui::Key::ArrowRight, Dir::XPlus),
    (egui::Key::ArrowDown, Dir::YMinus),
    (egui::Key::ArrowUp, Dir::YPlus),
];
const PAGE_KEYS: [(egui::Key, Dir); 2] = [
    (egui::Key::PageUp, Dir::ZUp),
    (egui::Key::PageDown, Dir::ZDown),
];

/// What a button of the panel asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum JogAct {
    /// Opens the panel or closes it.
    Toggle,
    /// Docks the panel at its own place or lets it be moved.
    Dock,
    /// Chooses a step of the list.
    Step(usize),
    /// Switches the continuous mode.
    Continuous,
    Speed(Speed),
    /// An axis goes to its zero of the work.
    Zero(Axis),
    /// The place of the head is the zero of the work.
    Origin,
    Home,
    /// The answer of the question that comes before the real machine goes to its origin: yes, go.
    AskYes,
    /// The same question: no, stay where the machine is.
    AskNo,
    /// A press on the question card that is not on a button: nothing happens.
    Noop,
    /// Keeps the place of the head in a slot, or goes to the place kept.
    Save(usize),
    Go(usize),
    Stop,
}

/// What the panel asks before the real machine goes to its origin (the machine never goes there by a press alone).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Ask {
    /// The first move of the panel on a real link: the machine homes before it follows the arrows.
    Begin,
    /// The end of the session: the head is lifted and goes back to the origin. `close` shuts the panel afterwards; `then` is the press that was held back
    /// (the start of a job, leaving the viewer) and is made once the machine is at the origin.
    End { close: bool, then: Option<Act> },
}

/// A start of a job that waits for the head to be back at the origin: the hand session holds the port of the machine until it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum HomeWait {
    /// The program is started (with what it leaves out as done) once the head has arrived.
    Start(Program, usize),
    /// The same for a job whose summary was accepted: the engine is told only once the head has arrived.
    Summary(Program, usize),
}

/// The state of the window part of the panel.
pub(super) struct JogUi {
    pub(super) open: bool,
    pub(super) jog: Jog,
    /// The file the choices and the places are kept in.
    path: PathBuf,
    /// A session of the engine moves the real machine.
    pub(super) live: bool,
    /// The question that waits for a yes or a no before the machine goes to its origin.
    pub(super) ask: Option<Ask>,
    refused: Option<(Refusal, Instant)>,
    /// The top of the card was pressed, so the drag moves the card.
    grab: bool,
    /// The arrow held with the mouse or with the keys.
    mouse: Option<Dir>,
    keys: Option<Dir>,
    /// The last arrow pressed and when, for the ring that fades.
    flash: Option<(Dir, Instant)>,
    /// The arrows as drawn in this frame, and the top of the card.
    rects: RefCell<Vec<(Rect, Dir)>>,
    top: Cell<Option<Rect>>,
}

impl JogUi {
    pub(super) fn new(path: PathBuf) -> JogUi {
        let cfg = Config::load(&path);
        // the travel is set from the machine before the first move
        let jog = Jog::new(cfg, Limits::new(0.0, 0.0, 0.0, 0.0, 0.0));
        JogUi {
            open: false,
            jog,
            path,
            live: false,
            ask: None,
            refused: None,
            grab: false,
            mouse: None,
            keys: None,
            flash: None,
            rects: RefCell::new(Vec::new()),
            top: Cell::new(None),
        }
    }
}

/// Keeps the card in the window, all of it.
fn clamp_panel(p: (f32, f32)) -> (f32, f32) {
    let fit = |v: f32, lo: f32, hi: f32| {
        if v.is_finite() {
            v.clamp(lo, hi.max(lo))
        } else {
            lo
        }
    };
    (fit(p.0, 0.0, design_w() - W), fit(p.1, 66.0, DESIGN_H - H))
}

/// An arrow drawn pointing up and turned to the way of `dir`.
fn arrow(cv: &Cv, cx: f32, cy: f32, s: f32, dir: Dir, c: Color32) {
    let turn = |p: (f32, f32)| -> (f32, f32) {
        let (x, y) = p;
        let (rx, ry) = match dir {
            Dir::YPlus | Dir::ZUp => (x, y),
            Dir::YMinus | Dir::ZDown => (x, -y),
            Dir::XPlus => (-y, x),
            Dir::XMinus => (y, -x),
        };
        (cx + rx * s, cy + ry * s)
    };
    let head = [(0.0, -1.0), (-0.85, 0.0), (0.85, 0.0)].map(turn);
    let stem = [(-0.3, 0.0), (0.3, 0.0), (0.3, 0.9), (-0.3, 0.9)].map(turn);
    cv.poly(&head, c, Stroke::NONE);
    cv.poly(&stem, c, Stroke::NONE);
}

fn axis_letter(i: usize) -> &'static str {
    ["X", "Y", "Z"][i.min(2)]
}

impl App {
    // ------------------------------------------------------------------------------------------------------------------ what the views show

    /// Where the panel has put the head (X, Y, Z in mm, Z downwards) while it moves the machine by hand; the plan view and the 3D view draw this in place of the
    /// head of the job.
    pub(super) fn jog_head(&self) -> Option<(f64, f64, f64)> {
        let ui = &self.jog_ui;
        if !ui.open || self.running.is_some() || !ui.jog.touched() {
            return None;
        }
        let s = ui.jog.shown();
        Some((s.x, s.y, s.z))
    }

    fn jog_gate(&self) -> Gate {
        Gate {
            job_running: self.job_busy(),
            estop: self.estop,
        }
    }

    /// How deep the surface of the board is below the home position, in mm (the same the 3D view draws the tool over).
    pub(super) fn jog_board_z(&self) -> f64 {
        self.drill
            .engine
            .settings()
            // the limit of the way down is the surface the settings give; without settings the head does not go down
            .map_or(0.0, |m| {
                (m.z_max_depth_mm - m.base_mm - m.board_mm).max(0.0)
            })
    }

    /// The travel of the machine as the table and the board are now.
    fn jog_sync(&mut self) {
        let cfg = self.jog_ui.jog.config();
        let limits = Limits::new(
            self.table.width_mm,
            self.table.depth_mm,
            self.jog_board_z(),
            cfg.clearance_mm,
            cfg.below_board_mm,
        );
        if limits != self.jog_ui.jog.limits() {
            self.jog_ui.jog.set_limits(limits);
        }
    }

    fn jog_save(&mut self) {
        if self.restart_blocks() {
            return;
        }
        let cfg = self.jog_ui.jog.config_to_save();
        if let Err(e) = cfg.save(&self.jog_ui.path) {
            self.message = Some(format!("{}: {e}", self.jog_ui.path.display()));
        }
    }

    fn jog_refuse(&mut self, r: Refusal) {
        self.jog_ui.refused = Some((r, Instant::now()));
    }

    pub(super) fn jog_panel_pos(&self) -> (f32, f32) {
        if self.jog_ui.jog.docked() {
            DOCK
        } else {
            clamp_panel(self.jog_ui.jog.panel())
        }
    }

    // ------------------------------------------------------------------------------------------------------------------ the real machine

    /// The person said yes to the first move: on a real link the engine starts its session (the machine goes home, where the panel starts counting).
    /// Nothing else starts it: a press, a key or the opening of the panel only asks.
    fn jog_start_session(&mut self) {
        if self.conn.is_real() && !self.jog_ui.live {
            self.jog_ui.jog.park();
            self.drill.engine.teach_begin();
            self.jog_ui.live = true;
        }
    }

    /// Asks before the machine goes to its origin, and drops what was held with the pointer or the keys. A question already waiting stays as it is.
    fn jog_ask(&mut self, ask: Ask) {
        self.jog_ui.jog.release();
        self.jog_ui.mouse = None;
        self.jog_ui.keys = None;
        self.jog_ui.flash = None;
        if self.jog_ui.ask.is_none() {
            self.jog_ui.ask = Some(ask);
        }
    }

    /// A press that would end a session of a real machine (a job starts, the viewer is left) is held back and asked first, because the end of the session
    /// takes the head to the origin. True when the press was held back.
    pub(super) fn jog_guard(&mut self, a: Act) -> bool {
        if self.jog_ui.live && matches!(a, Act::Start | Act::Back) {
            self.jog_ask(Ask::End {
                close: false,
                then: Some(a),
            });
            return true;
        }
        false
    }

    /// The answer of the question.
    fn jog_answer(&mut self, yes: bool) {
        let Some(ask) = self.jog_ui.ask.take() else {
            return;
        };
        // while the quality check looks at the board a yes would move the head: the question stays up (a no is always taken)
        if yes && !self.estop && self.insp.running {
            self.check_refused();
            self.jog_ui.ask = Some(ask);
            return;
        }
        // a yes given while the emergency stop is on moves nothing
        if !yes || self.estop {
            return;
        }
        match ask {
            Ask::Begin => self.jog_start_session(),
            Ask::End { close, then } => {
                if close {
                    self.jog_ui.open = false;
                }
                self.jog_yield();
                if let Some(a) = then {
                    self.act(a);
                }
            }
        }
    }

    /// Holds a start back while the hand session is not over, and ends one that is still live. True when the start was held back; [`App::home_tick`] makes it
    /// once the head is at the origin.
    pub(super) fn hold_for_home(&mut self, wait: HomeWait) -> bool {
        if self.jog_ui.live {
            self.jog_yield();
        }
        if !matches!(
            self.drill.engine.teach_state(),
            Some(TeachState::Homing | TeachState::Ready)
        ) {
            return false;
        }
        crate::applog::info("job", "the start waits for the head to reach the origin");
        self.home_wait = Some(wait);
        self.message = Some(crate::jog_text::waiting_origin(self.lang).to_string());
        true
    }

    /// Once a frame: the start that waits is made when the session says the head is home, and dropped when the session failed or was cut.
    pub(super) fn home_tick(&mut self) {
        let Some(wait) = self.home_wait else {
            return;
        };
        match self.drill.engine.teach_state() {
            Some(TeachState::Homing | TeachState::Ready) => {}
            Some(TeachState::Finished) => {
                self.home_wait = None;
                self.message = None;
                match wait {
                    HomeWait::Start(p, skip) => self.begin_program(p, skip),
                    HomeWait::Summary(p, skip) => {
                        self.side_mut(p).engine.accept_summary();
                        self.begin_program_with(p, skip, true);
                    }
                }
            }
            Some(TeachState::Failed(e)) => {
                self.stop_job();
                self.message = Some(e);
            }
            None => self.stop_job(),
        }
    }

    /// The orders of one press go to the engine in mils, which is the unit of its jog (what a mil leaves over goes on to the next order). The first is sent
    /// only when the machine is free, so that a move is never added behind one that is still running; `before` is the panel as it was before the press.
    fn jog_send(&mut self, before: Jog, orders: Vec<Order>, live: bool) {
        if !live {
            return;
        }
        let moves: Vec<(i32, i32, i32)> = orders
            .into_iter()
            .map(|o| self.jog_ui.jog.mils_of(o))
            .filter(|m| *m != (0, 0, 0))
            .collect();
        let engine = &mut self.drill.engine;
        let sent = send_one_press(&moves, |(x, y, z), first| {
            if first {
                engine.jog_now(x, y, z)
            } else {
                engine.jog(x, y, z);
                true
            }
        });
        if !sent {
            self.jog_ui.jog = before;
        }
    }

    /// Lets go of the machine: the session of a real link ends (the head goes home) and the views take their own head back.
    pub(super) fn jog_yield(&mut self) {
        if self.jog_ui.live {
            self.drill.engine.teach_end();
            self.jog_ui.live = false;
        }
        self.jog_ui.mouse = None;
        self.jog_ui.keys = None;
        self.jog_ui.jog.park();
    }

    /// Cuts the hand session of the machine at once: the reference run, the moves still waiting and the way home stop, and the machine does not go on by
    /// itself. The engine has no call for this, but a session it lets go of is cancelled (the machine is stopped and nothing queued runs), and it lets go of
    /// its session when one is begun on the simulator.
    pub(super) fn jog_abort(&mut self) {
        if self.drill.engine.teach_state().is_none() {
            // no session in the engine: there is none to call alive
            self.jog_ui.live = false;
            return;
        }
        let connection = self.drill.engine.connection();
        let mut simulator = connection.clone();
        simulator.kind = LinkKind::Demo;
        self.drill.engine.set_connection(simulator);
        self.drill.engine.teach_begin();
        self.drill.engine.set_connection(connection);
        self.jog_ui.live = false;
        self.jog_ui.ask = None;
        self.jog_ui.mouse = None;
        self.jog_ui.keys = None;
        self.jog_ui.jog.park();
    }

    /// [`App::jog_abort`] when the hand session is not over (the reference run, a move, the way home or a head at rest with the drivers on). The way home goes
    /// on after the panel has let go of the session, and it must still be stopped by Esc and by the Stop button.
    pub(crate) fn jog_stop_moving(&mut self) {
        if matches!(
            self.drill.engine.teach_state(),
            Some(TeachState::Homing | TeachState::Ready)
        ) {
            self.jog_abort();
        }
    }

    /// The program is going away: the thread of the hand session dies with it, so the stop has to be on its way to the machine before that.
    pub(super) fn jog_shutdown(&mut self) {
        if self.drill.engine.teach_stop() {
            // a head that was moving: wait until the session says it is over, but never for long
            let began = Instant::now();
            while matches!(
                self.drill.engine.teach_state(),
                Some(TeachState::Homing | TeachState::Ready)
            ) && began.elapsed() < SHUTDOWN_WAIT
            {
                std::thread::sleep(Duration::from_millis(10));
            }
        } else if matches!(
            self.drill.engine.teach_state(),
            Some(TeachState::Homing | TeachState::Ready)
        ) {
            // on its way home or at rest: the engine only tells the session to stop, so it is given a moment to do it
            self.jog_abort();
            std::thread::sleep(SHUTDOWN_GRACE);
        }
    }

    // ------------------------------------------------------------------------------------------------------------------ the presses

    /// Lets go of every arrow held with the pointer or with the keys.
    fn jog_let_go(&mut self) {
        self.jog_ui.mouse = None;
        self.jog_ui.keys = None;
        self.jog_ui.jog.release();
    }

    /// An arrow (pressed once, repeated by the keyboard or held) never leaves moves waiting on the real machine: a stretch the head is not free to take is not
    /// sent and the panel stays where it was, so that letting go stops the head at the end of the stretch it is on. `before` is the panel as it was before the
    /// move.
    fn jog_send_arrow(&mut self, before: Jog, orders: Vec<Order>, live: bool) {
        let Some(&first) = orders.first() else {
            return;
        };
        if !live {
            return;
        }
        // the stretches of one frame go the same way, so they are one move
        let whole = orders.iter().skip(1).fold(first, |a, o| Order {
            dx: a.dx + o.dx,
            dy: a.dy + o.dy,
            dz: a.dz + o.dz,
            feed: a.feed,
        });
        let (x, y, z) = self.jog_ui.jog.mils_of(whole);
        if (x, y, z) != (0, 0, 0) && !self.drill.engine.jog_now(x, y, z) {
            self.jog_ui.jog = before;
        }
    }

    /// Runs a move of the panel: refused with a word when a job runs or the emergency stop is on, or when the travel says no; otherwise sent.
    fn jog_do(
        &mut self,
        arrow: bool,
        f: impl FnOnce(&mut Jog, Gate) -> Result<Vec<Order>, Refusal>,
    ) {
        self.jog_sync();
        let gate = self.jog_gate();
        if gate.estop || gate.job_running {
            self.jog_ui.jog.release();
            self.jog_refuse(if gate.estop {
                Refusal::Estop
            } else {
                Refusal::Job
            });
            return;
        }
        // the verdict is about the board with the head where it is: no move by hand until it is given (a stop does not come through here)
        if self.check_refused() {
            self.jog_ui.jog.release();
            return;
        }
        if self.jog_ui.ask.is_some() {
            // a question waits: no press moves anything until it is answered
            self.jog_ui.jog.release();
            return;
        }
        if self.conn.is_real() && !self.jog_ui.live {
            // the first move of a real machine: it would go to its origin before it follows the press, so the press is only a question
            self.jog_ask(Ask::Begin);
            return;
        }
        let live = self.conn.is_real();
        if live && self.drill.engine.teach_state() != Some(TeachState::Ready) {
            // the reference run is not over: a move pressed now would wait and run later, when nobody expects it
            self.jog_ui.jog.release();
            return;
        }
        let before = self.jog_ui.jog.clone();
        match f(&mut self.jog_ui.jog, gate) {
            Ok(orders) if arrow => self.jog_send_arrow(before, orders, live),
            Ok(orders) => self.jog_send(before, orders, live),
            Err(r) => self.jog_refuse(r),
        }
    }

    pub(super) fn jog_press(&mut self, dir: Dir) {
        self.jog_ui.flash = Some((dir, Instant::now()));
        self.jog_do(true, |j, g| j.press(dir, g));
    }

    fn jog_stop(&mut self) {
        let live = self.jog_ui.live;
        self.jog_ui.jog.stop(live);
        self.jog_ui.mouse = None;
        self.jog_ui.keys = None;
        // on the real machine a stop also drops what was already sent to the session
        self.jog_abort();
    }

    pub(super) fn jog_act(&mut self, a: JogAct) {
        self.jog_sync();
        match a {
            JogAct::Toggle => {
                if self.jog_ui.ask.is_some() {
                    // the question first
                } else if self.jog_ui.open && self.jog_ui.live {
                    // closing the panel sends the head home: asked first
                    self.jog_ask(Ask::End {
                        close: true,
                        then: None,
                    });
                } else if self.jog_ui.open {
                    self.jog_ui.open = false;
                    self.jog_yield();
                } else {
                    self.jog_ui.open = true;
                }
            }
            JogAct::Dock => {
                let on = !self.jog_ui.jog.docked();
                self.jog_ui.jog.set_docked(on);
                self.jog_save();
            }
            JogAct::Step(i) => {
                self.jog_ui.jog.set_step(i);
                self.jog_save();
            }
            JogAct::Continuous => {
                let on = !self.jog_ui.jog.continuous();
                self.jog_ui.jog.set_continuous(on);
                self.jog_save();
            }
            // the engine of a real machine takes no speed for a move by hand: none is offered as if it did
            JogAct::Speed(_) if self.conn.is_real() => {
                self.message = Some(crate::care_text::speed_is_the_machines(self.lang).to_string());
            }
            JogAct::Speed(s) => {
                self.jog_ui.jog.set_speed(s);
                self.jog_save();
            }
            JogAct::Zero(axis) => self.jog_do(false, |j, g| j.go_zero(axis, g)),
            JogAct::Home => self.jog_do(false, |j, g| j.home(g)),
            JogAct::Go(i) => self.jog_do(false, |j, g| j.goto_slot(i, g)),
            JogAct::Origin | JogAct::Save(_) => {
                // a place is only taken where the head is: not while a job moves it
                if self.job_busy() {
                    self.jog_refuse(Refusal::Job);
                    return;
                }
                // nor while a move by hand is still running: the panel is already where that move ends, not where the head is
                if self.jog_ui.live && !self.drill.engine.jog_now(0, 0, 0) {
                    return;
                }
                match a {
                    JogAct::Save(i) => self.jog_ui.jog.save_slot(i),
                    _ => self.jog_ui.jog.set_origin_here(),
                }
                self.jog_save();
            }
            JogAct::Stop => self.jog_stop(),
            JogAct::AskYes => self.jog_answer(true),
            JogAct::AskNo => self.jog_answer(false),
            JogAct::Noop => {}
        }
    }

    /// The card is dragged by its top (a press anywhere else on it moves nothing).
    pub(super) fn jog_drag(&mut self, d: (f32, f32)) {
        if !self.jog_ui.grab || self.jog_ui.jog.docked() {
            return;
        }
        let (x, y) = self.jog_panel_pos();
        self.jog_ui.jog.set_panel(clamp_panel((x + d.0, y + d.1)));
    }

    // ------------------------------------------------------------------------------------------------------------------ the pointer and the keys

    /// A press on an arrow moves at once (and, in the continuous mode, holds until the button is let go); a press on the top of the card takes the card.
    fn jog_pointer(&mut self, ctx: &egui::Context) {
        let (pressed, down, pos) = ctx.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.hover_pos(),
            )
        });
        if self.modal.is_some() {
            self.jog_ui.grab = false;
            if self.jog_ui.mouse.take().is_some() {
                self.jog_ui.jog.release();
            }
            return;
        }
        if let (true, Some(p)) = (pressed, pos) {
            if self.jog_ui.top.get().is_some_and(|r| r.contains(p)) {
                self.jog_ui.grab = true;
            } else {
                let hit = self
                    .jog_ui
                    .rects
                    .borrow()
                    .iter()
                    .find(|(r, _)| r.contains(p))
                    .map(|(_, d)| *d);
                if let Some(d) = hit {
                    self.jog_ui.mouse = Some(d);
                    self.jog_press(d);
                }
            }
        }
        if !down {
            if self.jog_ui.grab {
                self.jog_ui.grab = false;
                self.jog_save();
            }
            if self.jog_ui.mouse.take().is_some() {
                self.jog_ui.jog.release();
            }
        }
        // a held arrow is held only while the pointer is on it: it slid off, or left the window
        if let Some(d) = self.jog_ui.mouse {
            let on_it = pos.is_some_and(|p| {
                self.jog_ui
                    .rects
                    .borrow()
                    .iter()
                    .any(|(r, at)| *at == d && r.contains(p))
            });
            if !on_it {
                self.jog_ui.mouse = None;
                self.jog_ui.jog.release();
            }
        }
    }

    /// The panel holds a hand session and no move of it is still on its way.
    pub(super) fn hand_at_rest(&self) -> bool {
        self.jog_ui.live && !self.jog_ui.jog.busy()
    }

    /// The name of the panel with the key that opens and closes it, for the buttons and their notes.
    pub(super) fn jog_label(&self) -> String {
        format!("{} [J]", self.tr(Text::JogTitle))
    }

    /// J opens and closes the panel, in the viewer, when no window or text box has the keyboard (with no link to the machine too: the head then
    /// moves on the screen only).
    pub(super) fn jog_hotkey(&mut self, ctx: &egui::Context) {
        let free = self.screen == Screen::Viewer
            && self.modal.is_none()
            && self.edit.is_none()
            && !ctx.egui_wants_keyboard_input();
        let pressed =
            ctx.input(|i| i.key_pressed(egui::Key::J) && !i.modifiers.command && !i.modifiers.alt);
        if free && pressed {
            self.act(Act::Jog(JogAct::Toggle));
        }
    }

    /// The keys, while the panel is open and nothing else wants them: Esc stops (before it closes anything), the arrows and the page keys move, + and - change the step.
    pub(super) fn jog_keys(&mut self, ctx: &egui::Context) {
        let free = self.jog_ui.open
            && self.screen == Screen::Viewer
            && self.modal.is_none()
            && self.edit.is_none()
            && !ctx.egui_wants_keyboard_input();
        if !free {
            if self.jog_ui.keys.take().is_some() {
                self.jog_ui.jog.release();
            }
            return;
        }
        if self.jog_ui.ask.is_some() {
            // the question has the keys: Esc answers no, nothing else moves
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                self.jog_answer(false);
                // one press answers no and stops what is moving
                if self.jog_ui.jog.busy() || self.jog_ui.live {
                    self.jog_stop();
                }
            }
            return;
        }
        // a live session takes Esc too: the picture of the head may have arrived while the machine is still on its way
        let busy = self.jog_ui.jog.busy() || self.jog_ui.live;
        if busy && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.jog_stop();
            return;
        }
        // the arrows move what is chosen in the plan view when something is chosen
        let arrows = self.selection_count() == 0;
        let (pressed, down, plus, minus) = ctx.input(|i| {
            let mut pressed: Vec<Dir> = Vec::new();
            let mut down: Vec<Dir> = Vec::new();
            if !i.modifiers.command && !i.modifiers.alt {
                let arrow_keys: &[(egui::Key, Dir)] = if arrows { &ARROW_KEYS } else { &[] };
                for &(key, dir) in arrow_keys.iter().chain(PAGE_KEYS.iter()) {
                    if i.key_pressed(key) {
                        pressed.push(dir);
                    }
                    if i.key_down(key) {
                        down.push(dir);
                    }
                }
            }
            (
                pressed,
                down,
                i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals),
                i.key_pressed(egui::Key::Minus),
            )
        });
        for dir in pressed {
            if !self.jog_ui.jog.continuous() {
                // a key that repeats repeats the step
                self.jog_press(dir);
            } else if self.jog_ui.jog.held().is_none() {
                self.jog_ui.keys = Some(dir);
                self.jog_press(dir);
            }
        }
        if let Some(k) = self.jog_ui.keys {
            if !down.contains(&k) {
                self.jog_ui.keys = None;
                self.jog_ui.jog.release();
            }
        }
        if plus {
            self.jog_ui.jog.step_up();
            self.jog_save();
        }
        if minus {
            self.jog_ui.jog.step_down();
            self.jog_save();
        }
    }

    /// Once a frame: the stretches of a held arrow, the picture of the head on its way, the state of the link.
    pub(super) fn jog_tick(&mut self, ctx: &egui::Context) {
        if self.job_busy() || (self.jog_ui.open && self.screen != Screen::Viewer) {
            // a job moves the machine now, or the viewer was left: the panel lets go of it
            self.jog_ui.ask = None;
            if self.jog_ui.open && self.screen != Screen::Viewer {
                self.jog_ui.open = false;
            }
            if self.jog_ui.live || self.jog_ui.jog.touched() {
                self.jog_yield();
            }
            return;
        }
        if !self.jog_ui.open {
            return;
        }
        self.jog_sync();
        let dt = f64::from(ctx.input(|i| i.stable_dt)).min(0.25);
        // a window that lost the keyboard or was minimised may never see the button or the key come up
        let away = ctx.input(|i| {
            i.viewport().focused == Some(false)
                || i.viewport().minimized == Some(true)
                || i.events
                    .iter()
                    .any(|e| matches!(e, egui::Event::WindowFocused(false)))
        });
        if away {
            self.jog_ui.grab = false;
            self.jog_let_go();
        } else if self.jog_ui.ask.is_none() {
            self.jog_pointer(ctx);
            // an arrow held since before the quality check takes no more stretches
            if self.insp.running {
                self.jog_ui.keys = None;
                self.jog_ui.jog.release();
            }
            let (gate, live) = (self.jog_gate(), self.jog_ui.live);
            let before = self.jog_ui.jog.clone();
            match self.jog_ui.jog.tick(dt, gate) {
                Ok(orders) => self.jog_send_arrow(before, orders, live),
                Err(r) => self.jog_refuse(r),
            }
        }
        self.jog_ui.jog.advance(dt);
        if self.jog_ui.live {
            if !self.conn.is_real() {
                self.jog_ui.live = false;
                self.drill.engine.teach_end();
            } else if let Some(TeachState::Failed(e)) = self.drill.engine.teach_state() {
                // the link did not hold: the person is told and the panel starts again from home with the next press
                self.message = Some(e);
                self.jog_ui.live = false;
                self.drill.engine.teach_end();
                self.jog_ui.jog.park();
            }
        }
        if self.jog_ui.jog.busy() || self.jog_ui.flash.is_some() {
            ctx.request_repaint();
        }
    }

    // ------------------------------------------------------------------------------------------------------------------ drawing

    /// One arrow of the panel: a raised button that sinks while it is pressed or held, with a ring that spreads and fades when it fires.
    fn paint_dir(&self, cv: &mut Cv, x: f32, y: f32, dir: Dir, blocked: bool) {
        let t = cv.t.clone();
        let rect = cv.rect(x, y, CELL, CELL);
        let (hover, down) = cv.touch(rect);
        let held = self.jog_ui.jog.held() == Some(dir);
        let pressed = !blocked && (down || held);
        let hover = hover && !blocked;
        let r = if t.corner == Corner::Square {
            0.0
        } else {
            12.0 * cv.u
        };
        let base = if pressed {
            shade(col(t.accent), 0.85)
        } else {
            col(t.panel_raised)
        };
        cv.raised(rect, r, base, hover, pressed);
        let ink = if blocked {
            alpha(col(t.text), 90)
        } else if pressed {
            col(t.background.0)
        } else if hover {
            Color32::WHITE
        } else {
            col(t.accent)
        };
        let dy = if pressed { 1.8 } else { 0.0 };
        arrow(cv, x + CELL / 2.0, y + CELL / 2.0 + dy, 17.0, dir, ink);
        if let (Some((d, at)), true) = (self.jog_ui.flash, self.animate) {
            let age = at.elapsed().as_secs_f32();
            if d == dir && age < PULSE_S {
                let k = age / PULSE_S;
                let grow = (2.0 + 14.0 * k) * cv.u;
                cv.p.rect_stroke(
                    rect.expand(grow),
                    r + grow,
                    Stroke::new(2.0 * cv.u, alpha(col(t.accent), ((1.0 - k) * 180.0) as u8)),
                    StrokeKind::Outside,
                );
            }
        }
        self.jog_ui.rects.borrow_mut().push((rect, dir));
    }

    /// A readout of the three axes: a label above and the three numbers in a sunk box.
    fn paint_readout(&self, cv: &mut Cv, x: f32, y: f32, label: Text, p: Pos) {
        let t = cv.t.clone();
        cv.text(
            x,
            y + 12.0,
            Align2::LEFT_BOTTOM,
            &self.tr(label).to_uppercase(),
            11.0,
            col(t.dim),
        );
        cv.sunk(
            cv.rect(x, y + 16.0, COL_W, 38.0),
            8.0 * cv.u,
            col(t.panel_raised),
            false,
        );
        for (i, v) in [p.x, p.y, p.z].into_iter().enumerate() {
            let cx = x + 4.0 + i as f32 * 98.0;
            cv.text(
                cx,
                y + 44.0,
                Align2::LEFT_BOTTOM,
                axis_letter(i),
                12.0,
                col(t.accent),
            );
            cv.text_fit(
                cx + 14.0,
                y + 45.0,
                Align2::LEFT_BOTTOM,
                &format!("{v:.2}"),
                20.0,
                col(t.text),
                76.0,
            );
        }
    }

    pub(super) fn paint_jog(&self, cv: &mut Cv) {
        let ui = &self.jog_ui;
        ui.rects.borrow_mut().clear();
        ui.top.set(None);
        if !ui.open || self.screen != Screen::Viewer {
            return;
        }
        let t = cv.t.clone();
        let j = &ui.jog;
        let (px, py) = self.jog_panel_pos();
        let gate = self.jog_gate();
        let blocked = gate.job_running || gate.estop;
        cv.card(px, py, W, H, true, None);
        ui.top.set(Some(cv.rect(px, py, W - 100.0, 44.0)));
        cv.zones.push((cv.rect(px, py, W, H), Zone::Jog));

        // ---- the top: the picture, the name, the dock and the close buttons
        cv.draw_icon(px + 26.0, py + 24.0, 22.0, Icon::Jog, col(t.accent));
        cv.title(px + 46.0, py + 30.0, self.tr(Text::JogTitle));
        let docked = j.docked();
        cv.chip(
            px + W - 84.0,
            py + 8.0,
            34.0,
            28.0,
            "",
            docked,
            Act::Jog(JogAct::Dock),
        );
        let pin = if docked {
            col(t.background.0)
        } else {
            col(t.text)
        };
        let (pcx, pcy) = (px + W - 67.0, py + 22.0);
        cv.p.circle_filled(cv.pt(pcx, pcy - 4.0), 4.0 * cv.u, pin);
        cv.line((pcx - 5.0, pcy + 1.0), (pcx + 5.0, pcy + 1.0), 2.0, pin);
        cv.line((pcx, pcy + 1.0), (pcx, pcy + 9.0), 2.0, pin);
        cv.chip(
            px + W - 44.0,
            py + 8.0,
            34.0,
            28.0,
            "",
            false,
            Act::Jog(JogAct::Toggle),
        );
        let (ccx, ccy) = (px + W - 27.0, py + 22.0);
        cv.line(
            (ccx - 6.0, ccy - 6.0),
            (ccx + 6.0, ccy + 6.0),
            2.2,
            col(t.text),
        );
        cv.line(
            (ccx - 6.0, ccy + 6.0),
            (ccx + 6.0, ccy - 6.0),
            2.2,
            col(t.text),
        );

        // ---- the left column: where the head is, the zeros, home, the cross and Z
        let x0 = px + 16.0;
        let s = j.shown();
        let o = j.origin();
        self.paint_readout(cv, x0, py + 54.0, Text::JogMachine, s);
        let work = Pos {
            x: s.x - o.x,
            y: s.y - o.y,
            z: s.z - o.z,
        };
        self.paint_readout(cv, x0, py + 114.0, Text::JogWork, work);
        for (i, axis) in [Axis::X, Axis::Y, Axis::Z].into_iter().enumerate() {
            cv.chip(
                x0 + i as f32 * 102.0,
                py + 178.0,
                92.0,
                28.0,
                &format!("{} {}0", self.tr(Text::JogGo), axis_letter(i)),
                false,
                Act::Jog(JogAct::Zero(axis)),
            );
        }
        cv.chip(
            x0,
            py + 214.0,
            COL_W,
            30.0,
            self.tr(Text::JogHome),
            false,
            Act::Jog(JogAct::Home),
        );
        let (gx, gy) = (x0 + 8.0, py + 254.0);
        let step = CELL + GAP;
        for (r, c, dir) in [
            (0.0, 1.0, Dir::YPlus),
            (1.0, 0.0, Dir::XMinus),
            (1.0, 2.0, Dir::XPlus),
            (2.0, 1.0, Dir::YMinus),
        ] {
            self.paint_dir(cv, gx + c * step, gy + r * step, dir, blocked);
        }
        // the stop at the middle of the cross
        {
            let (sx, sy) = (gx + step, gy + step);
            let rect = cv.rect(sx, sy, CELL, CELL);
            let (hover, down) = cv.touch(rect);
            cv.raised(
                rect,
                CELL / 2.0 * cv.u,
                shade(col(t.danger), if down { 0.7 } else { 0.9 }),
                hover,
                down,
            );
            cv.draw_icon(
                sx + CELL / 2.0,
                sy + CELL / 2.0 + if down { 1.8 } else { 0.0 },
                22.0,
                Icon::Stop,
                Color32::WHITE,
            );
            cv.hits.push((rect, Act::Jog(JogAct::Stop)));
        }
        // the column of Z: up, the name of the axis, down
        let zx = gx + 3.0 * step + 8.0;
        self.paint_dir(cv, zx, gy, Dir::ZUp, blocked);
        cv.sunk(
            cv.rect(zx, gy + step, CELL, CELL),
            10.0 * cv.u,
            col(t.panel_raised),
            false,
        );
        cv.text(
            zx + CELL / 2.0,
            gy + step + CELL / 2.0,
            Align2::CENTER_CENTER,
            axis_letter(2),
            26.0,
            col(t.accent),
        );
        self.paint_dir(cv, zx, gy + 2.0 * step, Dir::ZDown, blocked);

        // ---- the right column: the step, the mode, the speed, the zero of the work, the places kept
        let x1 = px + 16.0 + COL_W + 16.0;
        cv.text(
            x1,
            py + 66.0,
            Align2::LEFT_BOTTOM,
            &self.tr(Text::JogStep).to_uppercase(),
            11.0,
            col(t.dim),
        );
        cv.text(
            x1 + COL_W,
            py + 66.0,
            Align2::RIGHT_BOTTOM,
            &format!("{} mm", crate::jog::number(j.step_mm())),
            12.0,
            col(t.dim),
        );
        let n = j.steps().len().max(1) as f32;
        let chip_w = (COL_W - 6.0 * (n - 1.0)) / n;
        for (i, s) in j.steps().iter().enumerate() {
            cv.chip(
                x1 + i as f32 * (chip_w + 6.0),
                py + 72.0,
                chip_w,
                32.0,
                &crate::jog::number(*s),
                i == j.step_index(),
                Act::Jog(JogAct::Step(i)),
            );
        }
        cv.chip(
            x1,
            py + 112.0,
            COL_W,
            30.0,
            self.tr(Text::JogContinuous),
            j.continuous(),
            Act::Jog(JogAct::Continuous),
        );
        cv.text(
            x1,
            py + 160.0,
            Align2::LEFT_BOTTOM,
            &self.tr(Text::JogSpeed).to_uppercase(),
            11.0,
            col(t.dim),
        );
        cv.text(
            x1 + COL_W,
            py + 160.0,
            Align2::RIGHT_BOTTOM,
            &format!("{} mm/min", crate::jog::number(j.feed())),
            12.0,
            col(t.dim),
        );
        let speed_w = (COL_W - 12.0) / 3.0;
        for (i, (sp, word)) in [
            (Speed::Slow, Text::JogSlow),
            (Speed::Medium, Text::JogMedium),
            (Speed::Fast, Text::JogFast),
        ]
        .into_iter()
        .enumerate()
        {
            cv.chip(
                x1 + i as f32 * (speed_w + 6.0),
                py + 166.0,
                speed_w,
                32.0,
                self.tr(word),
                j.speed() == sp,
                Act::Jog(JogAct::Speed(sp)),
            );
        }
        cv.chip(
            x1,
            py + 208.0,
            COL_W,
            32.0,
            self.tr(Text::JogSetOrigin),
            false,
            Act::Jog(JogAct::Origin),
        );
        cv.text(
            x1,
            py + 262.0,
            Align2::LEFT_BOTTOM,
            &self.tr(Text::JogSaved).to_uppercase(),
            11.0,
            col(t.dim),
        );
        for i in 0..crate::jog::SLOTS {
            let y = py + 270.0 + i as f32 * 38.0;
            cv.p.circle_stroke(
                cv.pt(x1 + 12.0, y + 17.0),
                11.0 * cv.u,
                Stroke::new(1.4 * cv.u, col(t.accent)),
            );
            cv.text(
                x1 + 12.0,
                y + 17.0,
                Align2::CENTER_CENTER,
                &(i + 1).to_string(),
                13.0,
                col(t.text),
            );
            match j.slot(i) {
                Some(p) => {
                    cv.text_fit(
                        x1 + 30.0,
                        y + 16.0,
                        Align2::LEFT_BOTTOM,
                        &format!("X {:.1}  Y {:.1}", p.x, p.y),
                        12.0,
                        col(t.text),
                        104.0,
                    );
                    cv.text_fit(
                        x1 + 30.0,
                        y + 31.0,
                        Align2::LEFT_BOTTOM,
                        &format!("Z {:.1}", p.z),
                        12.0,
                        col(t.dim),
                        104.0,
                    );
                }
                None => {
                    cv.text(
                        x1 + 30.0,
                        y + 22.0,
                        Align2::LEFT_BOTTOM,
                        "-",
                        14.0,
                        col(t.dim),
                    );
                }
            }
            cv.chip(
                x1 + 140.0,
                y,
                70.0,
                34.0,
                self.tr(Text::JogGo),
                false,
                Act::Jog(JogAct::Go(i)),
            );
            cv.chip(
                x1 + 214.0,
                y,
                82.0,
                34.0,
                self.tr(Text::JogSave),
                false,
                Act::Jog(JogAct::Save(i)),
            );
        }

        // ---- the foot: why nothing moves, whether the machine is real, the keys
        let why = if gate.estop {
            Some(Text::JogBusyStop)
        } else if gate.job_running {
            Some(Text::JogBusyJob)
        } else {
            ui.refused
                .filter(|(_, at)| at.elapsed().as_secs_f32() < REFUSAL_S)
                .map(|(r, _)| match r {
                    Refusal::Job => Text::JogBusyJob,
                    Refusal::Estop => Text::JogBusyStop,
                    Refusal::Limit => Text::JogLimit,
                    Refusal::RaiseZ => Text::JogRaiseZ,
                })
        };
        if let Some(w) = why {
            cv.text_fit(
                px + 20.0,
                py + H - 36.0,
                Align2::LEFT_BOTTOM,
                self.tr(w),
                14.0,
                if blocked { col(t.danger) } else { col(t.warn) },
                W - 40.0,
            );
        }
        let real = self.conn.is_real();
        cv.p.circle_filled(
            cv.pt(px + 24.0, py + H - 19.0),
            4.0 * cv.u,
            if real { col(t.ok) } else { col(t.dim) },
        );
        cv.text_fit(
            px + 36.0,
            py + H - 14.0,
            Align2::LEFT_BOTTOM,
            self.tr(if real { Text::JogLive } else { Text::JogDemo }),
            12.0,
            col(t.dim),
            220.0,
        );
        cv.text(
            px + W - 20.0,
            py + H - 14.0,
            Align2::RIGHT_BOTTOM,
            &format!("{}   {}   {}", "PgUp/PgDn", "+ / -", "Esc"),
            12.0,
            col(t.dim),
        );

        // ---- the question that comes before the real machine goes to its origin: over everything else on the card, and the card under it takes no press
        if let Some(ask) = ui.ask {
            cv.hits
                .push((cv.rect(px, py, W, H), Act::Jog(JogAct::Noop)));
            let (qx, qy, qw, qh) = (px + 40.0, py + 120.0, W - 80.0, 250.0);
            cv.card(qx, qy, qw, qh, true, None);
            cv.hits
                .push((cv.rect(qx, qy, qw, qh), Act::Jog(JogAct::Noop)));
            let words = match ask {
                Ask::Begin => crate::jog_text::ask_begin(self.lang),
                Ask::End { .. } => crate::jog_text::ask_end(self.lang),
            };
            for (i, l) in super::extra::wrap(words, 48).iter().take(5).enumerate() {
                cv.text_fit(
                    qx + 24.0,
                    qy + 44.0 + i as f32 * 26.0,
                    Align2::LEFT_BOTTOM,
                    l,
                    18.0,
                    col(t.warn),
                    qw - 48.0,
                );
            }
            cv.chip(
                qx + 24.0,
                qy + qh - 66.0,
                qw / 2.0 - 32.0,
                46.0,
                crate::jog_text::yes(self.lang),
                true,
                Act::Jog(JogAct::AskYes),
            );
            cv.chip(
                qx + qw / 2.0 + 8.0,
                qy + qh - 66.0,
                qw / 2.0 - 32.0,
                46.0,
                crate::jog_text::no(self.lang),
                false,
                Act::Jog(JogAct::AskNo),
            );
        }
    }
}

/// Sends the moves of one press: the first says whether the machine is free (`send` answers `false` when it is not, and nothing else is sent), the others
/// follow it.
fn send_one_press(
    moves: &[(i32, i32, i32)],
    mut send: impl FnMut((i32, i32, i32), bool) -> bool,
) -> bool {
    for (i, &m) in moves.iter().enumerate() {
        if !send(m, i == 0) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;
    use std::io::{Read, Write};
    use std::path::Path;
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::SeqCst};
    use std::sync::Arc;

    fn app() -> App {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir: PathBuf =
            std::env::temp_dir().join(format!("eh3d-bg-jog-{}-{n}", std::process::id()));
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
        a.animate = false;
        a.open_path(&dir.join("05_small_board.ncd"));
        a
    }

    fn press(a: &mut App, dir: Dir) {
        a.jog_press(dir);
    }

    /// Lets the picture of the head arrive where the head was sent.
    fn settle(a: &mut App) {
        a.jog_ui.jog.advance(600.0);
    }

    #[test]
    fn the_panel_opens_from_its_button_and_the_head_of_both_views_follows_the_arrows() {
        let mut a = app();
        assert!(!a.jog_ui.open);
        assert!(a.jog_head().is_none());
        a.act(Act::Jog(JogAct::Toggle));
        assert!(a.jog_ui.open);
        // nothing moved yet: the views keep their own head
        assert!(a.jog_head().is_none());
        // the step that comes with the program is 1 mm
        press(&mut a, Dir::XPlus);
        press(&mut a, Dir::XPlus);
        press(&mut a, Dir::YPlus);
        settle(&mut a);
        assert_eq!(a.head(), Some((2.0, 1.0)));
        assert_eq!(a.head3d(), Some((2.0, 1.0)));
        // Z down 3 steps of 1 mm: the tip is 3 mm nearer the board in the 3D view
        let board = a.jog_board_z();
        let before = a.head_lift_mm();
        assert!((before - board).abs() < 1e-9);
        for _ in 0..3 {
            press(&mut a, Dir::ZDown);
        }
        settle(&mut a);
        assert!((a.head_lift_mm() - (board - 3.0)).abs() < 1e-9);
        // closing the panel gives the views their own head back
        a.act(Act::Jog(JogAct::Toggle));
        assert!(!a.jog_ui.open);
        assert!(a.jog_head().is_none());
        assert_eq!(a.head3d(), Some(a.m3d.pos()));
        assert!((a.head_lift_mm() - board).abs() < 1e-9);
        assert_eq!(a.jog_ui.jog.pos(), Pos::HOME);
    }

    #[test]
    fn a_step_chosen_moves_that_far_and_the_orders_are_the_ones_of_the_step() {
        let mut a = app();
        a.act(Act::Jog(JogAct::Toggle));
        for (i, s) in [0.01, 0.1, 1.0, 10.0, 50.0].into_iter().enumerate() {
            a.act(Act::Jog(JogAct::Step(i)));
            assert_eq!(a.jog_ui.jog.step_mm(), s);
            let before = a.jog_ui.jog.pos().x;
            press(&mut a, Dir::XPlus);
            assert!((a.jog_ui.jog.pos().x - before - s).abs() < 1e-9, "{s}");
        }
        a.act(Act::Jog(JogAct::Speed(Speed::Fast)));
        assert_eq!(a.jog_ui.jog.feed(), 3000.0);
    }

    #[test]
    fn a_press_on_a_busy_machine_sends_nothing_behind_the_move_that_runs() {
        let moves = [(10, 0, 0), (0, 10, 0)];
        let mut sent = Vec::new();
        assert!(!send_one_press(&moves, |m, first| {
            sent.push((m, first));
            false
        }));
        assert_eq!(sent, [((10, 0, 0), true)]);
        sent.clear();
        assert!(send_one_press(&moves, |m, first| {
            sent.push((m, first));
            true
        }));
        assert_eq!(sent, [((10, 0, 0), true), ((0, 10, 0), false)]);
    }

    #[test]
    fn a_job_or_the_emergency_stop_keeps_the_head_where_it_is_and_says_why() {
        let mut a = app();
        a.act(Act::Jog(JogAct::Toggle));
        press(&mut a, Dir::XPlus);
        let at = a.jog_ui.jog.pos();
        a.estop = true;
        press(&mut a, Dir::XPlus);
        a.act(Act::Jog(JogAct::Home));
        a.act(Act::Jog(JogAct::Go(0)));
        assert_eq!(a.jog_ui.jog.pos(), at);
        assert_eq!(a.jog_ui.refused.map(|r| r.0), Some(Refusal::Estop));
        a.estop = false;
        a.running = Some(Program::Drill);
        press(&mut a, Dir::XPlus);
        a.act(Act::Jog(JogAct::Zero(Axis::X)));
        assert_eq!(a.jog_ui.jog.pos(), at);
        assert_eq!(a.jog_ui.refused.map(|r| r.0), Some(Refusal::Job));
        // the views take their own head while a job runs, and no place is taken
        assert!(a.jog_head().is_none());
        a.act(Act::Jog(JogAct::Save(2)));
        a.act(Act::Jog(JogAct::Origin));
        assert_eq!(a.jog_ui.jog.slot(2), None);
        assert_eq!(a.jog_ui.jog.origin(), Pos::HOME);
        a.running = None;
        press(&mut a, Dir::XPlus);
        assert!(a.jog_ui.jog.pos().x > at.x);
    }

    #[test]
    fn the_travel_is_the_table_and_the_board_and_the_head_stays_inside_it() {
        let mut a = app();
        a.act(Act::Jog(JogAct::Toggle));
        a.act(Act::Jog(JogAct::Step(4)));
        for _ in 0..100 {
            press(&mut a, Dir::XPlus);
        }
        assert_eq!(a.jog_ui.jog.pos().x, a.table.width_mm);
        assert_eq!(a.jog_ui.refused.map(|r| r.0), Some(Refusal::Limit));
        for _ in 0..100 {
            press(&mut a, Dir::YPlus);
        }
        assert_eq!(a.jog_ui.jog.pos().y, a.table.depth_mm);
        // Z stops at the surface of the board
        for _ in 0..10 {
            press(&mut a, Dir::ZDown);
        }
        assert!((a.jog_ui.jog.pos().z - a.jog_board_z()).abs() < 1e-9);
        // and too low to go across: Z goes up first
        press(&mut a, Dir::XMinus);
        assert_eq!(a.jog_ui.refused.map(|r| r.0), Some(Refusal::RaiseZ));
        let x = a.jog_ui.jog.pos().x;
        a.act(Act::Jog(JogAct::Home));
        assert_eq!(a.jog_ui.jog.pos(), Pos::HOME);
        assert!(x > 0.0);
    }

    #[test]
    fn the_places_the_origin_and_the_choices_are_kept_in_the_file_and_read_back() {
        let mut a = app();
        a.act(Act::Jog(JogAct::Toggle));
        a.act(Act::Jog(JogAct::Step(3)));
        press(&mut a, Dir::XPlus);
        press(&mut a, Dir::YPlus);
        a.act(Act::Jog(JogAct::Save(3)));
        a.act(Act::Jog(JogAct::Origin));
        a.act(Act::Jog(JogAct::Speed(Speed::Fast)));
        a.act(Act::Jog(JogAct::Dock));
        a.act(Act::Jog(JogAct::Continuous));
        let c = Config::load(&a.jog_ui.path);
        assert_eq!(c.step, 10.0);
        assert!(c.continuous);
        assert_eq!(c.speed, Speed::Fast);
        assert!(c.dock);
        let kept = Pos {
            x: 10.0,
            y: 10.0,
            z: 0.0,
        };
        assert_eq!(c.slots[3], Some(kept));
        assert_eq!(c.slots[0], None);
        assert_eq!(c.origin, kept);
        // a new window starts from the file
        let again = JogUi::new(a.jog_ui.path.clone());
        assert_eq!(again.jog.step_mm(), 10.0);
        assert!(again.jog.continuous());
        assert_eq!(again.jog.speed(), Speed::Fast);
        assert!(again.jog.docked());
        assert_eq!(again.jog.slot(3), Some(kept));
        assert_eq!(again.jog.origin(), kept);
        // going home and back to the place kept
        a.act(Act::Jog(JogAct::Continuous));
        assert!(!a.jog_ui.jog.continuous());
        a.act(Act::Jog(JogAct::Home));
        assert_eq!(a.jog_ui.jog.pos(), Pos::HOME);
        a.act(Act::Jog(JogAct::Go(3)));
        assert_eq!(a.jog_ui.jog.pos(), kept);
        // the zero of the work is the place kept: each axis goes there
        a.act(Act::Jog(JogAct::Home));
        a.act(Act::Jog(JogAct::Zero(Axis::X)));
        assert_eq!(a.jog_ui.jog.pos().x, 10.0);
        a.act(Act::Jog(JogAct::Zero(Axis::Y)));
        assert_eq!(a.jog_ui.jog.pos().y, 10.0);
    }

    #[test]
    fn the_card_is_dragged_by_its_top_stays_in_the_window_and_stays_put_when_docked() {
        let mut a = app();
        a.act(Act::Jog(JogAct::Toggle));
        let (x, y) = a.jog_panel_pos();
        // a press that did not start on the top moves nothing
        a.drag(Zone::Jog, (40.0, 30.0), false);
        assert_eq!(a.jog_panel_pos(), (x, y));
        a.jog_ui.grab = true;
        a.drag(Zone::Jog, (40.0, 30.0), false);
        assert_eq!(a.jog_panel_pos(), (x + 40.0, y + 30.0));
        a.drag(Zone::Jog, (50_000.0, 50_000.0), false);
        assert_eq!(a.jog_panel_pos(), (design_w() - W, DESIGN_H - H));
        a.drag(Zone::Jog, (-90_000.0, -90_000.0), false);
        assert_eq!(a.jog_panel_pos(), (0.0, 66.0));
        // the place that is not a number is brought in
        a.jog_ui.jog.set_panel((f32::NAN, f32::INFINITY));
        assert_eq!(a.jog_panel_pos(), (0.0, 66.0));
        // docked: it is at its own place and does not move
        a.act(Act::Jog(JogAct::Dock));
        assert_eq!(a.jog_panel_pos(), DOCK);
        a.drag(Zone::Jog, (40.0, 30.0), false);
        assert_eq!(a.jog_panel_pos(), DOCK);
        // a double click on it does not send it anywhere
        a.reset_view(Zone::Jog);
        assert_eq!(a.jog_panel_pos(), DOCK);
    }

    #[test]
    fn the_panel_paints_in_every_language_and_every_theme_without_a_cut_text() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.screen = Screen::Viewer;
        a.act(Act::Jog(JogAct::Toggle));
        a.act(Act::Jog(JogAct::Save(0)));
        press(&mut a, Dir::XPlus);
        press(&mut a, Dir::ZDown);
        a.act(Act::Jog(JogAct::Save(1)));
        a.act(Act::Jog(JogAct::Origin));
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(design_w(), DESIGN_H));
        let paint = |a: &mut App| {
            let input = egui::RawInput {
                screen_rect: Some(rect),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let p = ui.ctx().layer_painter(egui::LayerId::background());
                a.paint(&p, rect);
            });
            out.textures_delta.clear();
        };
        // every look of the buttons paints
        for id in ThemeId::ALL {
            a.set_theme(id);
            paint(&mut a);
            paint(&mut a);
        }
        let mut found: Vec<String> = Vec::new();
        for lang in Lang::ALL {
            a.set_lang(lang);
            // the foot says each thing in turn: nothing, the emergency stop, a job, a limit and a head that is too low
            for why in 0..5 {
                a.estop = why == 1;
                a.jog_ui.refused = match why {
                    2 => Some((Refusal::Job, Instant::now())),
                    3 => Some((Refusal::Limit, Instant::now())),
                    4 => Some((Refusal::RaiseZ, Instant::now())),
                    _ => None,
                };
                paint(&mut a);
                CLIPPED.with(|c| c.borrow_mut().clear());
                paint(&mut a);
                for t in CLIPPED.with(|c| std::mem::take(&mut *c.borrow_mut())) {
                    found.push(format!("{}: {t}", lang.code()));
                }
            }
        }
        a.estop = false;
        found.sort();
        found.dedup();
        assert!(
            found.is_empty(),
            "{} texts are cut:\n{}",
            found.len(),
            found.join("\n")
        );
        // the four arrows of the cross and the two of Z were drawn for the pointer to find
        assert_eq!(a.jog_ui.rects.borrow().len(), 6);
    }

    #[test]
    fn the_button_with_text_is_in_the_bars_and_the_j_key_opens_the_panel() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut a = app();
        a.screen = Screen::Viewer;
        a.animate = false;
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(design_w(), DESIGN_H));
        let paint = |a: &mut App| {
            let input = egui::RawInput {
                screen_rect: Some(rect),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let p = ui.ctx().layer_painter(egui::LayerId::background());
                a.paint(&p, rect);
            });
            out.textures_delta.clear();
        };
        paint(&mut a);
        // the main bar and the bar of the 3D view each have a button that toggles the panel (the small icon of the plan bar makes a third)
        let toggles = |a: &App| {
            a.hits
                .iter()
                .filter(|(_, act)| *act == Act::Jog(JogAct::Toggle))
                .count()
        };
        assert!(toggles(&a) >= 2, "{}", toggles(&a));
        // the key, with no link to the machine
        let key = |a: &mut App, modifiers: egui::Modifiers| {
            let input = egui::RawInput {
                screen_rect: Some(rect),
                // the state of the modifier keys the program reads comes from the event that changes them
                events: vec![
                    egui::Event::ModifiersChanged(modifiers),
                    egui::Event::Key {
                        key: egui::Key::J,
                        physical_key: Some(egui::Key::J),
                        pressed: true,
                        repeat: false,
                        modifiers,
                    },
                ],
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| a.jog_hotkey(ui.ctx()));
            out.textures_delta.clear();
        };
        assert!(!a.conn.is_real());
        key(&mut a, egui::Modifiers::NONE);
        assert!(a.jog_ui.open);
        // with Ctrl it is another shortcut
        key(&mut a, egui::Modifiers::COMMAND);
        assert!(a.jog_ui.open);
        key(&mut a, egui::Modifiers::NONE);
        assert!(!a.jog_ui.open);
        // a window in front keeps the key
        a.show_modal(Modal::Open);
        key(&mut a, egui::Modifiers::NONE);
        assert!(!a.jog_ui.open);
        a.modal = None;
        // the panel opens inside the window, clear of the buttons of the job
        a.act(Act::Jog(JogAct::Toggle));
        let (px, py) = a.jog_panel_pos();
        assert!(px >= 0.0 && px + W <= design_w());
        assert!(py + H < DESIGN_H - HUD_H - 20.0);
        paint(&mut a);
        assert!(a.jog_label().ends_with("[J]"));
    }

    #[test]
    fn the_panel_is_closed_when_the_viewer_is_left_and_a_job_takes_the_head_back() {
        let ctx = egui::Context::default();
        let mut a = app();
        a.act(Act::Jog(JogAct::Toggle));
        press(&mut a, Dir::XPlus);
        assert!(a.jog_ui.jog.touched());
        a.running = Some(Program::Drill);
        a.jog_tick(&ctx);
        assert!(!a.jog_ui.jog.touched());
        assert_eq!(a.jog_ui.jog.pos(), Pos::HOME);
        a.running = None;
        a.screen = Screen::Launcher;
        a.jog_tick(&ctx);
        assert!(!a.jog_ui.open);
    }

    #[test]
    fn the_words_of_the_panel_exist_in_all_the_languages() {
        for lang in Lang::ALL {
            for t in [
                Text::JogTitle,
                Text::JogStep,
                Text::JogContinuous,
                Text::JogSpeed,
                Text::JogSlow,
                Text::JogMedium,
                Text::JogFast,
                Text::JogMachine,
                Text::JogWork,
                Text::JogSetOrigin,
                Text::JogHome,
                Text::JogSaved,
                Text::JogSave,
                Text::JogGo,
                Text::JogBusyJob,
                Text::JogBusyStop,
                Text::JogLimit,
                Text::JogRaiseZ,
                Text::JogLive,
                Text::JogDemo,
            ] {
                assert!(!tr(lang, t).is_empty(), "{lang:?} {t:?}");
            }
        }
    }

    /// A link that is not the simulator, to a port that does not exist: the session of the engine starts and fails to open it, so nothing is ever moved.
    fn real_link(a: &mut App) {
        let c = ConnectionConfig {
            kind: LinkKind::Rs232,
            rs232_port: "eh3d-test-no-such-port".into(),
            ..ConnectionConfig::default()
        };
        a.conn = c.clone();
        a.drill.engine.set_connection(c);
    }

    #[test]
    fn the_first_press_on_a_real_link_only_asks_and_the_machine_goes_to_its_origin_on_yes() {
        let mut a = app();
        real_link(&mut a);
        a.act(Act::Jog(JogAct::Toggle));
        assert!(a.jog_ui.open);
        // opening the panel starts nothing
        assert!(a.drill.engine.teach_state().is_none());
        assert!(a.jog_ui.ask.is_none());
        press(&mut a, Dir::XPlus);
        assert_eq!(a.jog_ui.ask, Some(Ask::Begin));
        assert!(
            a.drill.engine.teach_state().is_none(),
            "no session before the yes"
        );
        assert!(!a.jog_ui.live);
        // while the question waits no other press moves anything either
        press(&mut a, Dir::YPlus);
        a.act(Act::Jog(JogAct::Home));
        assert_eq!(a.jog_ui.ask, Some(Ask::Begin));
        assert!(a.drill.engine.teach_state().is_none());
        // no: nothing started, the question is gone
        a.act(Act::Jog(JogAct::AskNo));
        assert!(a.jog_ui.ask.is_none());
        assert!(a.drill.engine.teach_state().is_none());
        assert!(!a.jog_ui.live);
        // yes: the session starts (and, with no such port, fails at once; no machine exists)
        press(&mut a, Dir::XPlus);
        a.act(Act::Jog(JogAct::AskYes));
        assert!(a.jog_ui.ask.is_none());
        assert!(a.jog_ui.live);
        assert!(a.drill.engine.teach_state().is_some());
    }

    #[test]
    fn closing_the_panel_or_leaving_with_a_live_session_asks_before_the_machine_goes_home() {
        let mut a = app();
        real_link(&mut a);
        a.act(Act::Jog(JogAct::Toggle));
        press(&mut a, Dir::XPlus);
        a.act(Act::Jog(JogAct::AskYes));
        assert!(a.jog_ui.live);
        // closing asks first and leaves the panel and the session as they are
        a.act(Act::Jog(JogAct::Toggle));
        assert!(matches!(
            a.jog_ui.ask,
            Some(Ask::End {
                close: true,
                then: None
            })
        ));
        assert!(a.jog_ui.open && a.jog_ui.live);
        a.act(Act::Jog(JogAct::AskNo));
        assert!(a.jog_ui.open && a.jog_ui.live && a.jog_ui.ask.is_none());
        // yes ends the session and closes the panel
        a.act(Act::Jog(JogAct::Toggle));
        a.act(Act::Jog(JogAct::AskYes));
        assert!(!a.jog_ui.open && !a.jog_ui.live && a.jog_ui.ask.is_none());
        // leaving the viewer with a live session is held back, asked, and made only after the yes
        a.act(Act::Jog(JogAct::Toggle));
        press(&mut a, Dir::XPlus);
        a.act(Act::Jog(JogAct::AskYes));
        assert!(a.jog_ui.live);
        a.act(Act::Back);
        assert_eq!(a.screen, Screen::Viewer);
        assert!(matches!(
            a.jog_ui.ask,
            Some(Ask::End {
                close: false,
                then: Some(Act::Back)
            })
        ));
        a.act(Act::Jog(JogAct::AskNo));
        assert_eq!(a.screen, Screen::Viewer);
        assert!(a.jog_ui.live);
        a.act(Act::Back);
        a.act(Act::Jog(JogAct::AskYes));
        assert_eq!(a.screen, Screen::Launcher);
        assert!(!a.jog_ui.live);
    }

    #[test]
    fn the_simulator_never_asks_and_the_question_is_painted_in_every_language() {
        let mut a = app();
        a.act(Act::Jog(JogAct::Toggle));
        press(&mut a, Dir::XPlus);
        assert!(a.jog_ui.ask.is_none());
        a.act(Act::Jog(JogAct::Toggle));
        assert!(a.jog_ui.ask.is_none() && !a.jog_ui.open);
        // the question card is drawn in every language with no cut text, and its two buttons are there for the pointer to find
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut b = app();
        real_link(&mut b);
        b.act(Act::Jog(JogAct::Toggle));
        press(&mut b, Dir::XPlus);
        assert!(b.jog_ui.ask.is_some());
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(design_w(), DESIGN_H));
        let mut found: Vec<String> = Vec::new();
        for lang in Lang::ALL {
            b.set_lang(lang);
            for ask in [
                Ask::Begin,
                Ask::End {
                    close: true,
                    then: None,
                },
            ] {
                b.jog_ui.ask = Some(ask);
                CLIPPED.with(|c| c.borrow_mut().clear());
                let input = egui::RawInput {
                    screen_rect: Some(rect),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let p = ui.ctx().layer_painter(egui::LayerId::background());
                    b.paint(&p, rect);
                });
                out.textures_delta.clear();
                for t in CLIPPED.with(|c| std::mem::take(&mut *c.borrow_mut())) {
                    found.push(format!("{}: {t}", lang.code()));
                }
            }
        }
        found.sort();
        found.dedup();
        assert!(found.is_empty(), "texts are cut:\n{}", found.join("\n"));
        let acts: Vec<Act> = b.hits.iter().map(|h| h.1).collect();
        assert!(acts.contains(&Act::Jog(JogAct::AskYes)));
        assert!(acts.contains(&Act::Jog(JogAct::AskNo)));
    }

    /// A stand-in for the node of the machine on the local host: it logs in with no token, takes every write (after `delay_ms`) and counts the bytes.
    struct FakeNode {
        addr: String,
        bytes: Arc<AtomicUsize>,
        delay_ms: Arc<AtomicU64>,
        /// How many links were opened to it.
        links: Arc<AtomicUsize>,
    }

    fn fake_node() -> FakeNode {
        use eh3d_drillpro::protocol::node::{encode, kind, Decoder};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let bytes = Arc::new(AtomicUsize::new(0));
        let delay_ms = Arc::new(AtomicU64::new(0));
        let links = Arc::new(AtomicUsize::new(0));
        let (b, d, l) = (bytes.clone(), delay_ms.clone(), links.clone());
        std::thread::spawn(move || {
            while let Ok((mut s, _)) = listener.accept() {
                l.fetch_add(1, SeqCst);
                let (b, d) = (b.clone(), d.clone());
                std::thread::spawn(move || {
                    let mut dec = Decoder::default();
                    let mut buf = [0u8; 4096];
                    let mut armed = false;
                    // the signal of the control unit (DCD) follows the line (DTR), as the handshake of the program expects
                    let mut dtr = false;
                    loop {
                        match s.read(&mut buf) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => dec.feed(&buf[..n]),
                        }
                        while let Some(f) = dec.next_frame() {
                            let status = |armed: bool, dtr: bool| {
                                let mut p = Vec::new();
                                p.extend(0u32.to_le_bytes());
                                p.extend((b.load(SeqCst) as u32).to_le_bytes());
                                p.push(armed as u8);
                                p.push(if dtr { 0x08 } else { 0 });
                                encode(kind::STATUS, &p).unwrap()
                            };
                            match f.kind {
                                kind::HELLO => {
                                    let mut p = vec![0, 0, 1];
                                    p.extend(38_400u32.to_le_bytes());
                                    p.extend(4096u32.to_le_bytes());
                                    let _ = s.write_all(&encode(kind::INFO, &p).unwrap());
                                    let _ = s.write_all(&status(armed, dtr));
                                }
                                kind::ARM => armed = true,
                                kind::DISARM => armed = false,
                                kind::DTR => {
                                    dtr = f.payload.first() == Some(&1);
                                    let _ = s.write_all(&status(armed, dtr));
                                }
                                kind::WRITE => {
                                    std::thread::sleep(Duration::from_millis(d.load(SeqCst)));
                                    b.fetch_add(f.payload.len(), SeqCst);
                                    let _ = s.write_all(&status(armed, dtr));
                                }
                                _ => {}
                            }
                        }
                    }
                });
            }
        });
        FakeNode {
            addr,
            bytes,
            delay_ms,
            links,
        }
    }

    /// The panel open on the stand-in node, with the question of the first press answered yes: the reference run has started.
    fn homing_on(node: &FakeNode) -> App {
        let mut a = app();
        let c = ConnectionConfig {
            kind: LinkKind::Node,
            node_address: node.addr.clone(),
            home_signal: false,
            ..ConnectionConfig::default()
        };
        a.conn = c.clone();
        a.drill.engine.set_connection(c);
        a.act(Act::Jog(JogAct::Toggle));
        press(&mut a, Dir::XPlus);
        a.act(Act::Jog(JogAct::AskYes));
        assert!(a.jog_ui.live);
        a
    }

    fn wait_ready(a: &App) {
        let t0 = Instant::now();
        while a.drill.engine.teach_state() != Some(TeachState::Ready) {
            assert!(
                t0.elapsed() < Duration::from_secs(120),
                "{:?}",
                a.drill.engine.teach_state()
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// The bytes the node has had once nothing more has arrived for a second.
    fn quiet(node: &FakeNode) -> usize {
        let mut last = node.bytes.load(SeqCst);
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let now = node.bytes.load(SeqCst);
            if now == last {
                return now;
            }
            last = now;
        }
    }

    /// What the whole reference run sends.
    fn reference_bytes() -> usize {
        let node = fake_node();
        let a = homing_on(&node);
        wait_ready(&a);
        quiet(&node)
    }

    #[test]
    fn the_emergency_stop_cuts_the_reference_run() {
        let whole = reference_bytes();
        let node = fake_node();
        node.delay_ms.store(100, SeqCst);
        let mut a = homing_on(&node);
        while node.bytes.load(SeqCst) == 0 {
            std::thread::sleep(Duration::from_millis(5));
        }
        a.act(Act::Emergency);
        node.delay_ms.store(0, SeqCst);
        let sent = quiet(&node);
        assert!(sent < whole / 2, "{sent} of {whole}");
        assert!(a.drill.engine.teach_state().is_none() && !a.jog_ui.live);
    }

    #[test]
    fn the_emergency_stop_the_stop_button_and_esc_drop_the_queued_moves() {
        for how in 0..3 {
            let node = fake_node();
            let mut a = homing_on(&node);
            wait_ready(&a);
            a.act(Act::Jog(JogAct::Step(4)));
            let homed = quiet(&node);
            press(&mut a, Dir::XPlus);
            let one = quiet(&node) - homed;
            assert!(one > 0);
            let before = node.bytes.load(SeqCst);
            node.delay_ms.store(100, SeqCst);
            for _ in 0..8 {
                press(&mut a, Dir::XPlus);
            }
            match how {
                0 => a.act(Act::Emergency),
                1 => a.act(Act::Jog(JogAct::Stop)),
                _ => {
                    let ctx = egui::Context::default();
                    install_fonts(&ctx);
                    let input = egui::RawInput {
                        events: vec![egui::Event::Key {
                            key: egui::Key::Escape,
                            physical_key: Some(egui::Key::Escape),
                            pressed: true,
                            repeat: false,
                            modifiers: egui::Modifiers::NONE,
                        }],
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(input, |ui| a.jog_keys(ui.ctx()));
                    out.textures_delta.clear();
                }
            }
            node.delay_ms.store(0, SeqCst);
            let after = quiet(&node) - before;
            assert!(
                after <= 2 * one,
                "way {how}: {after} bytes, a move is {one}"
            );
            assert!(!a.jog_ui.live, "way {how}");
        }
    }

    /// One frame of the panel with these events, as the window would give them.
    fn frame(a: &mut App, ctx: &egui::Context, input: egui::RawInput) {
        let mut out = ctx.run_ui(input, |ui| a.jog_tick(ui.ctx()));
        out.textures_delta.clear();
    }

    fn events(events: Vec<egui::Event>) -> egui::RawInput {
        egui::RawInput {
            events,
            ..Default::default()
        }
    }

    /// The panel in the continuous mode with the button of the mouse held on the arrow to the right.
    fn holding(a: &mut App, ctx: &egui::Context) {
        a.act(Act::Jog(JogAct::Toggle));
        a.act(Act::Jog(JogAct::Continuous));
        a.modal = None;
        let at = Pos2::new(50.0, 50.0);
        a.jog_ui
            .rects
            .borrow_mut()
            .push((Rect::from_center_size(at, Vec2::splat(20.0)), Dir::XPlus));
        frame(
            a,
            ctx,
            events(vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ]),
        );
        assert_eq!(a.jog_ui.jog.held(), Some(Dir::XPlus));
    }

    #[test]
    fn a_window_that_loses_focus_or_is_minimised_lets_go_of_a_held_arrow() {
        for how in 0..3 {
            let ctx = egui::Context::default();
            let mut a = app();
            holding(&mut a, &ctx);
            // the button never comes up: only the window goes away
            let mut input = egui::RawInput::default();
            let viewport = input.viewports.entry(egui::ViewportId::ROOT).or_default();
            match how {
                0 => input.events.push(egui::Event::WindowFocused(false)),
                1 => viewport.focused = Some(false),
                _ => viewport.minimized = Some(true),
            }
            frame(&mut a, &ctx, input);
            assert_eq!(a.jog_ui.jog.held(), None, "way {how}");
            assert_eq!(a.jog_ui.mouse, None, "way {how}");
            let at = a.jog_ui.jog.pos();
            for _ in 0..10 {
                frame(&mut a, &ctx, egui::RawInput::default());
            }
            assert_eq!(a.jog_ui.jog.pos(), at, "way {how}");
        }
    }

    #[test]
    fn an_arrow_is_let_go_when_the_pointer_slides_off_it_or_leaves_the_window() {
        for off in [
            egui::Event::PointerMoved(Pos2::new(300.0, 300.0)),
            egui::Event::PointerGone,
        ] {
            let ctx = egui::Context::default();
            let mut a = app();
            holding(&mut a, &ctx);
            frame(&mut a, &ctx, events(vec![off.clone()]));
            assert_eq!(a.jog_ui.jog.held(), None, "{off:?}");
            assert_eq!(a.jog_ui.mouse, None, "{off:?}");
        }
    }

    #[test]
    fn repeated_presses_do_not_pile_moves_up_on_the_machine() {
        let node = fake_node();
        let mut a = homing_on(&node);
        wait_ready(&a);
        a.act(Act::Jog(JogAct::Step(4)));
        quiet(&node);
        node.delay_ms.store(500, SeqCst);
        for _ in 0..8 {
            press(&mut a, Dir::XPlus);
        }
        // the first one is on its way; the others found the head busy
        assert_eq!(a.jog_ui.jog.pos().x, 50.0);
        a.act(Act::Emergency);
    }

    #[test]
    fn a_held_arrow_does_not_pile_moves_up_on_the_machine() {
        let ctx = egui::Context::default();
        let node = fake_node();
        let mut a = homing_on(&node);
        wait_ready(&a);
        quiet(&node);
        a.act(Act::Jog(JogAct::Continuous));
        node.delay_ms.store(2000, SeqCst);
        press(&mut a, Dir::XPlus);
        for _ in 0..30 {
            frame(&mut a, &ctx, egui::RawInput::default());
        }
        // one stretch on its way and nothing waiting behind it
        assert_eq!(a.jog_ui.jog.pos().x, a.jog_ui.jog.config().chunk_mm);
        a.act(Act::Emergency);
    }

    /// A hand session that the panel has let go of: the machine is on its way home.
    fn going_home(node: &FakeNode) -> App {
        let mut a = homing_on(node);
        wait_ready(&a);
        a.act(Act::Jog(JogAct::Step(4)));
        press(&mut a, Dir::XPlus);
        let there = quiet(node);
        node.delay_ms.store(100, SeqCst);
        a.jog_yield();
        while node.bytes.load(SeqCst) == there {
            std::thread::sleep(Duration::from_millis(5));
        }
        a.modal = None;
        a
    }

    /// The panel open on the node with the head far from home, and every write slow from now on: the way home takes a while.
    fn far_from_home(node: &FakeNode, confirm_start: bool) -> App {
        let mut a = homing_on(node);
        wait_ready(&a);
        let mut c = a.conn.clone();
        c.tuning.confirm_start = confirm_start;
        a.conn = c.clone();
        a.drill.engine.set_connection(c);
        a.act(Act::Jog(JogAct::Step(4)));
        press(&mut a, Dir::XPlus);
        quiet(node);
        node.delay_ms.store(150, SeqCst);
        a
    }

    fn on_its_way(a: &App) -> bool {
        matches!(
            a.drill.engine.teach_state(),
            Some(TeachState::Homing | TeachState::Ready)
        )
    }

    /// Frames of the program until `done`, with the node answering fast again.
    fn frames_until(a: &mut App, done: impl Fn(&App) -> bool) {
        let t0 = Instant::now();
        while !done(a) {
            assert!(
                t0.elapsed() < Duration::from_secs(120),
                "{:?} {:?}",
                a.drill.engine.teach_state(),
                a.message
            );
            std::thread::sleep(Duration::from_millis(10));
            a.tick();
        }
    }

    /// Start, "yes, go to the origin": the press that was held back.
    fn start_and_say_yes(a: &mut App) {
        a.act(Act::Start);
        assert!(matches!(a.jog_ui.ask, Some(Ask::End { .. })));
        a.act(Act::Jog(JogAct::AskYes));
    }

    #[test]
    fn a_job_confirmed_after_the_return_to_the_origin_opens_no_link_until_the_head_is_there() {
        let node = fake_node();
        let mut a = far_from_home(&node, false);
        start_and_say_yes(&mut a);
        std::thread::sleep(Duration::from_millis(100));
        assert!(on_its_way(&a), "the way home must not be over yet");
        assert_eq!(node.links.load(SeqCst), 1, "the job opened the port too");
        assert!(a.running.is_none());
        // the machine is taken: Stop is offered, another Start and the jog are not
        assert_eq!(a.job_buttons(), (false, false, true));
        assert!(a.message.is_some());
        a.act(Act::Start);
        press(&mut a, Dir::YPlus);
        assert_eq!(node.links.load(SeqCst), 1);
        node.delay_ms.store(0, SeqCst);
        frames_until(&mut a, |a| a.running.is_some());
        assert!(!on_its_way(&a));
        let t0 = Instant::now();
        while node.links.load(SeqCst) < 2 {
            assert!(t0.elapsed() < Duration::from_secs(60));
            std::thread::sleep(Duration::from_millis(10));
        }
        a.act(Act::Emergency);
    }

    #[test]
    fn stop_esc_and_the_emergency_stop_drop_the_job_that_waits_and_stop_the_head() {
        for how in 0..3 {
            let node = fake_node();
            let mut a = far_from_home(&node, false);
            start_and_say_yes(&mut a);
            assert!(on_its_way(&a) && a.running.is_none(), "way {how}");
            match how {
                0 => a.escape_pressed(),
                1 => a.act(Act::Stop),
                _ => a.act(Act::Emergency),
            }
            node.delay_ms.store(0, SeqCst);
            for _ in 0..100 {
                std::thread::sleep(Duration::from_millis(5));
                a.tick();
            }
            assert!(a.drill.engine.teach_state().is_none(), "way {how}");
            assert!(!a.job_busy() && a.summary_ask.is_none(), "way {how}");
            assert_eq!(node.links.load(SeqCst), 1, "way {how}");
        }
    }

    #[test]
    fn the_summary_of_a_job_comes_and_is_accepted_only_with_the_head_at_the_origin() {
        let node = fake_node();
        let mut a = far_from_home(&node, true);
        start_and_say_yes(&mut a);
        assert!(a.summary_ask.is_none() && on_its_way(&a));
        node.delay_ms.store(0, SeqCst);
        frames_until(&mut a, |a| a.summary_ask.is_some());
        // the panel is used again while the summary is up: accepting it waits for that session too
        a.act(Act::Jog(JogAct::Toggle));
        if !a.jog_ui.open {
            a.act(Act::Jog(JogAct::Toggle));
        }
        press(&mut a, Dir::XPlus);
        a.act(Act::Jog(JogAct::AskYes));
        assert!(a.jog_ui.live);
        a.act(Act::Summary(true));
        assert!(a.running.is_none() && a.job_busy(), "{:?}", a.message);
        frames_until(&mut a, |a| a.running.is_some());
        assert!(!on_its_way(&a));
        a.act(Act::Emergency);
    }

    /// Every way a file comes into the window but the drop, each asked while a job is in hand: nothing of the work changes and no Open window comes up.
    fn no_way_opens_a_file(a: &mut App, when: &str) {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
        let other = data.join("05_board_outline.plt");
        a.settings.recent = vec![other.to_string_lossy().to_string()];
        let before = (a.drill_path.clone(), a.route_path.clone(), a.modal);
        for way in 0..10 {
            a.message = None;
            match way {
                0 => a.show_modal(Modal::Open),
                1 => a.act(Act::Show(Modal::Open)),
                2 => a.act(Act::OpenRecent(0)),
                3 => a.open_path(&other),
                4 => a.open_many(&[other.clone(), data.join("06_owl.plt")]),
                5 => a.set_file_unit(1),
                6 => a.choose_drill_format(1),
                7 => a.act(Act::MachineBack),
                8 => a.machine_back_from(&other),
                _ => a.all_back_from(&other),
            }
            assert_eq!(
                (a.drill_path.clone(), a.route_path.clone(), a.modal),
                before,
                "{when}, way {way}"
            );
            assert!(a.message.is_some(), "{when}, way {way}");
        }
    }

    #[test]
    fn no_way_opens_a_file_over_a_job_that_waits_or_runs_and_the_stops_still_work() {
        for stop in 0..3 {
            let node = fake_node();
            let mut a = far_from_home(&node, false);
            start_and_say_yes(&mut a);
            assert!(a.job_busy() && a.running.is_none(), "stop {stop}");
            no_way_opens_a_file(&mut a, "waiting");
            node.delay_ms.store(0, SeqCst);
            frames_until(&mut a, |a| a.running.is_some());
            no_way_opens_a_file(&mut a, "running");
            // Esc is the stop of the job: no window was put over it
            match stop {
                0 => a.escape_pressed(),
                1 => a.act(Act::Stop),
                _ => a.act(Act::Emergency),
            }
            assert!(!a.job_busy(), "stop {stop}");
            a.show_modal(Modal::Open);
            assert_eq!(a.modal, Some(Modal::Open), "stop {stop}");
        }
    }

    #[test]
    fn no_way_opens_a_file_between_the_stages_of_a_job() {
        let mut a = app();
        a.stage_wait = true;
        no_way_opens_a_file(&mut a, "between stages");
        a.stage_wait = false;
        a.show_modal(Modal::Open);
        assert_eq!(a.modal, Some(Modal::Open));
    }

    #[test]
    fn an_open_window_that_is_already_up_opens_nothing_once_a_job_is_in_hand() {
        let mut a = app();
        let other = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("testdata")
            .join("05_board_outline.plt");
        a.show_modal(Modal::Open);
        let text = other.to_string_lossy().to_string();
        a.browser.as_mut().expect("the window is up").name_text = text;
        a.running = Some(Program::Drill);
        a.act(Act::BrowseOpen);
        assert!(a.route.scene.paths.is_empty());
        assert_eq!(a.modal, Some(Modal::Open));
        a.running = None;
        a.act(Act::BrowseOpen);
        assert!(!a.route.scene.paths.is_empty());
    }

    #[test]
    fn a_file_dropped_on_the_window_is_not_opened_while_a_job_is_in_hand() {
        let mut a = app();
        let other = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("testdata")
            .join("05_board_outline.plt");
        assert!(a.route.scene.paths.is_empty());
        a.running = Some(Program::Drill);
        a.files_dropped(vec![other.clone()]);
        assert!(a.route.scene.paths.is_empty());
        assert_eq!(
            a.message.as_deref(),
            Some(crate::jog_text::open_refused(a.lang))
        );
        a.running = None;
        a.stage_wait = true;
        a.files_dropped(vec![other.clone()]);
        assert!(a.route.scene.paths.is_empty());
        a.stage_wait = false;
        a.files_dropped(vec![other]);
        assert!(!a.route.scene.paths.is_empty());
    }

    /// Everything that changes the design of the job, asked while it must not: the files, the holes, the paths and the board stay.
    fn no_way_changes_the_design(a: &mut App, when: &str) {
        a.select_in_box((-1e4, -1e4), (1e4, 1e4), true, false);
        assert!(a.selection_count() > 0, "{when}");
        a.copy_selection();
        let before = (
            a.drill_path.clone(),
            a.route_path.clone(),
            a.drill.scene.holes.clone(),
            a.route.scene.paths.clone(),
            a.board_rect(),
        );
        let boxes = (
            a.job_drill,
            a.job_route,
            a.off_tools.clone(),
            a.start_at.clone(),
        );
        let tool = a.drill.scene.holes[0].tool;
        a.act(Act::JobPart(Program::Drill));
        a.act(Act::JobPart(Program::Route));
        a.act(Act::ToolOff(Program::Drill, tool));
        a.act(Act::StartAt(Program::Drill, tool));
        assert_eq!(
            (
                a.job_drill,
                a.job_route,
                a.off_tools.clone(),
                a.start_at.clone()
            ),
            boxes,
            "{when}"
        );
        a.act(Act::DeleteSel);
        a.act(Act::CutSel);
        a.act(Act::PasteSel);
        a.act(Act::Rotate(1));
        a.act(Act::BoardSwap);
        a.act(Act::ToggleTabs);
        a.move_selection(3.0, 3.0);
        a.delete_selection();
        a.rotate_work(1);
        a.shift_board(5.0, 5.0);
        a.shift_design(5.0, 5.0);
        a.board_adjust(true, 10.0);
        let after = (
            a.drill_path.clone(),
            a.route_path.clone(),
            a.drill.scene.holes.clone(),
            a.route.scene.paths.clone(),
            a.board_rect(),
        );
        assert_eq!(after, before, "{when}");
    }

    /// Both files of the job: a drilling and a routing one.
    fn both_files(a: &mut App) {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata");
        a.open_path(&data.join("05_board_outline.plt"));
        assert!(!a.route.scene.paths.is_empty());
    }

    #[test]
    fn the_design_stays_while_a_job_waits_runs_or_is_paused_on_the_node() {
        let node = fake_node();
        let mut a = far_from_home(&node, false);
        both_files(&mut a);
        start_and_say_yes(&mut a);
        no_way_changes_the_design(&mut a, "waiting");
        node.delay_ms.store(0, SeqCst);
        frames_until(&mut a, |a| a.running.is_some());
        no_way_changes_the_design(&mut a, "running");
        a.act(Act::Pause);
        no_way_changes_the_design(&mut a, "paused");
        a.act(Act::Emergency);
        assert!(!a.design_locked());
    }

    #[test]
    fn the_design_stays_between_stages_at_the_summary_and_at_the_rack() {
        let mut a = app();
        both_files(&mut a);
        a.stage_wait = true;
        no_way_changes_the_design(&mut a, "between stages");
        a.stage_wait = false;
        a.summary_ask = Some((Program::Drill, 0, Vec::new()));
        no_way_changes_the_design(&mut a, "summary");
        a.summary_ask = None;
        a.modal = Some(Modal::Rack);
        no_way_changes_the_design(&mut a, "rack");
        a.modal = None;
        assert!(!a.design_locked());
    }

    #[test]
    fn esc_between_the_stages_aborts_the_job_as_the_abort_button_does() {
        for how in 0..2 {
            let node = fake_node();
            let mut a = far_from_home(&node, false);
            a.jog_yield();
            a.stage_wait = true;
            a.job_queue = vec![Program::Route];
            match how {
                0 => a.escape_pressed(),
                _ => a.act(Act::Stop),
            }
            assert!(!a.stage_wait && a.job_queue.is_empty(), "way {how}");
            assert!(!a.job_in_hand(), "way {how}");
            assert!(a.drill.engine.teach_state().is_none(), "way {how}");
        }
    }

    #[test]
    fn no_hand_move_is_sent_while_the_quality_check_looks_and_the_stop_still_works() {
        let node = fake_node();
        let mut a = homing_on(&node);
        wait_ready(&a);
        let sent = quiet(&node);
        a.insp.running = true;
        let at = a.jog_ui.jog.pos();
        press(&mut a, Dir::XPlus);
        press(&mut a, Dir::YPlus);
        a.act(Act::Jog(JogAct::Home));
        assert_eq!(a.jog_ui.jog.pos(), at);
        assert_eq!(
            a.message.as_deref(),
            Some(crate::jog_text::check_running(a.lang))
        );
        assert_eq!(quiet(&node), sent);
        a.act(Act::Jog(JogAct::Stop));
        assert!(a.drill.engine.teach_state().is_none() && !a.jog_ui.live);
    }

    #[test]
    fn a_held_arrow_takes_no_more_stretches_once_the_quality_check_looks() {
        let ctx = egui::Context::default();
        let node = fake_node();
        let mut a = homing_on(&node);
        wait_ready(&a);
        quiet(&node);
        a.act(Act::Jog(JogAct::Continuous));
        press(&mut a, Dir::XPlus);
        let sent = quiet(&node);
        a.insp.running = true;
        for _ in 0..30 {
            std::thread::sleep(Duration::from_millis(20));
            frame(&mut a, &ctx, egui::RawInput::default());
        }
        assert_eq!(quiet(&node), sent);
        assert!(a.jog_ui.jog.held().is_none());
        a.act(Act::Emergency);
    }

    #[test]
    fn a_yes_given_while_the_quality_check_looks_starts_no_hand_session() {
        let node = fake_node();
        let mut a = app();
        let c = ConnectionConfig {
            kind: LinkKind::Node,
            node_address: node.addr.clone(),
            home_signal: false,
            ..ConnectionConfig::default()
        };
        a.conn = c.clone();
        a.drill.engine.set_connection(c);
        a.act(Act::Jog(JogAct::Toggle));
        press(&mut a, Dir::XPlus);
        assert_eq!(a.jog_ui.ask, Some(Ask::Begin));
        a.insp.running = true;
        a.act(Act::Jog(JogAct::AskYes));
        assert_eq!(a.jog_ui.ask, Some(Ask::Begin));
        assert!(a.drill.engine.teach_state().is_none() && !a.jog_ui.live);
        a.act(Act::Jog(JogAct::AskNo));
        assert!(a.jog_ui.ask.is_none());
        assert_eq!(node.links.load(SeqCst), 0);
    }

    #[test]
    fn a_pause_on_the_node_is_not_taken_back_while_the_quality_check_looks() {
        let node = fake_node();
        let mut a = far_from_home(&node, false);
        start_and_say_yes(&mut a);
        node.delay_ms.store(0, SeqCst);
        frames_until(&mut a, |a| a.running.is_some());
        a.act(Act::Pause);
        assert!(a.hold() != Hold::Off, "{:?}", a.hold());
        a.insp.running = true;
        for resume in [Act::Start, Act::Pause] {
            a.message = None;
            a.act(resume);
            assert!(a.hold() != Hold::Off, "{resume:?}");
            if a.hold() == Hold::Asked || resume == Act::Start {
                assert_eq!(
                    a.message.as_deref(),
                    Some(crate::jog_text::check_running(a.lang)),
                    "{resume:?}"
                );
            }
        }
        a.act(Act::Stop);
        assert!(a.running.is_none());
    }

    #[test]
    fn a_paused_job_goes_on_only_once_the_quality_check_has_answered() {
        let mut a = app();
        a.act(Act::Start);
        assert!(a.running.is_some(), "{:?}", a.message);
        a.act(Act::Pause);
        for _ in 0..40_000 {
            if matches!(a.hold(), Hold::Paused { .. }) {
                break;
            }
            // the questions of the job (a tool change) are answered, or it would wait at them
            if a.drill.engine.question().is_some() {
                a.act(Act::Answer(true));
            }
            a.tick();
        }
        let paused = a.hold();
        assert!(matches!(paused, Hold::Paused { .. }), "{paused:?}");
        // the head is held still: the check may look
        assert!(!a.head_moving());
        a.insp.running = true;
        a.act(Act::Start);
        assert_eq!(a.hold(), paused);
        a.insp.running = false;
        a.act(Act::Start);
        assert_ne!(a.hold(), paused);
        if a.hold() == Hold::SpindleRestarted {
            a.insp.running = true;
            a.act(Act::Answer(true));
            assert_eq!(a.hold(), Hold::SpindleRestarted);
            a.insp.running = false;
        }
        a.act(Act::Emergency);
    }

    #[test]
    fn the_quality_check_does_not_start_while_the_head_moves() {
        for way in 0..3 {
            let node = fake_node();
            let mut a = match way {
                0 => going_home(&node),
                _ => far_from_home(&node, false),
            };
            if way > 0 {
                start_and_say_yes(&mut a);
            }
            if way == 2 {
                node.delay_ms.store(0, SeqCst);
                frames_until(&mut a, |a| a.running.is_some());
            }
            a.act(Act::InspRun);
            assert!(!a.insp.running, "way {way}");
            assert_eq!(
                a.message.as_deref(),
                Some(crate::jog_text::machine_moving(a.lang)),
                "way {way}"
            );
            a.act(Act::Emergency);
        }
    }

    #[test]
    fn leaving_the_window_of_the_rack_abandons_the_load_and_says_it() {
        for way in 0..3 {
            let mut a = app();
            a.apply_model(crate::machines::Model::from_name("CCD/2 ATC").unwrap());
            both_files(&mut a);
            a.assign_job_order();
            a.act(Act::Start);
            assert_eq!(a.modal, Some(Modal::Rack), "way {way}");
            a.message = None;
            match way {
                0 => a.escape_pressed(),
                1 => a.act(Act::CloseModal),
                _ => a.act(Act::RackCancel),
            }
            assert!(a.modal.is_none() && a.running.is_none(), "way {way}");
            assert!(!a.rack_active && a.rack_loads.is_empty(), "way {way}");
            assert_eq!(
                a.message.as_deref(),
                Some(crate::jog_text::rack_left(a.lang)),
                "way {way}"
            );
        }
    }

    #[test]
    fn esc_at_the_window_of_the_rack_still_stops_the_head_on_its_way() {
        let node = fake_node();
        let mut a = going_home(&node);
        a.modal = Some(Modal::Rack);
        a.escape_pressed();
        assert!(a.modal.is_none());
        assert!(a.drill.engine.teach_state().is_none());
    }

    #[test]
    fn while_the_quality_check_runs_no_job_starts_and_the_work_does_not_change() {
        let mut a = app();
        both_files(&mut a);
        a.insp.running = true;
        no_way_changes_the_design(&mut a, "quality check");
        no_way_opens_a_file(&mut a, "quality check");
        a.message = None;
        a.act(Act::Start);
        assert!(a.running.is_none() && a.modal.is_none());
        assert!(a.message.is_some());
        a.stage_wait = true;
        a.act(Act::Start);
        assert!(a.stage_wait);
        a.stage_wait = false;
        a.summary_ask = Some((Program::Drill, 0, Vec::new()));
        a.act(Act::Summary(true));
        assert!(a.summary_ask.is_some());
        // saying no is always taken
        a.act(Act::Summary(false));
        assert!(a.summary_ask.is_none());
        a.insp.running = false;
        a.act(Act::Start);
        assert!(a.running.is_some() || a.summary_ask.is_some() || a.modal == Some(Modal::Rack));
        a.act(Act::Emergency);
    }

    #[test]
    fn esc_the_stop_button_and_closing_the_program_stop_the_way_home() {
        for how in 0..3 {
            let node = fake_node();
            let mut a = going_home(&node);
            assert!(!a.jog_ui.live);
            match how {
                0 => a.escape_pressed(),
                1 => a.act(Act::Stop),
                _ => a.jog_shutdown(),
            }
            assert!(a.drill.engine.teach_state().is_none(), "way {how}");
        }
    }

    #[test]
    fn closing_the_program_waits_for_a_moving_head_to_stop() {
        let node = fake_node();
        node.delay_ms.store(100, SeqCst);
        let mut a = homing_on(&node);
        while node.bytes.load(SeqCst) == 0 {
            std::thread::sleep(Duration::from_millis(5));
        }
        a.jog_shutdown();
        assert_eq!(a.drill.engine.teach_state(), Some(TeachState::Finished));
    }

    #[test]
    fn presses_made_during_the_reference_run_are_not_queued() {
        let node = fake_node();
        node.delay_ms.store(100, SeqCst);
        let mut a = homing_on(&node);
        press(&mut a, Dir::XPlus);
        press(&mut a, Dir::YPlus);
        assert_eq!(a.jog_ui.jog.pos(), Pos::HOME);
        a.act(Act::Emergency);
    }

    #[test]
    fn a_yes_given_after_the_emergency_stop_moves_nothing() {
        let mut a = app();
        real_link(&mut a);
        a.act(Act::Jog(JogAct::Toggle));
        press(&mut a, Dir::XPlus);
        assert_eq!(a.jog_ui.ask, Some(Ask::Begin));
        a.act(Act::Emergency);
        a.act(Act::Jog(JogAct::AskYes));
        assert!(!a.jog_ui.live && a.drill.engine.teach_state().is_none());
    }
}
