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

/// How the stand-in answers a stop: it takes it and the job ends, it refuses it, it never answers, or it takes it and the job goes on.
const TAKES: u8 = 0;
const REFUSES: u8 = 1;
const SILENT: u8 = 2;
#[allow(dead_code)]
const RUNS_ON: u8 = 3;

#[derive(Default)]
struct Server {
    mode: AtomicU8,
    ended: AtomicBool,
    seen: Mutex<Vec<String>>,
}

const MACHINE_STOP: &str = "POST /api/v1/machines/m1/stop";
const JOB_CANCEL: &str = "POST /api/v1/jobs/j1/cancel";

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
