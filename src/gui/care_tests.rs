// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/care_tests.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What the window must not do by mistake to a machine or to a person's work: a connection that was looked at and not saved, a start under a stop, a job that
//! goes on somewhere else after a cut, a file that takes the place of another one or of unsaved changes. Only the simulator and names of ports that do not exist.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::*;
use crate::cli::Options;

/// A port name that no computer has: a link that is opened to it fails.
const NO_PORT: &str = "eh3d-test-no-such-port";

fn folder(name: &str) -> PathBuf {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("eh3d-bg-care-{}-{n}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for f in [
        "DRILLPRO.DCF",
        "DRILLPRO.DTD",
        "ROUTEPRO.RCF",
        "ROUTEPRO.RTD",
        "05_small_board.ncd",
        "05_board_outline.plt",
        "06_owl.ncd",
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

fn window(dir: &Path) -> App {
    let mut a = App::new(&Options {
        data: Some(dir.to_path_buf()),
        screen: Some(Screen::Viewer),
        ..Default::default()
    });
    a.fixed_dt = Some(0.001);
    a.archive_dir = dir.join("work");
    a
}

/// A window with the drilling and the routing of the small board.
fn app(name: &str) -> (App, PathBuf) {
    let dir = folder(name);
    let mut a = window(&dir);
    a.open_path(&dir.join("05_small_board.ncd"));
    a.open_path(&dir.join("05_board_outline.plt"));
    a.message = None;
    a.modal = None;
    (a, dir)
}

/// The real link of the window, to a port that does not exist.
fn real_link(a: &mut App) {
    a.conn.kind = LinkKind::Rs232;
    a.conn.rs232_port = NO_PORT.into();
    a.apply_conn();
}

/// Ticks the window until `done` says so, for at most a minute.
fn until(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    let limit = Instant::now() + Duration::from_secs(60);
    while !done(a) {
        assert!(Instant::now() < limit, "never happened: {what}");
        a.tick();
    }
}

fn holes(a: &App) -> Vec<(f64, f64)> {
    a.drill
        .scene
        .holes
        .iter()
        .map(|h| (h.x_mm, h.y_mm))
        .collect()
}

#[test]
fn a_connection_looked_at_and_not_saved_is_not_the_one_a_job_starts_with() {
    let (mut a, _) = app("draft");
    a.act(Act::Show(Modal::Connection));
    a.act(Act::ConnKind(LinkKind::Rs232));
    a.conn.rs232_port = NO_PORT.into();
    a.act(Act::CloseModal);
    a.act(Act::Start);
    assert_eq!(a.drill.engine.connection().kind, LinkKind::Demo);
    assert_eq!(a.conn.kind, LinkKind::Demo, "the draft stayed");
}

#[test]
fn a_stop_drops_a_summary_that_waits() {
    for emergency in [true, false] {
        let (mut a, _) = app("summary-stop");
        a.summary_ask = Some((Program::Drill, 0, vec!["x".into()]));
        if emergency {
            a.act(Act::Emergency);
        } else {
            a.act(Act::Stop);
        }
        assert!(a.summary_ask.is_none(), "emergency {emergency}");
    }
}

#[test]
fn the_numbers_of_the_job_do_not_change_under_a_summary_that_waits() {
    let (mut a, _) = app("summary-lock");
    let rows = |a: &App| -> Vec<Vec<String>> {
        a.drill
            .engine
            .tool_rows()
            .into_iter()
            .map(|r| r.cells)
            .collect()
    };
    let before = rows(&a);
    a.summary_ask = Some((Program::Drill, 0, vec!["x".into()]));
    for col in 0..4 {
        a.tool_adjust(Program::Drill, 0, col, 1.0);
        a.tool_set(Program::Drill, 0, col, 1.0);
    }
    a.tool_default(Program::Drill, 0);
    a.tools_defaults();
    assert_eq!(rows(&a), before);
    let table = a.table;
    for i in 0..crate::machines::models().len() {
        a.apply_model_with(i, false);
    }
    assert_eq!(a.table, table);
}

#[test]
fn a_stop_on_a_real_machine_warns_that_the_tool_may_still_be_in_the_board() {
    let (mut a, _) = app("stop-warning");
    real_link(&mut a);
    a.running = Some(Program::Drill);
    a.message = None;
    a.act(Act::Stop);
    assert!(a.message.is_some());
}

#[test]
fn a_drilling_file_that_does_not_load_does_not_lend_its_name_to_the_job_before() {
    let (mut a, dir) = app("failed-load");
    let bad = dir.join("bad.ncd");
    std::fs::write(&bad, "this is not a drilling file\n").unwrap();
    a.open_path(&bad);
    assert_eq!(a.drill_path, Some(dir.join("05_small_board.ncd")));
    assert!(a.message.is_some());
}

#[test]
fn a_scale_that_the_contour_does_not_take_is_said() {
    let (mut a, dir) = app("scale-route");
    a.drill.engine.settings_mut().unwrap().scale = (1.001, 1.001);
    a.drill.engine.settings_changed();
    a.message = None;
    a.open_path(&dir.join("05_board_outline.plt"));
    assert!(a.message.is_some());
}

#[test]
fn a_move_and_a_mirror_take_the_scale_of_the_machine_out_once() {
    let (mut a, dir) = app("scale-edit");
    a.drill.engine.settings_mut().unwrap().scale = (1.01, 1.01);
    a.drill.engine.settings_changed();
    a.open_path(&dir.join("05_small_board.ncd"));
    let before = holes(&a);
    a.sel_paths.clear();
    a.sel_holes = (0..before.len()).collect();
    a.move_selection(50.0, 0.0);
    for (was, is) in before.iter().zip(holes(&a)) {
        assert!((is.0 - was.0 - 50.0).abs() < 0.05, "{was:?} {is:?}");
    }
    let board = a.board().unwrap();
    let old = holes(&a);
    a.mirror_work(true);
    let new = holes(&a);
    let sum = new[0].0 + old[0].0;
    for (o, n) in old.iter().zip(&new) {
        assert!((o.0 + n.0 - sum).abs() < 0.05);
    }
    let after = a.board().unwrap();
    assert!((after.0 - board.0).abs() < 0.2 && (after.2 - board.2).abs() < 0.2);
}

#[test]
fn the_options_of_the_pictures_do_not_move_a_real_machine() {
    let dir = folder("auto");
    let connection = dir.join("machine.cfg");
    std::fs::write(
        &connection,
        format!("connection = rs232\nrs232_port = {NO_PORT}\n"),
    )
    .unwrap();
    let a = App::new(&Options {
        data: Some(dir.clone()),
        connection: Some(connection),
        screen: Some(Screen::Viewer),
        start: true,
        auto_ok: true,
        ..Default::default()
    });
    assert!(a.start_at_frame.is_none());
    assert!(!a.auto_ok);
    assert!(a.message.is_some());
}

#[test]
fn a_clearance_typed_in_the_bar_does_not_move_the_measured_places() {
    let (mut a, _) = app("bar");
    let automatic = crate::machines::models()
        .iter()
        .position(|m| m.change == crate::machines::ToolChange::Automatic)
        .unwrap();
    a.apply_model_with(automatic, false);
    let slot = |index, x_mm, y_mm| eh3d_bungard_formats::config::AtcSlot {
        index,
        x_mm,
        y_mm,
        z_mm: 5.0,
    };
    let measured = vec![
        slot(1, 10.0, 10.0),
        slot(2, 30.0, 25.0),
        slot(3, 50.0, 10.0),
    ];
    a.drill.engine.settings_mut().unwrap().atc = measured.clone();
    a.bar_adjust(super::extra::Field::BarClear, 1.0);
    a.bar_adjust(super::extra::Field::BarToolLen, 1.0);
    assert_eq!(a.drill.engine.settings().unwrap().atc, measured);
}

#[test]
fn the_link_is_not_tried_while_a_job_has_the_machine() {
    let (mut a, _) = app("test-link");
    a.running = Some(Program::Drill);
    a.act(Act::ConnTest);
    assert!(a.conn_rx.is_none());
    assert!(a.message.is_some());
}

#[test]
fn saving_the_connection_keeps_a_machine_file_that_cannot_be_read() {
    let (mut a, dir) = app("latin1");
    let file = dir.join("latin1.cfg");
    let old = b"# caf\xe9\nx_search_hz = 2700\n".to_vec();
    std::fs::write(&file, &old).unwrap();
    a.conn_path = file.clone();
    a.act(Act::ConnSave);
    assert_eq!(std::fs::read(&file).unwrap(), old);
    assert!(a.message.is_some());
}

#[test]
fn saving_the_settings_of_the_window_keeps_a_file_that_cannot_be_read() {
    let dir = folder("settings");
    let file = dir.join("bungard-gui.cfg");
    let old = b"lang = es\n\xff\n".to_vec();
    std::fs::write(&file, &old).unwrap();
    assert!(launcher::Settings::default().save(&file).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), old);
}

#[test]
fn a_path_is_not_done_until_the_machine_goes_on_from_it() {
    let (mut a, _) = app("passes");
    let n = a.route.scene.paths[0].points.len();
    a.route.scene.paths[0].reached = n;
    a.running = Some(Program::Route);
    // one path: the first pass of it over is not the path done
    assert_eq!(a.work_done(Program::Route), 0);
}

/// A window whose job was cut, and the window that opens after it and accepts to go on.
fn cut_and_resume(name: &str, before: impl FnOnce(&mut App)) -> (App, App) {
    let (mut a, dir) = app(name);
    let file = dir.join("recovery.cfg");
    a.recovery_path = Some(file.clone());
    before(&mut a);
    a.act(Act::Start);
    assert!(a.running.is_some(), "did not start: {:?}", a.message);
    a.recovery_done = usize::MAX;
    a.recovery_at = None;
    a.save_recovery();
    let mut b = window(&dir);
    b.recovery_path = Some(file);
    b.offer_resume();
    assert!(b.resume.is_some(), "nothing was offered");
    b.resume_job();
    (a, b)
}

#[test]
fn a_job_that_started_at_a_tool_goes_on_from_that_tool() {
    let (a, b) = cut_and_resume("start-at", |a| {
        let tool = a.job_tool_order(Program::Drill)[1];
        a.job_route = false;
        a.toggle_start_at(Program::Drill, tool);
    });
    assert!(!a.start_at.is_empty());
    assert_eq!(b.start_at, a.start_at);
}

#[test]
fn a_turned_job_goes_on_turned() {
    let (a, b) = cut_and_resume("turned", |a| {
        a.job_route = false;
        a.rotate_work(2);
    });
    assert_eq!(b.rotation, 2, "{:?}", b.message);
    // one step of the machine of difference is the rounding of the board brought back to its place
    assert_eq!(holes(&a).len(), holes(&b).len());
    for (p, q) in holes(&a).iter().zip(holes(&b)) {
        assert!((p.0 - q.0).hypot(p.1 - q.1) < 0.03, "{p:?} {q:?}");
    }
}

#[test]
fn a_board_moved_and_not_saved_goes_on_where_it_was() {
    let (a, b) = cut_and_resume("moved", |a| {
        a.job_route = false;
        a.shift_design(5.0, 0.0);
    });
    assert!(b.running.is_some(), "{:?}", b.message);
    assert_eq!(holes(&a), holes(&b));
}

#[test]
fn a_routing_job_with_tabs_is_cut_again_from_its_start() {
    let (mut a, dir) = app("tabs");
    let file = dir.join("recovery.cfg");
    a.recovery_path = Some(file.clone());
    a.job_drill = false;
    a.act(Act::ToggleTabs);
    a.act(Act::Start);
    assert_eq!(a.running, Some(Program::Route), "{:?}", a.message);
    a.save_recovery();
    let text = std::fs::read_to_string(&file)
        .unwrap()
        .replace("done=0", "done=1");
    std::fs::write(&file, text).unwrap();
    let mut b = window(&dir);
    b.recovery_path = Some(file);
    b.offer_resume();
    b.resume_job();
    assert_eq!(b.running, Some(Program::Route), "{:?}", b.message);
    assert_eq!(b.resume_skip, 0);
}

#[test]
fn the_routing_that_waits_in_a_load_of_the_rack_is_kept_for_after_a_cut() {
    let (mut a, _) = app("rack-queue");
    a.rack_active = true;
    a.rack_loads = vec![vec![(Program::Route, vec![1])]];
    a.running = Some(Program::Drill);
    let kept = a.recovery_now(Program::Drill);
    assert_eq!(kept.queue, vec!["route".to_string()]);
    assert!(kept.route.is_some());
}

#[test]
fn the_tools_of_an_earlier_load_of_the_rack_are_not_drilled_again_after_a_cut() {
    let (mut a, _) = app("rack-loads");
    let tools = a.job_tool_order(Program::Drill);
    assert!(tools.len() >= 2);
    a.auto_ok = true;
    a.rack_active = true;
    a.rack_loads = vec![
        vec![(Program::Drill, vec![tools[0]])],
        vec![(Program::Drill, vec![tools[1]])],
    ];
    a.rack_next();
    a.rack_go();
    assert!(a.running.is_some(), "{:?}", a.message);
    a.fixed_dt = Some(5.0);
    until(&mut a, "the second load is asked for", |a| {
        a.modal == Some(Modal::Rack)
    });
    a.fixed_dt = Some(0.001);
    a.rack_go();
    assert!(a.running.is_some(), "{:?}", a.message);
    let file = folder("rack-kept").join("recovery.cfg");
    a.recovery_now(Program::Drill).save(&file).unwrap();
    let kept = std::fs::read_to_string(&file).unwrap();
    assert!(kept.contains(&format!("made=drill:{}", tools[0])), "{kept}");
}

#[test]
fn a_plot_with_a_move_over_several_lines_is_not_cut_in_part() {
    let (mut a, dir) = app("hpgl");
    let plot = dir.join("lines.plt");
    std::fs::write(&plot, "IN;SP1;PU0,0;PD400,0,\n400,400,\n800,800;\n").unwrap();
    a.open_path(&plot);
    assert_eq!(a.route_path, Some(dir.join("05_board_outline.plt")));
    assert!(a.message.is_some());
}

#[test]
fn a_turn_that_cannot_be_written_is_not_made() {
    let (mut a, dir) = app("turn-fail");
    std::fs::create_dir_all(dir.join("work")).unwrap();
    std::fs::write(dir.join("work").join("turned-1"), "in the way").unwrap();
    let before = holes(&a);
    a.rotate_work(1);
    assert_eq!(a.rotation, 0);
    assert_eq!(holes(&a), before);
    assert!(a.message.is_some());
}

#[test]
fn a_board_moved_in_the_window_is_not_sent_to_the_server_as_if_it_were_there() {
    let (mut a, _) = app("server-offset");
    a.job_route = false;
    a.conn.kind = LinkKind::Server;
    // nothing listens there
    a.conn.server_address = "127.0.0.1:1".into();
    a.conn.server_token = "program-token".into();
    a.conn.server_machine = "m1".into();
    a.conn.server_timeout_s = 2;
    a.conn.server_retries = 0;
    a.apply_conn();
    a.shift_design(10.0, 0.0);
    a.message = None;
    a.act(Act::Start);
    assert!(a.running.is_none() && a.summary_ask.is_none());
    assert!(a.message.is_some());
}

#[test]
fn the_speeds_of_the_hand_panel_are_not_offered_for_a_real_machine() {
    use super::jogpanel::JogAct;
    let (mut a, _) = app("jog-speed");
    real_link(&mut a);
    let before = a.jog_ui.jog.feed();
    a.act(Act::Jog(JogAct::Speed(crate::jog::Speed::Fast)));
    a.act(Act::Jog(JogAct::Speed(crate::jog::Speed::Slow)));
    a.act(Act::Jog(JogAct::Speed(crate::jog::Speed::Fast)));
    assert_eq!(a.jog_ui.jog.feed(), before);
    assert!(a.message.is_some());
}

#[test]
fn the_hand_panel_takes_the_surface_of_the_board_where_the_settings_say_it_is() {
    let (mut a, _) = app("z-limit");
    let s = a.drill.engine.settings_mut().unwrap();
    s.z_max_depth_mm = 10.0;
    s.base_mm = 3.0;
    s.board_mm = 2.0;
    assert_eq!(a.jog_board_z(), 5.0);
}

#[test]
fn another_file_does_not_take_the_place_of_changes_without_asking() {
    let (mut a, dir) = app("unsaved-load");
    a.sel_holes = [0].into();
    a.delete_selection();
    let edited = a.drill_path.clone();
    a.modal = None;
    a.open_path(&dir.join("06_owl.ncd"));
    assert_eq!(a.drill_path, edited);
    assert!(a.modal.is_some(), "nothing was asked");
    // without changes nothing is asked
    let (mut a, dir) = app("saved-load");
    a.open_path(&dir.join("06_owl.ncd"));
    assert_eq!(a.drill_path, Some(dir.join("06_owl.ncd")));
}

#[test]
fn the_window_does_not_close_over_changes_without_asking() {
    let (mut a, _) = app("unsaved-close");
    assert!(a.close_asked(), "nothing to lose");
    a.sel_holes = [0].into();
    a.delete_selection();
    a.modal = None;
    assert!(!a.close_asked());
    assert!(a.modal.is_some(), "nothing was asked");
}

#[test]
fn the_refusal_to_save_during_a_job_says_why() {
    let (mut a, _) = app("busy-save");
    a.running = Some(Program::Drill);
    a.act(Act::ConnSave);
    let stop = a.tr(Text::Stop).to_string();
    assert!(a.message.as_deref().is_some_and(|m| m != stop));
}

/// A window with a job running on the simulator.
fn at_work(name: &str) -> App {
    let (mut a, _) = app(name);
    a.act(Act::Start);
    if a.summary_ask.is_some() {
        a.act(Act::Summary(true));
    }
    assert!(a.job_in_hand(), "the job did not start: {:?}", a.message);
    a
}

#[test]
fn closing_with_a_job_in_hand_asks_and_keeping_working_stops_nothing() {
    let mut a = at_work("leave-keep");
    let before = a.modal;
    assert!(!a.close_asked(), "closed over a job");
    assert_eq!(a.modal, Some(Modal::LeaveJob));
    // asking again does not stack the question
    assert!(!a.close_asked());
    a.act(Act::LeaveJob(false));
    assert_eq!(a.modal, before);
    assert!(a.job_in_hand() && !a.close);
    // the X of the question keeps working too
    assert!(!a.close_asked());
    a.act(Act::CloseModal);
    assert_eq!(a.modal, before);
    assert!(a.job_in_hand() && !a.close);
}

#[test]
fn stop_and_exit_stops_the_job_and_closes() {
    let mut a = at_work("leave-stop");
    assert!(!a.close_asked());
    a.act(Act::LeaveJob(true));
    assert!(!a.job_in_hand(), "the job goes on");
    assert!(a.close && a.close_asked());
}

#[test]
fn a_step_smaller_than_the_board_is_warned() {
    let (mut a, _) = app("panel-step");
    a.panel.mode = PanelMode::Pitch;
    a.panel.columns = 2;
    a.panel.rows = 1;
    a.panel.spacing = (1.0, 1.0);
    a.apply_panel();
    let said = crate::care_text::panel_overlap(a.lang);
    assert_eq!(a.message.as_deref(), Some(said));
    a.message = None;
    a.panel.spacing = (500.0, 500.0);
    a.apply_panel();
    assert_eq!(a.message, None);
}

#[test]
fn a_box_opened_and_left_does_not_round_the_value() {
    let (mut a, _) = app("untouched-box");
    a.board.thickness_mm = 1.575;
    a.start_edit(numedit::EditTarget::BoardThickness, 0.0, 0.0, 100.0);
    a.commit_edit();
    assert_eq!(a.board.thickness_mm, 1.575);
}

#[test]
fn a_look_for_a_version_that_failed_is_not_counted() {
    let (mut a, _) = app("failed-look");
    a.settings.updates_last_check = 7;
    if let Ok(mut s) = a.upd.lock() {
        s.checked = true;
        s.busy = false;
        s.error = Some("no network".into());
    }
    a.upd_seen = false;
    a.upd_poll();
    assert_eq!(a.settings.updates_last_check, 7);
}

#[test]
fn a_recovery_file_that_cannot_be_written_is_said() {
    let (mut a, dir) = app("no-recovery");
    let path = dir.join("no-such-folder").join("job.recovery");
    a.recovery_path = Some(path.clone());
    a.running = Some(Program::Drill);
    a.recovery_done = usize::MAX;
    a.recovery_at = None;
    a.save_recovery();
    let said = a.message.clone().unwrap_or_default();
    assert!(said.contains("job.recovery"), "{said}");
    a.running = None;
}

#[test]
fn a_verdict_of_the_inspection_does_not_stay_for_another_board() {
    let (mut a, dir) = app("old-verdict");
    a.insp.report = Some(Ok(eh3d_inspect::Report {
        verdict: eh3d_inspect::Verdict::Ok,
        profile: String::new(),
        quality: None,
        holes: Vec::new(),
        milling: None,
        findings: Vec::new(),
        width_px: 0,
        height_px: 0,
    }));
    a.open_path(&dir.join("06_owl.ncd"));
    assert!(a.insp.report.is_none());
}
