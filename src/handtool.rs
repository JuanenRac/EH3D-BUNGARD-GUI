// =============================================================================
// EH3D-BUNGARD-GUI - src/handtool.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What the machine does when it is asked by hand, outside a job: the spindle running until it is switched off, and a try of the tool changer
//! that goes to every place a job would take a tool from and puts it back. Each runs in a thread of its own with the connection of the drilling
//! program. A stop halts the machine at once (the emergency stop of the protocol), and so does any failure of the link. The protocol was
//! recovered from the original software and has been tried only against the simulator.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use eh3d_drillpro::protocol::connection::{ConnectionConfig, Kind};
use eh3d_drillpro::protocol::execute::{run_items_resting, Hooks, Outcome, Rest};
use eh3d_drillpro::protocol::job::{JobBuilder, JobMachine, Pause, Rack};
use eh3d_drillpro::protocol::latches::{spindle_level, Latches, Op};
use eh3d_drillpro::protocol::safety::{Machine, Verified};
use eh3d_drillpro::protocol::Transport;

type Link = Box<dyn Transport + Send>;

/// What is asked of the machine.
pub enum HandJob {
    /// The spindle at this speed until it is switched off.
    Spindle { rpm: u32 },
    /// The first `tools` places of the rack, one after the other, and each back where it was.
    Changer {
        jm: Box<JobMachine>,
        rack: Rack,
        tools: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandState {
    Starting,
    Running,
    /// The try of the changer waits, with the head clear of the rack.
    Paused,
    /// Done, or the spindle was switched off.
    Finished,
    /// Halted by a stop.
    Stopped,
    Failed(String),
}

struct Shared {
    state: Mutex<HandState>,
    stop: AtomicBool,
    off: AtomicBool,
    pause: AtomicBool,
    /// The tool of the try that is being changed, counted from 1.
    tool: AtomicUsize,
}

impl Shared {
    fn set(&self, s: HandState) {
        *self.state.lock().unwrap_or_else(|e| e.into_inner()) = s;
    }

    fn get(&self) -> HandState {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }
}

/// How long the program waits, as it closes a session, for the stop to reach the machine.
const CLOSE_WAIT: Duration = Duration::from_millis(800);

pub struct HandSession {
    shared: Arc<Shared>,
    handle: Option<JoinHandle<()>>,
    spindle: bool,
}

impl HandSession {
    /// Starts the job. `link` is an open link to use instead of the one of `config` (the tests give a simulator that records).
    pub fn start(link: Option<Link>, config: ConnectionConfig, job: HandJob) -> HandSession {
        let shared = Arc::new(Shared {
            state: Mutex::new(HandState::Starting),
            stop: AtomicBool::new(false),
            off: AtomicBool::new(false),
            pause: AtomicBool::new(false),
            tool: AtomicUsize::new(0),
        });
        let spindle = matches!(job, HandJob::Spindle { .. });
        let worker = shared.clone();
        let handle = thread::spawn(move || {
            let _t = crate::applog::thread_guard("hand");
            let end = match run(link, config, job, &worker) {
                Ok(s) => s,
                Err(e) => {
                    crate::applog::error("hand", &e);
                    HandState::Failed(e)
                }
            };
            worker.set(end);
        });
        HandSession {
            shared,
            handle: Some(handle),
            spindle,
        }
    }

    pub fn state(&self) -> HandState {
        self.shared.get()
    }

    pub fn is_spindle(&self) -> bool {
        self.spindle
    }

    pub fn tool(&self) -> usize {
        self.shared.tool.load(Ordering::SeqCst)
    }

    pub fn is_over(&self) -> bool {
        self.handle.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// Halts the machine at once.
    pub fn stop(&self) {
        self.shared.stop.store(true, Ordering::SeqCst);
    }

    /// Switches the spindle off with its brake.
    pub fn off(&self) {
        self.shared.off.store(true, Ordering::SeqCst);
    }

    /// Holds the try of the changer at the next place where the head is clear, or lets it go on.
    pub fn set_pause(&self, pause: bool) {
        self.shared.pause.store(pause, Ordering::SeqCst);
    }

    pub fn pause_asked(&self) -> bool {
        self.shared.pause.load(Ordering::SeqCst)
    }
}

impl Drop for HandSession {
    fn drop(&mut self) {
        self.stop();
        let began = Instant::now();
        while !self.is_over() && began.elapsed() < CLOSE_WAIT {
            thread::sleep(Duration::from_millis(5));
        }
    }
}

struct Ask<'a> {
    shared: &'a Shared,
    marks: &'a [usize],
}

impl Hooks for Ask<'_> {
    fn pause(&mut self, _: Pause) -> bool {
        // a try has no questions of its own: one that turns up stops it
        false
    }

    fn progress(&mut self, next: usize, _: usize) {
        let done = self.marks.iter().filter(|m| **m < next).count();
        self.shared.tool.store(done + 1, Ordering::SeqCst);
    }

    fn cancelled(&mut self) -> bool {
        self.shared.stopped()
    }

    fn pause_requested(&mut self) -> bool {
        self.shared.pause.load(Ordering::SeqCst)
    }

    fn rest(&mut self, _: Rest, idle: &mut dyn FnMut()) -> bool {
        self.shared.set(HandState::Paused);
        while self.shared.pause.load(Ordering::SeqCst) && !self.shared.stopped() {
            idle();
            thread::sleep(Duration::from_millis(20));
        }
        self.shared.set(HandState::Running);
        !self.shared.stopped()
    }
}

fn run(
    link: Option<Link>,
    config: ConnectionConfig,
    job: HandJob,
    shared: &Shared,
) -> Result<HandState, String> {
    if config.kind == Kind::Server {
        return Err("the machine cannot be worked by hand through the server".into());
    }
    let link = match link {
        Some(l) => l,
        None => config
            .open()
            .map_err(|e| format!("{}: {e}", config.describe()))?,
    };
    let mut machine = Machine::new(link);
    machine.set_pacing(config.pacing());
    machine.set_tuning(config.tuning);
    machine.set_home_signal(config.home_signal);
    machine.connect().map_err(|e| format!("connecting: {e}"))?;
    // a stop given while the link was opening: nothing is sent
    if shared.stopped() {
        return Ok(HandState::Stopped);
    }
    machine
        .arm(Verified::all())
        .map_err(|e| format!("arming the machine: {e}"))?;
    let end = match job {
        HandJob::Spindle { rpm } => spindle(&mut machine, rpm, shared),
        HandJob::Changer { jm, rack, tools } => changer(&mut machine, &jm, rack, tools, shared),
    };
    if end.is_err() {
        machine.emergency_stop();
    }
    end
}

/// Sends the operations one by one, the waits in short pieces. `false` when a stop (or, with `or_off`, the switch off) came in between.
fn send(
    machine: &mut Machine<Link>,
    ops: &[Op],
    shared: &Shared,
    or_off: bool,
) -> Result<bool, String> {
    let interrupted = || shared.stopped() || (or_off && shared.off.load(Ordering::SeqCst));
    for op in ops {
        match *op {
            Op::Send(_) => {
                if interrupted() {
                    return Ok(false);
                }
                machine.run_ops(&[*op]).map_err(|e| e.to_string())?;
            }
            Op::WaitUs(us) => {
                let mut left = us;
                while left > 0 {
                    if interrupted() {
                        return Ok(false);
                    }
                    let piece = left.min(50_000);
                    machine
                        .run_ops(&[Op::WaitUs(piece)])
                        .map_err(|e| e.to_string())?;
                    left -= piece;
                }
            }
        }
    }
    Ok(true)
}

fn spindle(machine: &mut Machine<Link>, rpm: u32, shared: &Shared) -> Result<HandState, String> {
    let tuning = *machine.tuning();
    let up = u64::from(tuning.spindle_start_wait(rpm)) * 1000;
    let down = u64::from(tuning.spindle_stop_wait_ms) * 1000;
    let on = Latches::default().spindle_on(spindle_level(rpm), up);
    if tuning.spindle_node {
        machine.set_spindle(rpm, false).map_err(|e| e.to_string())?;
    } else if !send(machine, &on.ops, shared, true)? && shared.stopped() {
        machine.emergency_stop();
        return Ok(HandState::Stopped);
    }
    shared.set(HandState::Running);
    while !shared.stopped() && !shared.off.load(Ordering::SeqCst) {
        machine.keep_alive().map_err(|e| e.to_string())?;
        thread::sleep(Duration::from_millis(50));
    }
    if shared.stopped() {
        machine.emergency_stop();
        return Ok(HandState::Stopped);
    }
    if tuning.spindle_node {
        machine.set_spindle(0, false).map_err(|e| e.to_string())?;
    } else if !send(machine, &on.next.spindle_off(down).ops, shared, false)? {
        machine.emergency_stop();
        return Ok(HandState::Stopped);
    }
    Ok(HandState::Finished)
}

fn changer(
    machine: &mut Machine<Link>,
    jm: &JobMachine,
    rack: Rack,
    tools: usize,
    shared: &Shared,
) -> Result<HandState, String> {
    let mut plan = JobBuilder::new(jm).with_rack(rack);
    for n in 0..tools {
        let (from, to) = plan.exchange(n).ok_or("the machine has no tool changer")?;
        plan.chuck_swap(from, to);
        plan.mark_done();
    }
    // the last tool back to its place, and the test pin in the chuck again
    let last = plan.last_place(tools);
    plan.chuck_swap(last, 0);
    plan.mark_done();
    let (items, marks) = plan.finish_marked();
    shared.set(HandState::Running);
    let mut ask = Ask {
        shared,
        marks: &marks,
    };
    match run_items_resting(machine, &items, &marks, &mut ask).map_err(|e| e.to_string())? {
        Outcome::Completed => Ok(HandState::Finished),
        Outcome::Cancelled => Ok(HandState::Stopped),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eh3d_drillpro::protocol::latches::{A_SPINDLE_RUN, B_IDLE};
    use eh3d_drillpro::protocol::{ModemStatus, Simulator};

    /// A simulator whose bytes can still be read after it has gone into the thread of a session.
    struct Recorder(Simulator, Arc<Mutex<Vec<u8>>>);

    impl Transport for Recorder {
        fn set_dtr(&mut self, on: bool) -> std::io::Result<()> {
            self.0.set_dtr(on)
        }
        fn write_byte(&mut self, byte: u8) -> std::io::Result<()> {
            self.1.lock().unwrap().push(byte);
            self.0.write_byte(byte)
        }
        fn status(&mut self) -> std::io::Result<ModemStatus> {
            self.0.status()
        }
        fn sleep_us(&mut self, us: u64) {
            self.0.sleep_us(us)
        }
    }

    fn recorder() -> (Link, Arc<Mutex<Vec<u8>>>) {
        let sent = Arc::new(Mutex::new(Vec::new()));
        (Box::new(Recorder(Simulator::default(), sent.clone())), sent)
    }

    fn wait_for(s: &HandSession, what: impl Fn(&HandState) -> bool) -> HandState {
        let began = Instant::now();
        while !what(&s.state()) && began.elapsed() < Duration::from_secs(60) {
            thread::sleep(Duration::from_millis(2));
        }
        s.state()
    }

    /// The last byte written to the first output latch (bit 7 set, bit 6 clear).
    fn latch_a(sent: &[u8]) -> Option<u8> {
        sent.iter().rev().find(|b| *b & 0xC0 == 0x80).copied()
    }

    #[test]
    fn the_spindle_runs_until_it_is_switched_off() {
        let (link, sent) = recorder();
        let s = HandSession::start(
            Some(link),
            ConnectionConfig::default(),
            HandJob::Spindle { rpm: 36_000 },
        );
        assert_eq!(
            wait_for(&s, |x| *x == HandState::Running),
            HandState::Running
        );
        let on = latch_a(&sent.lock().unwrap()).unwrap();
        assert!(on & A_SPINDLE_RUN != 0 && on & 0x0F == 3, "{on:#x}");
        s.off();
        assert_eq!(
            wait_for(&s, |x| *x == HandState::Finished),
            HandState::Finished
        );
        assert_eq!(latch_a(&sent.lock().unwrap()).unwrap() & A_SPINDLE_RUN, 0);
    }

    #[test]
    fn a_stop_halts_the_spindle_at_once_and_so_does_closing() {
        for close in [false, true] {
            let (link, sent) = recorder();
            let s = HandSession::start(
                Some(link),
                ConnectionConfig::default(),
                HandJob::Spindle { rpm: 30_000 },
            );
            wait_for(&s, |x| *x == HandState::Running);
            if close {
                drop(s);
            } else {
                s.stop();
                assert_eq!(
                    wait_for(&s, |x| *x == HandState::Stopped),
                    HandState::Stopped
                );
            }
            let sent = sent.lock().unwrap();
            assert_eq!(latch_a(&sent).unwrap() & A_SPINDLE_RUN, 0);
            assert!(sent.contains(&B_IDLE));
        }
    }

    fn changer_job(tools: usize) -> HandJob {
        let jm = eh3d_drillpro::job::job_machine(
            None,
            eh3d_drillpro::job::geometry_from(None),
            &ConnectionConfig::default(),
            1.6,
        );
        let places = (0..6).map(|i| (10.0 + f64::from(i) * 20.0, 10.0, 20.0));
        HandJob::Changer {
            jm: Box::new(jm),
            rack: Rack::new(places.collect()),
            tools,
        }
    }

    #[test]
    fn the_try_of_the_changer_visits_the_rack_and_ends() {
        let (link, sent) = recorder();
        // the simulator has no reference switches: the searches are sent in full
        let config = ConnectionConfig {
            home_signal: false,
            ..Default::default()
        };
        let s = HandSession::start(Some(link), config, changer_job(2));
        assert_eq!(
            wait_for(&s, |x| *x == HandState::Finished),
            HandState::Finished
        );
        // the head moved (bytes with bit 7 clear) and the spindle was never told to run
        let sent = sent.lock().unwrap();
        assert!(sent.iter().any(|b| b & 0x80 == 0 && *b != 0));
        assert!(sent
            .iter()
            .all(|b| b & 0xC0 != 0x80 || b & A_SPINDLE_RUN == 0));
    }

    #[test]
    fn the_server_connection_is_refused() {
        let config = ConnectionConfig {
            kind: Kind::Server,
            ..Default::default()
        };
        let s = HandSession::start(None, config, HandJob::Spindle { rpm: 30_000 });
        assert!(matches!(
            wait_for(&s, |x| matches!(x, HandState::Failed(_))),
            HandState::Failed(_)
        ));
    }
}
