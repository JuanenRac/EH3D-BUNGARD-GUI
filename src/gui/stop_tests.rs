// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/stop_tests.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The buttons that stop, pressed with the mouse as the window gets it: they act when the button goes down, and the emergency button and Esc
//! stay in reach over every window. No window is opened and no machine is used.

use std::path::{Path, PathBuf};

use super::*;
use crate::cli::Options;
use crate::handtool::{HandSession, HandState};
use crate::jog::Dir;
use egui::PointerButton;

const EVERY_WINDOW: [Modal; 23] = [
    Modal::About,
    Modal::Open,
    Modal::Panel,
    Modal::Settings,
    Modal::Connection,
    Modal::Board,
    Modal::Tools,
    Modal::Fleet,
    Modal::Resume,
    Modal::Catalogue,
    Modal::Head,
    Modal::Inspect,
    Modal::InspectTune,
    Modal::Rack,
    Modal::Bar,
    Modal::Slots,
    Modal::Report,
    Modal::Update,
    Modal::DrillFormat,
    Modal::Add,
    Modal::Hand,
    Modal::Discard,
    // the first one again, opened by the person after the others
    Modal::Settings,
];

/// The window with its own clock and the events of the mouse and the keys, one frame at a time.
struct Screenless {
    a: App,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    /// The window is minimised from the next frame on.
    minimised: bool,
}

impl Screenless {
    fn new() -> Self {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir: PathBuf =
            std::env::temp_dir().join(format!("eh3d-bg-stop-{}-{n}", std::process::id()));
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
        a.fixed_dt = Some(0.001);
        a.animate = false;
        a.open_path(&dir.join("05_small_board.ncd"));
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        let mut s = Self {
            a,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
            minimised: false,
        };
        s.idle();
        s
    }

    /// One frame of the program with these events, a moment after the one before.
    fn step(&mut self, after: f64, events: Vec<egui::Event>) {
        self.time += after;
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1600.0, 900.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        if let Some(v) = input.viewports.get_mut(&egui::ViewportId::ROOT) {
            v.minimized = Some(self.minimised);
        }
        let Self { a, ctx, frame, .. } = self;
        let mut out = ctx.run_ui(input, |ui| eframe::App::ui(a, ui, frame));
        out.textures_delta.clear();
    }

    fn idle(&mut self) {
        for _ in 0..3 {
            self.step(0.5, Vec::new());
        }
    }

    fn start(&mut self) {
        self.a.auto_ok = true;
        self.a.act(Act::Start);
        assert!(self.a.running.is_some(), "the job did not start");
        self.idle();
        assert!(self.a.running.is_some(), "the job ended by itself");
    }

    fn at(&self, act: Act) -> Pos2 {
        self.a
            .hits
            .iter()
            .rev()
            .find(|(_, h)| format!("{h:?}") == format!("{act:?}"))
            .unwrap_or_else(|| panic!("no button for {act:?} on the screen"))
            .0
            .center()
    }

    fn button(at: Pos2, button: PointerButton, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// The main button goes down and stays down.
    fn press(&mut self, at: Pos2) {
        self.step(0.5, vec![egui::Event::PointerMoved(at)]);
        self.step(0.05, vec![Self::button(at, PointerButton::Primary, true)]);
    }

    fn release(&mut self, at: Pos2, after: f64) {
        self.step(after, vec![Self::button(at, PointerButton::Primary, false)]);
    }

    fn click(&mut self, at: Pos2) {
        self.press(at);
        self.release(at, 0.05);
    }

    /// Down, moved by ten points while held, and let go a second and a half later.
    fn clumsy_press(&mut self, at: Pos2) {
        self.press(at);
        let moved = at + Vec2::new(10.0, 0.0);
        self.step(0.7, vec![egui::Event::PointerMoved(moved)]);
        self.release(moved, 0.8);
    }

    /// Down on the button, kept there for `seconds`, and let go.
    fn hold(&mut self, at: Pos2, seconds: f64) {
        self.press(at);
        self.step(seconds, Vec::new());
        self.release(at, 0.05);
    }

    fn escape(&mut self) {
        let key = |pressed| egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: Some(egui::Key::Escape),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        self.step(0.5, vec![key(true)]);
        self.step(0.05, vec![key(false)]);
    }
}

#[test]
fn stop_and_the_emergency_button_act_while_the_mouse_button_is_still_down() {
    for act in [Act::Stop, Act::Emergency] {
        let mut s = Screenless::new();
        s.start();
        let at = s.at(act);
        s.press(at);
        assert!(s.a.running.is_none(), "{act:?} waited for the release");
        s.release(at, 1.5);
        assert!(s.a.running.is_none(), "{act:?}");
        assert_eq!(s.a.estop, act == Act::Emergency, "{act:?}");
    }
}

#[test]
fn a_long_press_that_moves_still_stops_and_does_not_move_the_emergency_button() {
    for act in [Act::Stop, Act::Emergency] {
        let mut s = Screenless::new();
        s.start();
        let place = s.a.settings.estop_pos;
        let at = s.at(act);
        s.clumsy_press(at);
        assert!(s.a.running.is_none(), "{act:?} did not stop");
        assert_eq!(s.a.settings.estop_pos, place, "{act:?} moved the button");
        assert_eq!(s.a.estop, act == Act::Emergency, "{act:?}");
    }
}

#[test]
fn the_emergency_button_is_in_reach_over_every_window() {
    for shown in [true, false] {
        for window in EVERY_WINDOW {
            let mut s = Screenless::new();
            s.start();
            let at = s.at(Act::Emergency);
            // a person who hid the button still gets it over a window while the machine works
            s.a.settings.emergency = shown;
            s.a.show_modal(window);
            s.idle();
            assert!(s.a.running.is_some(), "{window:?}");
            if s.a.modal.is_none() {
                // the program does not leave this window up over a job: the Stop button is on the screen itself
                let stop = s.at(Act::Stop);
                s.press(stop);
                assert!(s.a.running.is_none(), "{window:?}, button shown {shown}");
                continue;
            }
            s.press(at);
            assert!(
                s.a.running.is_none() && s.a.estop,
                "{window:?}, button shown {shown}"
            );
        }
    }
}

#[test]
fn the_emergency_button_is_in_reach_over_an_open_list() {
    let mut s = Screenless::new();
    s.start();
    let at = s.at(Act::Emergency);
    s.a.show_modal(Modal::Connection);
    s.a.combo_open(super::combo::ComboId::Lang);
    s.idle();
    assert!(s.a.combo.is_some() && s.a.running.is_some());
    s.press(at);
    assert!(s.a.running.is_none() && s.a.estop);
}

#[test]
fn escape_stops_the_job_first_whatever_is_open() {
    for window in EVERY_WINDOW {
        let mut s = Screenless::new();
        s.start();
        s.a.show_modal(window);
        s.idle();
        s.escape();
        assert!(s.a.running.is_none(), "{window:?}");
    }
}

#[test]
fn no_click_releases_the_emergency_stop_and_holding_the_button_does() {
    let mut s = Screenless::new();
    s.start();
    let at = s.at(Act::Emergency);
    s.click(at);
    assert!(s.a.estop, "the click that stops released itself");
    s.step(
        0.0,
        vec![Screenless::button(at, PointerButton::Primary, true)],
    );
    s.release(at, 0.05);
    assert!(s.a.estop, "a double press released the stop");
    // one click later, and a press shorter than the time asked: still on
    s.idle();
    s.click(at);
    assert!(s.a.estop, "a single click released the stop");
    s.hold(at, 0.6);
    assert!(s.a.estop, "released before the time");
    s.idle();
    s.press(at);
    s.step(1.2, Vec::new());
    assert!(!s.a.estop, "holding the button does not release it");
    // the end of that same press does not put the stop on again
    s.release(at, 0.05);
    s.idle();
    assert!(!s.a.estop, "the release of the mouse put the stop on again");
    // and one touch puts it on as before
    s.press(at);
    assert!(s.a.estop);
}

#[test]
fn the_press_that_puts_the_stop_on_never_releases_it_however_long_it_is_held() {
    let mut s = Screenless::new();
    s.start();
    let at = s.at(Act::Emergency);
    s.press(at);
    assert!(s.a.estop);
    for _ in 0..5 {
        s.step(2.0, Vec::new());
    }
    assert!(s.a.estop);
    s.release(at, 0.05);
    assert!(s.a.estop);
}

#[test]
fn leaving_the_button_or_the_window_starts_the_hold_again() {
    let mut s = Screenless::new();
    let at = s.at(Act::Emergency);
    s.click(at);
    assert!(s.a.estop);
    s.idle();
    // off the button and back while still down
    s.press(at);
    s.step(
        0.4,
        vec![egui::Event::PointerMoved(at + Vec2::new(-200.0, 100.0))],
    );
    s.step(0.4, vec![egui::Event::PointerMoved(at)]);
    s.step(1.5, Vec::new());
    assert!(s.a.estop, "released after the pointer left the button");
    s.release(at, 0.05);
    // the window put away while the button is held
    s.idle();
    s.press(at);
    s.minimised = true;
    s.step(0.4, Vec::new());
    s.minimised = false;
    s.step(1.5, Vec::new());
    assert!(s.a.estop, "released after the window was put away");
    s.release(at, 0.05);
}

#[test]
fn the_time_to_hold_the_button_is_taken_from_the_settings() {
    let mut s = Screenless::new();
    s.a.settings.estop_release_hold_s = 3.0;
    let at = s.at(Act::Emergency);
    s.click(at);
    s.idle();
    s.hold(at, 2.0);
    assert!(
        s.a.estop,
        "released before the three seconds of the settings"
    );
    s.idle();
    s.hold(at, 3.2);
    assert!(!s.a.estop);
}

#[test]
fn the_emergency_button_is_moved_with_the_right_button_only() {
    let mut s = Screenless::new();
    let at = s.at(Act::Emergency);
    let place = s.a.settings.estop_pos;
    let to = at + Vec2::new(-60.0, 30.0);
    s.step(0.5, vec![egui::Event::PointerMoved(at)]);
    s.step(
        0.05,
        vec![Screenless::button(at, PointerButton::Secondary, true)],
    );
    // a first small movement, as a hand does, still on the button
    s.step(
        0.05,
        vec![egui::Event::PointerMoved(at + Vec2::new(-8.0, 4.0))],
    );
    s.step(0.05, vec![egui::Event::PointerMoved(to)]);
    s.step(
        0.05,
        vec![Screenless::button(to, PointerButton::Secondary, false)],
    );
    assert!(s.a.settings.estop_pos.0 < place.0 && s.a.settings.estop_pos.1 > place.1);
    assert!(!s.a.estop, "moving it is not pressing it");
}

#[test]
fn the_stop_of_the_panel_that_moves_the_machine_acts_on_the_press() {
    let mut s = Screenless::new();
    s.a.act(Act::Jog(JogAct::Toggle));
    s.a.fixed_dt = None;
    s.idle();
    let at = s.at(Act::Jog(JogAct::Stop));
    s.a.jog_press(Dir::XPlus);
    s.step(0.0, vec![egui::Event::PointerMoved(at)]);
    assert!(s.a.jog_ui.jog.busy(), "the head arrived before the stop");
    s.step(
        0.0,
        vec![Screenless::button(at, PointerButton::Primary, true)],
    );
    assert!(!s.a.jog_ui.jog.busy(), "the stop waited for the release");
}

#[test]
fn the_stop_of_the_spindle_by_hand_acts_on_the_press() {
    let mut s = Screenless::new();
    // no port of this name exists: the start takes the simulator given to it
    s.a.conn.kind = LinkKind::Rs232;
    s.a.conn.rs232_port = "eh3d-test-no-such-port".into();
    s.a.drill.engine.set_connection(s.a.conn.clone());
    s.a.act(Act::Show(Modal::Hand));
    s.a.hand.link = Some(Box::new(eh3d_drillpro::protocol::Simulator::default()));
    s.a.act(Act::HandAsk(handpanel::HandAsk::Spindle));
    s.a.act(Act::HandAnswer(true));
    let wait = |a: &App, state: HandState| {
        let began = Instant::now();
        while a.hand.session.as_ref().map(HandSession::state) != Some(state.clone()) {
            assert!(began.elapsed() < Duration::from_secs(60), "never {state:?}");
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    wait(&s.a, HandState::Running);
    s.idle();
    let at = s.at(Act::HandStop);
    s.press(at);
    wait(&s.a, HandState::Stopped);
}

#[test]
fn a_spindle_turned_by_hand_in_a_window_put_away_is_said_to_turn() {
    let mut s = Screenless::new();
    s.a.conn.kind = LinkKind::Rs232;
    s.a.conn.rs232_port = "eh3d-test-no-such-port".into();
    s.a.drill.engine.set_connection(s.a.conn.clone());
    s.a.act(Act::Show(Modal::Hand));
    s.a.hand.link = Some(Box::new(eh3d_drillpro::protocol::Simulator::default()));
    s.a.act(Act::HandAsk(handpanel::HandAsk::Spindle));
    s.a.act(Act::HandAnswer(true));
    let began = Instant::now();
    while s.a.hand.session.as_ref().map(HandSession::state) != Some(HandState::Running) {
        assert!(began.elapsed() < Duration::from_secs(60), "never running");
        std::thread::sleep(Duration::from_millis(2));
    }
    s.idle();
    s.a.message = None;
    s.minimised = true;
    s.idle();
    assert!(s.a.message.is_some(), "nothing was said");
    // the owner of the machine wants it left turning
    assert!(s.a.hand_busy());
    s.a.hand_stop();
}

#[test]
fn one_escape_stops_the_head_while_the_panel_asks_something() {
    let mut s = Screenless::new();
    s.a.conn.kind = LinkKind::Rs232;
    s.a.conn.rs232_port = "eh3d-test-no-such-port".into();
    s.a.apply_conn();
    s.a.jog_ui.open = true;
    s.a.jog_ui.live = true;
    s.a.jog_ui.ask = Some(jogpanel::Ask::End {
        close: false,
        then: None,
    });
    s.escape();
    assert!(s.a.jog_ui.ask.is_none());
    assert!(!s.a.jog_ui.live, "the session went on");
}

/// Where the handle of the emergency button is from the middle of the button.
const HANDLE: Vec2 = Vec2::new(-82.0, 0.0);

impl Screenless {
    fn touch(id: u64, phase: egui::TouchPhase, pos: Pos2) -> egui::Event {
        egui::Event::Touch {
            device_id: egui::TouchDeviceId(0),
            id: egui::TouchId(id),
            phase,
            pos,
            force: None,
        }
    }

    /// The first finger goes down, as the window gets it: the touch and the pointer that stands in for it.
    fn finger_down(&mut self, at: Pos2) {
        self.step(
            0.5,
            vec![
                Self::touch(1, egui::TouchPhase::Start, at),
                egui::Event::PointerMoved(at),
                Self::button(at, PointerButton::Primary, true),
            ],
        );
    }

    fn finger_move(&mut self, to: Pos2) {
        self.step(
            0.05,
            vec![
                Self::touch(1, egui::TouchPhase::Move, to),
                egui::Event::PointerMoved(to),
            ],
        );
    }

    fn finger_up(&mut self, at: Pos2) {
        self.step(
            0.05,
            vec![
                Self::touch(1, egui::TouchPhase::End, at),
                Self::button(at, PointerButton::Primary, false),
                egui::Event::PointerGone,
            ],
        );
    }

    fn finger_drag(&mut self, from: Pos2, by: Vec2) {
        self.finger_down(from);
        for k in 1..=10 {
            self.finger_move(from + by * (k as f32 / 10.0));
        }
        self.finger_up(from + by);
        self.idle();
    }
}

#[test]
fn a_finger_moves_the_emergency_button_by_the_handle_beside_it() {
    let mut s = Screenless::new();
    let at = s.at(Act::Emergency);
    let place = s.a.settings.estop_pos;
    s.finger_drag(at + HANDLE, Vec2::new(-200.0, 150.0));
    let now = s.a.settings.estop_pos;
    assert!(
        now.0 < place.0 - 150.0 && now.1 > place.1 + 100.0,
        "{place:?} -> {now:?}"
    );
    assert!(!s.a.estop, "moving it is not pressing it");
}

#[test]
fn a_finger_on_the_emergency_button_stops_at_once_and_does_not_move_it() {
    let mut s = Screenless::new();
    s.start();
    let at = s.at(Act::Emergency);
    let place = s.a.settings.estop_pos;
    s.finger_down(at);
    assert!(s.a.running.is_none() && s.a.estop, "the finger is down");
    s.finger_move(at + Vec2::new(-120.0, 60.0));
    s.finger_up(at + Vec2::new(-120.0, 60.0));
    assert_eq!(s.a.settings.estop_pos, place);
    assert!(s.a.estop);
}

#[test]
fn the_handle_does_not_move_the_emergency_button_while_the_machine_works() {
    let mut s = Screenless::new();
    s.start();
    let at = s.at(Act::Emergency);
    let place = s.a.settings.estop_pos;
    s.finger_drag(at + HANDLE, Vec2::new(-200.0, 150.0));
    assert_eq!(s.a.settings.estop_pos, place);
}

#[test]
fn a_second_finger_on_the_emergency_button_stops_while_another_holds_the_screen() {
    let mut s = Screenless::new();
    s.start();
    let at = s.at(Act::Emergency);
    s.finger_down(Pos2::new(600.0, 400.0));
    // only the first finger stands in for the pointer: the second one comes as a touch alone
    s.step(
        0.05,
        vec![Screenless::touch(2, egui::TouchPhase::Start, at)],
    );
    assert!(s.a.running.is_none() && s.a.estop);
}

#[test]
fn a_double_tap_on_the_handle_puts_the_emergency_button_back() {
    let mut s = Screenless::new();
    s.a.settings.estop_pos = (700.0, 400.0);
    s.idle();
    let grip = s.at(Act::Emergency) + HANDLE;
    s.finger_down(grip);
    s.finger_up(grip);
    s.step(
        0.0,
        vec![
            Screenless::touch(1, egui::TouchPhase::Start, grip),
            egui::Event::PointerMoved(grip),
            Screenless::button(grip, PointerButton::Primary, true),
        ],
    );
    s.finger_up(grip);
    s.idle();
    assert_eq!(s.a.settings.estop_pos, crate::launcher::DEFAULT_ESTOP);
    assert!(!s.a.estop);
}

#[test]
fn the_handle_is_clear_of_the_emergency_button_wherever_the_button_is() {
    let mut s = Screenless::new();
    for place in [(0.0, 0.0), (90.0, 300.0), (700.0, 400.0), (5000.0, 5000.0)] {
        s.a.settings.estop_pos = place;
        s.idle();
        let zone = |z: Zone| {
            s.a.zones
                .iter()
                .rev()
                .find(|(_, h)| *h == z)
                .map(|(r, _)| *r)
                .unwrap_or_else(|| panic!("no {z:?} at {place:?}"))
        };
        let (stop, grip) = (zone(Zone::Estop), zone(Zone::EstopGrip));
        assert!(!stop.intersects(grip), "{place:?}: {stop:?} {grip:?}");
        assert!(grip.min.x >= 0.0 && grip.max.x <= 1600.0, "{place:?}");
    }
}

#[test]
fn a_stop_that_is_on_keeps_its_button_when_the_button_is_switched_off() {
    let mut s = Screenless::new();
    s.start();
    let at = s.at(Act::Emergency);
    s.click(at);
    assert!(s.a.estop);
    s.a.settings.emergency = false;
    s.idle();
    let at = s.at(Act::Emergency);
    s.hold(at, 1.2);
    assert!(!s.a.estop, "the stop cannot be released");
}

#[test]
fn the_last_tools_of_a_long_job_are_reached_above_the_foot_of_the_window() {
    let mut s = Screenless::new();
    let file = std::env::temp_dir().join(format!("eh3d-bg-many-{}.ncd", std::process::id()));
    let mut text = String::from("M48\n;FILE_FORMAT=3:3\nINCH,TZ\n%\n");
    // the table of the drilling program has fifteen places: a job that fills them all is longer than the window
    for n in 1..=15 {
        text.push_str(&format!("T{n:02}\nX{}Y984\n", 500 + n * 100));
    }
    text.push_str("M30\n");
    std::fs::write(&file, text).unwrap();
    s.a.open_path(&file);
    s.a.show_modal(Modal::Tools);
    s.idle();
    let named = s.a.used_tools(Program::Drill);
    assert_eq!(
        named.iter().filter_map(|r| r.name).count(),
        15,
        "the job of the test was not loaded"
    );
    let last = Act::ToolDefault(Program::Drill, 14);
    let drawn = |s: &Screenless, act: Act| {
        s.a.hits
            .iter()
            .any(|(_, h)| format!("{h:?}") == format!("{act:?}"))
    };
    assert!(
        !drawn(&s, last),
        "the last row is painted outside its place"
    );
    s.a.bar_wheel(Bar::ToolsWindow, 40);
    s.idle();
    let row = s.at(last);
    let foot = s.at(Act::ResetHoles);
    assert!(row.y < foot.y, "the last row is under the foot");
    let _ = std::fs::remove_file(&file);
}
