// =============================================================================
// EH3D-BUNGARD-GUI - src/serverstop.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The stop of a job that runs on the EH3D server, and what the server says of it. The stop of the machine is sent first; then the job it named is read until
//! the server says it has ended. Nothing here says that a machine stopped without an answer of the server that shows it. Nothing here draws.

use std::time::{Duration, Instant};

use eh3d_serverclient as sc;

use crate::server_wire;

/// What has been learnt of a stop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Report {
    /// The server took the stop of its job; the job has not been seen to end yet.
    Accepted,
    /// The server says the job it was told to stop ended (cancelled, or failed).
    Ended,
    /// The server says the job had finished its work.
    Finished,
    /// The server says it has no job running on the machine.
    NoJob,
    /// The server refused the stop: what it said.
    Refused(String),
    /// No answer to the stop: why.
    NoAnswer(String),
    /// The server took the stop but the job was not seen to end in time.
    Unconfirmed,
}

/// What a refusal says, as one line.
fn refusal(status: u16, raw: &str) -> String {
    let body: serde_json::Value = serde_json::from_str(raw).unwrap_or(serde_json::Value::Null);
    match (body["error"].as_str(), body["detail"].as_str()) {
        (Some(code), Some(detail)) if !detail.is_empty() => format!("{status} {code}: {detail}"),
        (Some(code), _) => format!("{status} {code}"),
        _ => status.to_string(),
    }
}

/// Sends the stop of `machine` (again after a failure of the network, `retries` times: a stop is safe to repeat) and follows the job the server names for at
/// most `wait`. Every step is told to `tell`; the last one told is the outcome.
pub fn stop(
    client: &mut sc::Client,
    machine: &str,
    lang: sc::Lang,
    retries: u32,
    wait: Duration,
    mut tell: impl FnMut(Report),
) {
    let path = format!("/api/v1/machines/{}/stop", sc::path_segment(machine));
    let mut tries = 0;
    let (status, raw) = loop {
        match server_wire::exchange(client, "POST", &path, None, lang) {
            Ok(answer) => break answer,
            Err(why) if tries >= retries => return tell(Report::NoAnswer(why)),
            Err(_) => tries += 1,
        }
    };
    if !(200..300).contains(&status) {
        return tell(Report::Refused(refusal(status, &raw)));
    }
    let body: serde_json::Value = serde_json::from_str(&raw).unwrap_or(serde_json::Value::Null);
    let job = match (body["stopped"].as_bool(), body["job"].as_str()) {
        (Some(false), _) => return tell(Report::NoJob),
        (Some(true), Some(job)) => job.to_string(),
        // an answer that does not say what was stopped confirms nothing
        _ => return tell(Report::Unconfirmed),
    };
    tell(Report::Accepted);
    let path = format!("/api/v1/jobs/{}", sc::path_segment(&job));
    let limit = Instant::now() + wait;
    loop {
        if let Ok((200, raw)) = server_wire::exchange(client, "GET", &path, None, lang) {
            let job: serde_json::Value =
                serde_json::from_str(&raw).unwrap_or(serde_json::Value::Null);
            match job["state"].as_str() {
                Some("cancelled" | "failed") => return tell(Report::Ended),
                Some("done") => return tell(Report::Finished),
                _ => {}
            }
        }
        if Instant::now() >= limit {
            return tell(Report::Unconfirmed);
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Whether the server says that `machine` has no job (`Some(true)`), has one (`Some(false)`) or says nothing that can be relied on (`None`).
pub fn machine_is_idle(client: &mut sc::Client, machine: &str, lang: sc::Lang) -> Option<bool> {
    let (status, raw) = server_wire::exchange(client, "GET", "/api/v1/fleet", None, lang).ok()?;
    if status != 200 {
        return None;
    }
    let fleet: serde_json::Value = serde_json::from_str(&raw).ok()?;
    fleet["machines"]
        .as_array()?
        .iter()
        .find(|m| m["id"].as_str() == Some(machine))
        .map(|m| m["job"].is_null())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sc::{Reply, Request, Transport, TransportError};

    /// A server with one answer for the stop, one for the job and one for the fleet; `None` never answers.
    struct Canned {
        stop: Option<(u16, &'static str)>,
        job: &'static str,
        fleet: &'static str,
    }

    impl Transport for Canned {
        fn send(&self, r: &Request) -> Result<Reply, TransportError> {
            let (status, body) = match r.path.as_str() {
                "/api/v1/machines/m1/stop" => self.stop.ok_or(TransportError::Timeout)?,
                "/api/v1/jobs/j1" => (200, self.job),
                _ => (200, self.fleet),
            };
            Ok(Reply {
                status,
                body: body.to_string(),
            })
        }
    }

    fn client(canned: Canned) -> sc::Client {
        let settings = sc::Settings::from_text(
            "server_address = 127.0.0.1:1\nserver_token = t\nserver_retries = 0\n",
        )
        .unwrap();
        sc::Client::new(settings, Box::new(canned))
    }

    fn told(stop_answer: Option<(u16, &'static str)>, job: &'static str) -> Vec<Report> {
        let mut c = client(Canned {
            stop: stop_answer,
            job,
            fleet: "",
        });
        let mut all = Vec::new();
        stop(&mut c, "m1", sc::Lang::En, 0, Duration::ZERO, |r| {
            all.push(r)
        });
        all
    }

    const TAKEN: Option<(u16, &str)> = Some((200, r#"{"ok":true,"stopped":true,"job":"j1"}"#));

    #[test]
    fn a_stop_is_confirmed_only_when_the_job_is_seen_to_end() {
        assert_eq!(
            told(TAKEN, r#"{"state":"cancelled"}"#),
            [Report::Accepted, Report::Ended]
        );
        assert_eq!(
            told(TAKEN, r#"{"state":"done"}"#),
            [Report::Accepted, Report::Finished]
        );
        assert_eq!(
            told(TAKEN, r#"{"state":"running"}"#),
            [Report::Accepted, Report::Unconfirmed]
        );
        assert_eq!(told(Some((200, "what")), ""), [Report::Unconfirmed]);
    }

    #[test]
    fn a_refusal_no_answer_and_no_job_are_told_apart() {
        assert_eq!(
            told(Some((403, r#"{"error":"forbidden","detail":""}"#)), ""),
            [Report::Refused("403 forbidden".into())]
        );
        assert!(matches!(told(None, "").as_slice(), [Report::NoAnswer(_)]));
        assert_eq!(
            told(Some((200, r#"{"ok":true,"stopped":false,"job":null}"#)), ""),
            [Report::NoJob]
        );
    }

    #[test]
    fn the_machine_is_idle_only_when_the_server_says_so() {
        let ask = |fleet: &'static str| {
            let mut c = client(Canned {
                stop: None,
                job: "",
                fleet,
            });
            machine_is_idle(&mut c, "m1", sc::Lang::En)
        };
        assert_eq!(ask(r#"{"machines":[{"id":"m1","job":null}]}"#), Some(true));
        assert_eq!(
            ask(r#"{"machines":[{"id":"m1","job":{"id":"j"}}]}"#),
            Some(false)
        );
        assert_eq!(ask(r#"{"machines":[]}"#), None);
        assert_eq!(ask("not json"), None);
    }
}
