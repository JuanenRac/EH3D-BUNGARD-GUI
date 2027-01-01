// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/serverstop.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The job of the window that runs on the EH3D server: it goes on when the window lets go of it, so every way of leaving it sends the stop to the server
//! first, the window stays on the job until the server shows that it ended, and a stop refused or not confirmed is said in a strip over everything.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use eh3d_drillpro::classic::engine::Outcome;
use eh3d_serverclient as sc;

use super::*;
use crate::serverstop::{self as wire, Report};
use crate::serverstop_text as words;

/// How long a stop on its way keeps the window before a second Back or close may leave it.
const HELD_AT_LEAST: Duration = Duration::from_secs(5);

/// How long a stop on its way is left alone before pressing again sends another one: a stop sent twice does no harm, one lost on the network does.
const STOP_AGAIN: Duration = Duration::from_secs(3);

/// Where the person wanted to go when the stop was sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Leave {
    Stay,
    Launcher,
    Close,
}

pub(super) enum Phase {
    /// The job is followed and nothing was asked of it.
    Following,
    /// The follower gave up: the server is being asked whether the machine has a job.
    Checking(Receiver<Option<bool>>, String),
    /// The stop is on its way.
    Stopping {
        rx: Receiver<Report>,
        accepted: bool,
        since: Instant,
        /// When the first of the stops that are on their way was sent: sending again does not start the wait of Back and close over.
        asked: Instant,
    },
    /// The job may still be running; `sent` once a stop was tried.
    NotStopped { text: String, sent: bool },
}

pub(super) struct ServerJob {
    pub(super) link: ConnectionConfig,
    program: Program,
    pub(super) phase: Phase,
    leave: Leave,
}

/// A client of the server of a connection, with its limits.
fn client_of(c: &ConnectionConfig) -> Result<sc::Client, String> {
    let link = crate::server_wire::Link {
        address: c.server_address.clone(),
        token: c.server_token.clone(),
        machine: c.server_machine.clone(),
        timeout_s: c.server_timeout_s,
        retries: c.server_retries,
        mdns: c.server_mdns,
        max_answer_mib: c.server_max_answer_mib,
        tls_pin: c.server_tls_pin.clone(),
    };
    link.settings().map(sc::Client::connect)
}

/// Sends the stop on a thread of its own and gives back what it tells.
fn send_stop(c: &ConnectionConfig, lang: sc::Lang) -> Receiver<Report> {
    let (tx, rx) = std::sync::mpsc::channel();
    let c = c.clone();
    std::thread::spawn(move || {
        let _t = crate::applog::thread_guard("server stop");
        let tell = |r: Report| {
            crate::applog::warn("safety", format!("stop of the job on the server: {r:?}"));
            let _ = tx.send(r);
        };
        match client_of(&c) {
            Ok(mut client) => wire::stop(
                &mut client,
                &c.server_machine,
                lang,
                c.server_retries,
                Duration::from_secs(c.server_timeout_s),
                tell,
            ),
            Err(why) => tell(Report::NoAnswer(why)),
        }
    });
    rx
}

impl App {
    fn server_lang(&self) -> sc::Lang {
        sc::Lang::from_tag(self.lang.code()).unwrap_or(sc::Lang::En)
    }

    /// The job of `program` has just started on the server: it is remembered until the server shows that it ended.
    pub(super) fn server_started(&mut self, program: Program) {
        self.server_note = None;
        let side = self.side_mut(program);
        let link = side.engine.connection();
        self.server_job =
            (link.kind == LinkKind::Server && side.engine.is_real_job()).then(|| ServerJob {
                link,
                program,
                phase: Phase::Following,
                leave: Leave::Stay,
            });
    }

    /// Whether a stop was asked for (or the follower was lost): the window no longer takes the job on by itself, nor answers its questions.
    pub(super) fn server_unsettled(&self) -> bool {
        self.server_job
            .as_ref()
            .is_some_and(|j| !matches!(j.phase, Phase::Following))
    }

    /// Sends the stop of the job on the server, again if the one before did not end it.
    pub(super) fn server_stop(&mut self) {
        let lang = self.server_lang();
        let Some(job) = self.server_job.as_mut() else {
            return;
        };
        if matches!(job.phase, Phase::Stopping { since, .. } if since.elapsed() < STOP_AGAIN) {
            return;
        }
        let rx = send_stop(&job.link, lang);
        let asked = match job.phase {
            Phase::Stopping { asked, .. } => asked,
            _ => Instant::now(),
        };
        job.phase = Phase::Stopping {
            rx,
            accepted: false,
            since: Instant::now(),
            asked,
        };
        let program = job.program;
        // the follower of the engine asks for the cancel of its own job too (and never starts one that is still being made)
        self.side_mut(program).engine.answer(false);
        // nothing that waits for this job goes on
        self.stage_wait = false;
        self.job_queue.clear();
        self.rack_clear();
    }

    /// Back or close with a job on the server: the stop goes first. `true` when the window may leave now.
    pub(super) fn server_leave(&mut self, to: Leave) -> bool {
        let Some(job) = self.server_job.as_mut() else {
            return true;
        };
        let may = match &job.phase {
            // the person has been told that it is not confirmed and asks again
            Phase::NotStopped { sent, .. } => *sent,
            Phase::Stopping { asked, .. } => {
                job.leave != Leave::Stay && asked.elapsed() >= HELD_AT_LEAST
            }
            Phase::Following | Phase::Checking(..) => false,
        };
        if !may {
            job.leave = to;
            self.server_stop();
        }
        may
    }

    /// The person accepted a new certificate of the server: the stop of a job that runs on that server is sent with it from now on.
    pub(super) fn server_pin_accepted(&mut self) {
        if let Some(job) = &mut self.server_job {
            if job.link.server_address == self.conn.server_address {
                job.link.server_tls_pin = self.conn.server_tls_pin.clone();
            }
        }
    }

    /// Whether a stop of the job on the server is on its way, or was tried and not confirmed.
    pub(super) fn server_stop_sent(&self) -> bool {
        self.server_job.as_ref().is_some_and(|j| {
            matches!(
                j.phase,
                Phase::Stopping { .. } | Phase::NotStopped { sent: true, .. }
            )
        })
    }

    /// The window is asked to close; `false` keeps it open until the person answers about the job and the server answers for the stop.
    pub(super) fn close_asked(&mut self) -> bool {
        if self.ask_before_leaving_job() {
            self.close = false;
            return false;
        }
        let may = self.server_leave(Leave::Close);
        if !may || self.ask_before_closing() {
            self.close = false;
            return false;
        }
        may
    }

    /// The follower of the engine gave up on a job nobody asked to stop: what runs on the machine is asked before the job is let go.
    pub(super) fn server_lost(&mut self, why: String) {
        let lang = self.server_lang();
        let Some(job) = self.server_job.as_mut() else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let link = job.link.clone();
        std::thread::spawn(move || {
            let _t = crate::applog::thread_guard("server check");
            let idle = client_of(&link)
                .ok()
                .and_then(|mut c| wire::machine_is_idle(&mut c, &link.server_machine, lang));
            let _ = tx.send(idle);
        });
        job.phase = Phase::Checking(rx, why);
    }

    /// What has come of a job that was told to stop (or was lost): called instead of the advance of the job while it is unsettled.
    pub(super) fn server_tick(&mut self) {
        let Some(mut job) = self.server_job.take() else {
            return;
        };
        let side = self.side_mut(job.program);
        let following = side.engine.is_real_job() && side.engine.tick_for(0.0);
        // only a run that is still there says how it ended
        let outcome = (side.engine.is_real_job() && !following).then(|| side.engine.outcome());
        let lang = self.lang;
        let mut end = None;
        match &mut job.phase {
            Phase::Following => {}
            Phase::Checking(rx, why) => match rx.try_recv() {
                Ok(Some(true)) => {
                    // the server says the machine has no job: the run failed, and it is said as it came
                    self.message = Some(std::mem::take(why));
                    end = Some(words::no_job(lang));
                }
                Ok(_) | Err(TryRecvError::Disconnected) => {
                    job.phase = Phase::NotStopped {
                        text: words::lost(lang).replace("{why}", why),
                        sent: false,
                    };
                }
                Err(TryRecvError::Empty) => {}
            },
            Phase::Stopping {
                rx,
                accepted,
                since,
                ..
            } => {
                if outcome == Some(Outcome::Cancelled) {
                    end = Some(words::confirmed(lang));
                } else {
                    let mut failed = None;
                    loop {
                        match rx.try_recv() {
                            Ok(Report::Accepted) => *accepted = true,
                            Ok(Report::Ended) => end = Some(words::confirmed(lang)),
                            Ok(Report::Finished) => end = Some(words::finished(lang)),
                            // with a follower that still follows, its own reading of the job is waited for
                            Ok(Report::NoJob) if !following => end = Some(words::no_job(lang)),
                            Ok(Report::NoJob) => {}
                            Ok(Report::Refused(why)) => {
                                failed = Some(words::refused(lang).replace("{why}", &why))
                            }
                            Ok(Report::NoAnswer(why)) => {
                                failed = Some(words::no_answer(lang).replace("{why}", &why))
                            }
                            Ok(Report::Unconfirmed) => {
                                failed = Some(words::unconfirmed(lang).to_string())
                            }
                            Err(TryRecvError::Empty) => break,
                            Err(TryRecvError::Disconnected) => {
                                // the thread is gone: a stop with no outcome is not a confirmed one
                                if failed.is_none()
                                    && since.elapsed()
                                        >= Duration::from_secs(job.link.server_timeout_s)
                                {
                                    failed = Some(words::unconfirmed(lang).to_string());
                                }
                                break;
                            }
                        }
                    }
                    if end.is_none() && outcome == Some(Outcome::Completed) {
                        end = Some(words::finished(lang));
                    }
                    if let Some(text) = failed {
                        job.phase = Phase::NotStopped { text, sent: true };
                    }
                }
            }
            Phase::NotStopped { .. } => match outcome {
                Some(Outcome::Cancelled) => end = Some(words::confirmed(lang)),
                Some(Outcome::Completed) => end = Some(words::finished(lang)),
                _ => {}
            },
        }
        match end {
            Some(note) => self.server_settled(job, note),
            None => self.server_job = Some(job),
        }
    }

    /// The server has shown that the job is over: the window lets go of it and goes where the person wanted.
    fn server_settled(&mut self, job: ServerJob, note: &str) {
        crate::applog::info("job", format!("the job on the server is over: {note}"));
        self.server_note = Some(note.to_string());
        if self.running == Some(Program::Drill) {
            self.count_holes();
        }
        self.running = None;
        self.clear_recovery();
        self.rack_clear();
        self.m3d.finish();
        match job.leave {
            Leave::Stay => {}
            Leave::Launcher => self.screen = Screen::Launcher,
            Leave::Close => self.close = true,
        }
    }

    /// What the strip says, and whether it is a warning.
    pub(super) fn server_banner(&self) -> Option<(String, bool)> {
        let Some(job) = &self.server_job else {
            return self.server_note.clone().map(|n| (n, false));
        };
        let lang = self.lang;
        match &job.phase {
            Phase::Following | Phase::Checking(..) => None,
            Phase::Stopping { accepted, .. } => Some((
                if *accepted {
                    words::accepted(lang)
                } else {
                    words::sending(lang)
                }
                .to_string(),
                true,
            )),
            Phase::NotStopped { text, sent } => Some((
                if *sent {
                    format!("{text} {}", words::again(lang))
                } else {
                    text.clone()
                },
                true,
            )),
        }
    }

    pub(super) fn paint_server_banner(&self, cv: &mut Cv) {
        let Some((text, warning)) = self.server_banner() else {
            return;
        };
        let t = cv.t.clone();
        let colour = if warning { col(t.danger) } else { col(t.ok) };
        let width = (design_w() - 200.0) * cv.u;
        let galley = cv.p.layout(
            text,
            egui::FontId::proportional(18.0 * cv.u),
            col(t.text),
            width,
        );
        let top = cv.o + Vec2::new(90.0 * cv.u, 70.0 * cv.u);
        let back = Rect::from_min_size(
            top,
            Vec2::new(width + 20.0 * cv.u, galley.size().y + 16.0 * cv.u),
        );
        cv.p.rect_filled(back, 6.0 * cv.u, col(t.panel));
        cv.p.rect_stroke(
            back,
            6.0 * cv.u,
            egui::Stroke::new(3.0 * cv.u, colour),
            egui::StrokeKind::Inside,
        );
        cv.p.galley(
            top + Vec2::new(10.0 * cv.u, 8.0 * cv.u),
            galley,
            col(t.text),
        );
    }
}

impl Drop for App {
    /// A window that goes away by any other road with a job on the server still sends the stop once, and waits for it to be on its way. A head moved by hand
    /// is stopped the same way (a job on this computer's link is stopped when its engine is dropped).
    fn drop(&mut self) {
        self.jog_shutdown();
        let lang = self.server_lang();
        let Some(job) = &self.server_job else {
            return;
        };
        if matches!(job.phase, Phase::Following | Phase::Checking(..))
            || matches!(job.phase, Phase::NotStopped { sent: false, .. })
        {
            // the first thing told is the answer to the stop itself
            let _ = send_stop(&job.link, lang)
                .recv_timeout(Duration::from_secs(job.link.server_timeout_s));
        }
    }
}
