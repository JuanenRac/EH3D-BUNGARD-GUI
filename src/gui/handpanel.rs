// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/handpanel.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The window that switches the spindle on by hand and tries the tool changer. Each start is asked about first. Nothing is offered without a
//! machine connected, under the emergency stop, or while anything else uses the machine; and what runs from here lives only as long as this
//! window is on show: closing it, another window, Esc, Stop or the emergency button halt it.

use super::extra::{wrap, Modal};
use super::*;
use crate::handtool::{HandJob, HandSession, HandState};
use crate::tool_text as words;
use eh3d_drillpro::protocol::job::Rack;
use eh3d_drillpro::protocol::latches::{SPINDLE_MIN_RPM, SPINDLE_STEP_RPM};
use eh3d_drillpro::runner::TeachState;

/// The most places of a rack that a try goes to.
const MOST_PLACES: usize = 14;
/// The thickness of board a try is planned with when there is no machine file (the file gives its own).
const BOARD_MM: f64 = 1.6;
/// The fastest the latches of the control unit ask for: its sixteenth level.
const LATCH_MAX_RPM: u32 = SPINDLE_MIN_RPM + 15 * SPINDLE_STEP_RPM;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HandAsk {
    Spindle,
    Changer,
    GoOn,
}

#[derive(Default)]
pub(crate) struct HandUi {
    /// The speed chosen; 0 until the window is opened (the slowest the spindle takes).
    pub rpm: u32,
    pub ask: Option<HandAsk>,
    pub session: Option<HandSession>,
    pub note: Option<String>,
    /// The tests give the link a session is to use: a simulator that records.
    #[cfg(test)]
    pub link: Option<Box<dyn eh3d_drillpro::protocol::Transport + Send>>,
}

impl App {
    /// Whether something started from the window still runs.
    pub(super) fn hand_busy(&self) -> bool {
        self.hand.session.as_ref().is_some_and(|s| !s.is_over())
    }

    /// The speeds the spindle takes and the step between them: those of the node, or the levels of the control unit.
    fn hand_speeds(&self) -> (u32, u32, u32) {
        if self.drill.engine.connection().tuning.spindle_node {
            let s = self.settings.current_spindle();
            (s.min_rpm, s.max_rpm.max(s.min_rpm), 1_000)
        } else {
            (SPINDLE_MIN_RPM, LATCH_MAX_RPM, SPINDLE_STEP_RPM)
        }
    }

    fn hand_rpm_now(&self) -> u32 {
        let (low, high, _) = self.hand_speeds();
        self.hand.rpm.clamp(low, high)
    }

    pub(super) fn hand_rpm(&mut self, d: i8) {
        // the speed is chosen before the spindle starts
        if self.hand_busy() {
            return;
        }
        let (low, high, step) = self.hand_speeds();
        let rpm = i64::from(self.hand_rpm_now()) + i64::from(d) * i64::from(step);
        self.hand.rpm = rpm.clamp(i64::from(low), i64::from(high)) as u32;
    }

    /// Why nothing can be started by hand now.
    fn hand_refusal(&self) -> Option<&'static str> {
        let lang = self.lang;
        let connection = self.drill.engine.connection();
        if !connection.is_real() {
            return Some(words::no_link(lang));
        }
        if connection.kind == LinkKind::Server {
            return Some(words::no_server(lang));
        }
        if self.estop {
            return Some(self.tr(Text::EmergencyStop));
        }
        let moving = matches!(
            self.drill.engine.teach_state(),
            Some(TeachState::Homing | TeachState::Ready)
        );
        if moving || self.job_in_hand() || self.insp.running || self.all_restart {
            return Some(words::busy(lang));
        }
        None
    }

    /// The rack and how many of its places a try goes to, or why there is no try.
    fn hand_changer(&self) -> Result<(Rack, usize), String> {
        let settings = self.drill.engine.settings();
        let lang = drill_lang(self.lang);
        for tools in (1..=MOST_PLACES).rev() {
            if let Ok(Some(rack)) = eh3d_drillpro::job::job_rack(settings, tools) {
                return Ok((rack, tools));
            }
        }
        match eh3d_drillpro::job::job_rack(settings, 1) {
            Err(why) => Err(why.message(lang)),
            Ok(_) => Err(words::no_changer(self.lang).to_string()),
        }
    }

    /// A press that would start something: it only asks.
    pub(super) fn hand_ask(&mut self, ask: HandAsk) {
        self.hand.note = None;
        let busy = self.hand_busy();
        let fits = match ask {
            HandAsk::GoOn => {
                busy && self
                    .hand
                    .session
                    .as_ref()
                    .is_some_and(|s| s.state() == HandState::Paused)
            }
            HandAsk::Spindle | HandAsk::Changer => !busy,
        };
        if !fits {
            return;
        }
        if let Some(why) = self.hand_refusal() {
            self.hand.note = Some(why.to_string());
            return;
        }
        if ask == HandAsk::Changer {
            if let Err(why) = self.hand_changer() {
                self.hand.note = Some(why);
                return;
            }
        }
        self.hand.ask = Some(ask);
    }

    /// The answer to the question; what holds now is looked at again before anything starts.
    pub(super) fn hand_answer(&mut self, yes: bool) {
        let Some(ask) = self.hand.ask.take() else {
            return;
        };
        if !yes || self.modal != Some(Modal::Hand) {
            return;
        }
        if let Some(why) = self.hand_refusal() {
            self.hand.note = Some(why.to_string());
            return;
        }
        let job = match ask {
            HandAsk::GoOn => {
                if let Some(s) = &self.hand.session {
                    s.set_pause(false);
                }
                return;
            }
            HandAsk::Spindle => HandJob::Spindle {
                rpm: self.hand_rpm_now(),
            },
            HandAsk::Changer => match self.hand_changer() {
                Ok((rack, tools)) => {
                    let settings = self.drill.engine.settings();
                    let jm = eh3d_drillpro::job::job_machine(
                        settings,
                        eh3d_drillpro::job::geometry_from(settings),
                        &self.drill.engine.connection(),
                        BOARD_MM,
                    );
                    HandJob::Changer {
                        jm: Box::new(jm),
                        rack,
                        tools,
                    }
                }
                Err(why) => {
                    self.hand.note = Some(why);
                    return;
                }
            },
        };
        if self.hand_busy() {
            return;
        }
        #[cfg(test)]
        let link = self.hand.link.take();
        #[cfg(not(test))]
        let link = None;
        crate::applog::info("hand", "started by hand");
        self.hand.session = Some(HandSession::start(
            link,
            self.drill.engine.connection(),
            job,
        ));
    }

    /// Pause: a try of the changer waits where the head is clear; a spindle is switched off.
    pub(super) fn hand_pause(&mut self) {
        self.hand.ask = None;
        if let Some(s) = &self.hand.session {
            if s.is_spindle() {
                s.off();
            } else {
                s.set_pause(true);
            }
        }
    }

    pub(super) fn hand_off(&mut self) {
        if let Some(s) = &self.hand.session {
            if s.is_spindle() {
                s.off();
            }
        }
    }

    /// The machine halts at once; a question that waits is dropped.
    pub(super) fn hand_stop(&mut self) {
        self.hand.ask = None;
        if let Some(s) = &self.hand.session {
            if !s.is_over() {
                s.stop();
            }
        }
    }

    /// Looked at every frame: nothing started by hand goes on out of sight of its window, or under a stop or a job.
    pub(super) fn hand_tick(&mut self) {
        if self.modal != Some(Modal::Hand) || self.estop || self.running.is_some() {
            self.hand_stop();
        }
    }

    fn hand_status(&self) -> Option<String> {
        let lang = self.lang;
        let s = self.hand.session.as_ref()?;
        Some(match s.state() {
            HandState::Starting => words::st_starting(lang).to_string(),
            HandState::Running if s.is_spindle() => words::st_spindle(lang).to_string(),
            HandState::Running => format!("{} {}", words::st_changer(lang), s.tool()),
            HandState::Paused => words::st_paused(lang).to_string(),
            HandState::Finished => words::st_done(lang).to_string(),
            HandState::Stopped => words::st_stopped(lang).to_string(),
            HandState::Failed(e) => format!("{} {e}", words::st_failed(lang)),
        })
    }

    pub(super) fn paint_hand(&self, cv: &mut Cv) {
        let t = cv.t.clone();
        let lang = self.lang;
        let (x, y) = self.modal_card(cv, words::hand_title(lang), 500.0);
        let busy = self.hand_busy();
        let state = self.hand.session.as_ref().map(HandSession::state);
        let spindle = self.hand.session.as_ref().is_some_and(|s| s.is_spindle());
        let refusal = self.hand_refusal();
        let free = refusal.is_none() && !busy;
        // a button that cannot be pressed is drawn dim and does nothing
        let button = |cv: &mut Cv, bx: f32, by: f32, w: f32, label: &str, live: bool, act: Act| {
            if live {
                cv.chip(bx, by, w, 44.0, label, false, act);
            } else {
                let r = cv.rect(bx, by, w, 44.0);
                cv.p.rect_stroke(
                    r,
                    8.0 * cv.u,
                    Stroke::new(1.0 * cv.u, alpha(col(cv.t.line), 70)),
                    StrokeKind::Inside,
                );
                cv.text_fit(
                    bx + w / 2.0,
                    by + 28.0,
                    Align2::CENTER_BOTTOM,
                    label,
                    14.0,
                    col(cv.t.dim),
                    w - 14.0,
                );
            }
        };
        cv.text(
            x + 30.0,
            y + 108.0,
            Align2::LEFT_BOTTOM,
            words::speed(lang),
            17.0,
            col(t.text),
        );
        button(cv, x + 390.0, y + 80.0, 54.0, "-", !busy, Act::HandRpm(-1));
        cv.text(
            x + 520.0,
            y + 110.0,
            Align2::CENTER_BOTTOM,
            &self.hand_rpm_now().to_string(),
            22.0,
            col(t.text),
        );
        button(cv, x + 596.0, y + 80.0, 54.0, "+", !busy, Act::HandRpm(1));
        button(
            cv,
            x + 30.0,
            y + 140.0,
            330.0,
            words::spindle_on(lang),
            free,
            Act::HandAsk(HandAsk::Spindle),
        );
        button(
            cv,
            x + 380.0,
            y + 140.0,
            330.0,
            words::spindle_off(lang),
            busy && spindle,
            Act::HandOff,
        );
        button(
            cv,
            x + 30.0,
            y + 200.0,
            330.0,
            words::try_changer(lang),
            free,
            Act::HandAsk(HandAsk::Changer),
        );
        if state == Some(HandState::Paused) {
            button(
                cv,
                x + 380.0,
                y + 200.0,
                330.0,
                words::go_on(lang),
                refusal.is_none(),
                Act::HandAsk(HandAsk::GoOn),
            );
        } else {
            button(
                cv,
                x + 380.0,
                y + 200.0,
                330.0,
                words::pause(lang),
                busy && !spindle,
                Act::HandPause,
            );
        }
        button(
            cv,
            x + 30.0,
            y + 260.0,
            680.0,
            words::stop(lang),
            busy,
            Act::HandStop,
        );
        let said = self
            .hand
            .note
            .clone()
            .or_else(|| self.hand_status())
            .or_else(|| refusal.map(str::to_string));
        if let Some(said) = said {
            for (i, l) in wrap(&said, 70).iter().take(3).enumerate() {
                cv.text(
                    x + 30.0,
                    y + 340.0 + i as f32 * 22.0,
                    Align2::LEFT_BOTTOM,
                    l,
                    16.0,
                    col(t.warn),
                );
            }
        }
        button(
            cv,
            x + 490.0,
            y + 436.0,
            220.0,
            words::close(lang),
            true,
            Act::CloseModal,
        );
        if let Some(ask) = self.hand.ask {
            // the question covers the buttons: only a yes or a no is taken
            cv.card(x + 40.0, y + 90.0, 660.0, 320.0, true, None);
            cv.hits.retain(|(_, a)| matches!(a, Act::CloseModal));
            let question = match ask {
                HandAsk::Spindle => words::ask_spindle(lang),
                HandAsk::Changer => words::ask_changer(lang),
                HandAsk::GoOn => words::ask_go_on(lang),
            };
            for (i, l) in wrap(question, 56).iter().enumerate() {
                cv.text(
                    x + 70.0,
                    y + 140.0 + i as f32 * 28.0,
                    Align2::LEFT_BOTTOM,
                    l,
                    19.0,
                    col(t.text),
                );
            }
            cv.chip(
                x + 70.0,
                y + 340.0,
                280.0,
                48.0,
                crate::jog_text::yes(lang),
                true,
                Act::HandAnswer(true),
            );
            cv.chip(
                x + 390.0,
                y + 340.0,
                280.0,
                48.0,
                crate::jog_text::no(lang),
                false,
                Act::HandAnswer(false),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;
    use std::time::{Duration, Instant};

    /// A window on a machine that says it is real, with a simulator as the link of what is started.
    fn app() -> App {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("eh3d-bg-hand-{}-{n}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        for f in [
            "DRILLPRO.DCF",
            "DRILLPRO.DTD",
            "ROUTEPRO.RCF",
            "ROUTEPRO.RTD",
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
            data: Some(dir),
            screen: Some(Screen::Viewer),
            ..Default::default()
        });
        real(&mut a);
        a
    }

    fn real(a: &mut App) {
        // no port of this name exists: nothing real is ever opened, and each start takes the simulator given to it
        a.conn.kind = LinkKind::Rs232;
        a.conn.rs232_port = "eh3d-test-no-such-port".into();
        a.drill.engine.set_connection(a.conn.clone());
    }

    fn link(a: &mut App) {
        a.hand.link = Some(Box::new(eh3d_drillpro::protocol::Simulator::default()));
    }

    fn wait_for(a: &App, state: HandState) {
        let began = Instant::now();
        while a.hand.session.as_ref().map(HandSession::state) != Some(state.clone()) {
            assert!(
                began.elapsed() < Duration::from_secs(60),
                "never {state:?}: {:?}",
                a.hand.session.as_ref().map(HandSession::state)
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn spindle(a: &mut App) {
        a.act(Act::Show(Modal::Hand));
        link(a);
        a.act(Act::HandAsk(HandAsk::Spindle));
        assert_eq!(a.hand.ask, Some(HandAsk::Spindle), "{:?}", a.hand.note);
        assert!(a.hand.session.is_none(), "nothing starts before the yes");
        a.act(Act::HandAnswer(true));
        wait_for(a, HandState::Running);
    }

    #[test]
    fn every_start_is_asked_and_a_no_starts_nothing() {
        let mut a = app();
        a.act(Act::Show(Modal::Hand));
        a.act(Act::HandAsk(HandAsk::Spindle));
        a.act(Act::HandAnswer(false));
        assert!(a.hand.session.is_none() && a.hand.ask.is_none());
    }

    #[test]
    fn without_a_machine_or_under_the_emergency_stop_nothing_is_offered() {
        let mut a = app();
        a.act(Act::Show(Modal::Hand));
        a.act(Act::Emergency);
        a.act(Act::HandAsk(HandAsk::Spindle));
        assert_eq!(a.hand.ask, None);
        assert_eq!(a.hand.note.as_deref(), Some(a.tr(Text::EmergencyStop)));
        a.act(Act::Emergency);
        a.conn.kind = LinkKind::Demo;
        a.drill.engine.set_connection(a.conn.clone());
        a.act(Act::HandAsk(HandAsk::Changer));
        assert_eq!(a.hand.ask, None);
        assert_eq!(a.hand.note.as_deref(), Some(words::no_link(a.lang)));
    }

    #[test]
    fn esc_the_emergency_stop_and_the_stop_of_the_job_halt_the_spindle() {
        for way in 0..4 {
            let mut a = app();
            spindle(&mut a);
            match way {
                0 => a.escape_pressed(),
                1 => a.act(Act::Emergency),
                2 => a.act(Act::HandStop),
                _ => {
                    a.act(Act::CloseModal);
                    a.hand_tick();
                }
            }
            wait_for(&a, HandState::Stopped);
        }
    }

    #[test]
    fn pause_and_off_switch_the_spindle_off_and_no_job_starts_while_it_runs() {
        let mut a = app();
        spindle(&mut a);
        a.start_programs(vec![Program::Drill], 0);
        assert!(a.running.is_none());
        a.act(Act::HandPause);
        wait_for(&a, HandState::Finished);
        spindle(&mut a);
        a.act(Act::HandOff);
        wait_for(&a, HandState::Finished);
    }

    #[test]
    fn a_machine_without_a_rack_has_no_try() {
        let mut a = app();
        a.act(Act::Show(Modal::Hand));
        if a.hand_changer().is_err() {
            a.act(Act::HandAsk(HandAsk::Changer));
            assert_eq!(a.hand.ask, None);
            assert!(a.hand.note.is_some());
        }
    }

    #[test]
    fn the_speed_stays_within_what_the_spindle_takes() {
        let mut a = app();
        let (low, high, _) = a.hand_speeds();
        a.hand_rpm(-1);
        assert_eq!(a.hand.rpm, low);
        for _ in 0..200 {
            a.hand_rpm(1);
        }
        assert_eq!(a.hand.rpm, high);
    }
}
