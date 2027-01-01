// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/serverstop_tests.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A job that runs on the EH3D server, and the ways of the window that must stop it. The server is a stand-in on the local machine and the job is the
//! simulated board of the tests: nothing here touches a machine.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::*;
use crate::cli::Options;
use crate::serverstop_text as words;

/// How the stand-in answers a stop: it takes it and the job ends, it refuses it, it never answers, or it takes it and the job goes on.
const TAKES: u8 = 0;
const REFUSES: u8 = 1;
const SILENT: u8 = 2;
const RUNS_ON: u8 = 3;

#[derive(Default)]
struct Server {
    mode: AtomicU8,
    ended: AtomicBool,
    seen: Mutex<Vec<String>>,
}

const MACHINE: &str = "GET /api/v1/machines/m1";
const MACHINE_STOP: &str = "POST /api/v1/machines/m1/stop";
const JOB_CANCEL: &str = "POST /api/v1/jobs/j1/cancel";

/// The machine as the server gives it, with the same configuration as the window: the engine compares both before it sends the job.
fn machine_of_the_server() -> String {
    serde_json::json!({
        "id": "m1",
        "dcf": include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/DRILLPRO.DCF")),
        "rcf": include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/ROUTEPRO.RCF")),
    })
    .to_string()
}

impl Server {
    fn saw(&self, line: &str) -> usize {
        self.seen
            .lock()
            .unwrap()
            .iter()
            .filter(|l| *l == line)
            .count()
    }

    fn stops(&self) -> usize {
        self.saw(MACHINE_STOP) + self.saw(JOB_CANCEL)
    }

    fn answer(&self, mut stream: TcpStream) {
        let mut got = Vec::new();
        let mut part = [0u8; 4096];
        // the whole request: its head and the body its length says
        loop {
            let Ok(n) = stream.read(&mut part) else {
                return;
            };
            if n == 0 {
                return;
            }
            got.extend_from_slice(&part[..n]);
            let text = String::from_utf8_lossy(&got);
            if let Some((head, body)) = text.split_once("\r\n\r\n") {
                let length = head
                    .lines()
                    .filter_map(|l| l.split_once(':'))
                    .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                    .and_then(|(_, v)| v.trim().parse::<usize>().ok())
                    .unwrap_or(0);
                if body.len() >= length {
                    break;
                }
            }
        }
        let text = String::from_utf8_lossy(&got);
        let mut words = text.split_whitespace();
        let line = format!(
            "{} {}",
            words.next().unwrap_or(""),
            words.next().unwrap_or("")
        );
        self.seen.lock().unwrap().push(line.clone());
        let mode = self.mode.load(Ordering::SeqCst);
        let stop = line == MACHINE_STOP || line == JOB_CANCEL;
        if stop && mode == SILENT {
            return;
        }
        if stop && mode == TAKES {
            self.ended.store(true, Ordering::SeqCst);
        }
        let ended = self.ended.load(Ordering::SeqCst);
        let state = if ended { "cancelled" } else { "running" };
        let (status, body) = if stop && mode == REFUSES {
            (403, r#"{"error":"forbidden","detail":""}"#.to_string())
        } else if line == MACHINE {
            (200, machine_of_the_server())
        } else if line == MACHINE_STOP {
            (200, r#"{"ok":true,"stopped":true,"job":"j1"}"#.to_string())
        } else if line == "POST /api/v1/machines/m1/jobs" {
            (200, r#"{"id":"j1","view":{}}"#.to_string())
        } else if line == "GET /api/v1/jobs/j1" {
            (
                200,
                format!(r#"{{"id":"j1","state":"{state}","holes_done":0}}"#),
            )
        } else if line.starts_with("POST /api/v1/jobs/j1/") {
            (200, r#"{"ok":true}"#.to_string())
        } else {
            (404, r#"{"error":"not_found","detail":""}"#.to_string())
        };
        let _ = write!(
            stream,
            "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\nconnection: close\r\ncontent-length: {}\r\n\r\n{body}",
            body.len()
        );
    }
}

fn server(mode: u8) -> (Arc<Server>, String) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let server = Arc::new(Server::default());
    server.mode.store(mode, Ordering::SeqCst);
    let s = server.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let s = s.clone();
            std::thread::spawn(move || s.answer(stream));
        }
    });
    (server, address)
}

fn app() -> App {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let dir: PathBuf =
        std::env::temp_dir().join(format!("eh3d-bg-serverstop-{}-{n}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    for f in [
        "DRILLPRO.DCF",
        "DRILLPRO.DTD",
        "ROUTEPRO.RCF",
        "ROUTEPRO.RTD",
        "05_small_board.ncd",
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

/// Ticks the window until `done` says so, for at most ten seconds.
fn until(a: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    let limit = Instant::now() + Duration::from_secs(10);
    while !done(a) {
        assert!(Instant::now() < limit, "never happened: {what}");
        a.tick();
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// A window with a job that runs on the stand-in server.
fn running(mode: u8) -> (App, Arc<Server>) {
    let (server, address) = server(mode);
    let mut a = app();
    a.conn.kind = LinkKind::Server;
    a.conn.server_address = address;
    a.conn.server_token = "program-token".to_string();
    a.conn.server_machine = "m1".to_string();
    a.conn.server_timeout_s = 2;
    a.conn.server_retries = 0;
    a.apply_conn();
    a.act(Act::Start);
    if a.summary_ask.is_some() {
        a.act(Act::Summary(true));
    }
    assert!(
        a.running.is_some(),
        "the job did not start: {:?}",
        a.message
    );
    let s = server.clone();
    until(&mut a, "the job is followed", |_| {
        s.saw("GET /api/v1/jobs/j1") > 0
    });
    assert!(
        server.saw(MACHINE) > 0,
        "the machine of the server was not read"
    );
    (a, server)
}

/// Waits for a stop to reach the server.
fn reaches(a: &mut App, server: &Server) {
    until(a, "a stop reaches the server", |_| server.stops() > 0);
}

#[test]
fn the_stop_button_stops_the_job_on_the_server() {
    let (mut a, server) = running(TAKES);
    a.act(Act::Stop);
    reaches(&mut a, &server);
}

#[test]
fn the_emergency_button_stops_the_job_on_the_server() {
    let (mut a, server) = running(TAKES);
    a.act(Act::Emergency);
    reaches(&mut a, &server);
}

#[test]
fn going_back_stops_the_job_on_the_server() {
    let (mut a, server) = running(TAKES);
    a.act(Act::Back);
    reaches(&mut a, &server);
}

#[test]
fn closing_the_window_stops_the_job_on_the_server() {
    let (a, server) = running(TAKES);
    drop(a);
    let limit = Instant::now() + Duration::from_secs(5);
    while server.stops() == 0 {
        assert!(Instant::now() < limit, "no stop reached the server");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn banner(a: &App) -> String {
    a.server_banner().map(|b| b.0).unwrap_or_default()
}

#[test]
fn the_machine_is_stopped_and_the_window_says_so_only_when_the_server_shows_it() {
    let (mut a, server) = running(TAKES);
    a.act(Act::Stop);
    // nothing is said to have stopped before the server answers
    assert!(a.running.is_some());
    assert_eq!(banner(&a), words::sending(a.lang));
    until(&mut a, "the job is let go", |a| a.running.is_none());
    assert_eq!(banner(&a), words::confirmed(a.lang));
    assert!(server.saw(MACHINE_STOP) > 0);
}

#[test]
fn esc_and_the_abort_of_a_question_send_the_stop_too() {
    for way in 0..2 {
        let (mut a, server) = running(TAKES);
        if way == 0 {
            a.escape_pressed();
        } else {
            a.act(Act::Answer(false));
        }
        until(&mut a, "the job is let go", |a| a.running.is_none());
        assert!(server.saw(MACHINE_STOP) > 0, "way {way}");
    }
}

#[test]
fn a_refused_stop_an_unanswered_one_and_a_job_that_goes_on_are_not_told_as_stopped() {
    for mode in [REFUSES, SILENT, RUNS_ON] {
        let (mut a, _server) = running(mode);
        let lang = a.lang;
        a.act(Act::Stop);
        let again = words::again(lang);
        until(&mut a, "the failure is said", |a| banner(a).contains(again));
        let said = banner(&a);
        let expected = match mode {
            REFUSES => words::refused(lang),
            SILENT => words::no_answer(lang),
            _ => words::unconfirmed(lang),
        };
        let start = expected.split("{why}").next().unwrap();
        assert!(said.starts_with(start), "mode {mode}: {said}");
        assert!(!said.contains(words::confirmed(lang)), "{said}");
        // the job is still the window's: nothing else starts and Stop stays at hand
        assert!(a.running.is_some() && a.job_buttons().2, "mode {mode}");
        assert!(!a.job_buttons().0, "mode {mode}");
    }
}

#[test]
fn stop_sends_it_again_and_the_job_ends_once_the_server_takes_it() {
    let (mut a, server) = running(REFUSES);
    a.act(Act::Stop);
    let again = words::again(a.lang);
    until(&mut a, "the refusal is said", |a| banner(a).contains(again));
    server.mode.store(TAKES, Ordering::SeqCst);
    a.act(Act::Stop);
    until(&mut a, "the job is let go", |a| a.running.is_none());
    assert!(server.saw(MACHINE_STOP) >= 2);
}

#[test]
fn closing_waits_for_the_server_and_then_closes() {
    let (mut a, server) = running(TAKES);
    assert!(!a.close_asked(), "closed before the question");
    assert_eq!(server.stops(), 0, "stopped before the person answered");
    a.act(Act::LeaveJob(true));
    // the window asks to close again and is held until the server answers
    assert!(!a.close_asked(), "closed before the stop");
    until(&mut a, "the window closes", |a| a.close);
    assert!(a.running.is_none() && a.close_asked());
    assert!(server.saw(MACHINE_STOP) > 0);
}

#[test]
fn closing_or_going_back_again_leaves_after_a_stop_that_was_not_confirmed() {
    let (mut a, _server) = running(REFUSES);
    a.act(Act::Back);
    assert!(a.screen == Screen::Viewer);
    let again = words::again(a.lang);
    until(&mut a, "the refusal is said", |a| banner(a).contains(again));
    assert!(a.screen == Screen::Viewer && !a.close);
    assert!(a.close_asked(), "the second time it leaves");
    a.act(Act::Back);
    assert!(a.screen == Screen::Launcher);
}

#[test]
fn a_stop_that_is_not_answered_can_be_sent_again_after_a_few_seconds() {
    let (mut a, _server) = running(SILENT);
    a.act(Act::Stop);
    let early = Instant::now() - Duration::from_secs(4);
    match a.server_job.as_mut().map(|j| &mut j.phase) {
        Some(super::serverstop::Phase::Stopping { since, .. }) => *since = early,
        _ => panic!("the stop is not on its way"),
    }
    a.server_stop();
    match a.server_job.as_ref().map(|j| &j.phase) {
        Some(super::serverstop::Phase::Stopping { since, .. }) => {
            assert!(*since > early, "the second press sent nothing")
        }
        _ => panic!("the stop is not on its way"),
    }
}

#[test]
fn sending_the_stop_again_does_not_start_the_wait_of_back_over() {
    let (mut a, _server) = running(SILENT);
    a.act(Act::Back);
    let early = Instant::now() - Duration::from_secs(6);
    match a.server_job.as_mut().map(|j| &mut j.phase) {
        Some(super::serverstop::Phase::Stopping { since, asked, .. }) => {
            *since = early;
            *asked = early;
        }
        _ => panic!("the stop is not on its way"),
    }
    // sent again, as a press between two of Back would
    a.server_stop();
    a.act(Act::Back);
    assert!(a.screen == Screen::Launcher, "held by the stop sent again");
}

#[test]
fn a_certificate_accepted_while_the_job_runs_is_the_one_of_its_stop() {
    let (mut a, _server) = running(TAKES);
    let pin = "b".repeat(64);
    a.conn.server_tls_pin = pin.clone();
    let address = std::mem::replace(&mut a.conn.server_address, "other:1".to_string());
    a.server_pin_accepted();
    let of_the_job = |a: &App| a.server_job.as_ref().map(|j| j.link.server_tls_pin.clone());
    assert_eq!(of_the_job(&a), Some(String::new()), "another server");
    a.conn.server_address = address;
    a.server_pin_accepted();
    assert_eq!(of_the_job(&a), Some(pin));
}
