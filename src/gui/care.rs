// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/care.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! What keeps the window from doing something by mistake: the draft of the Connection window, the numbers of a job in hand, a board moved on a server link,
//! a spindle left turning out of sight and the question before unsaved changes are lost.

use super::*;
use crate::care_text as words;

/// What waits for the person to accept that unsaved changes are lost.
#[derive(Debug, Clone)]
pub(super) enum Pending {
    Open(PathBuf),
    OpenMany(Vec<PathBuf>),
    Entry(usize),
    Close,
}

/// Whether a file of the job is one the window wrote when the design was edited (and that nothing else keeps).
fn is_edit(path: &Option<PathBuf>) -> bool {
    let mine = format!("edited-{}-", std::process::id());
    path.as_deref()
        .and_then(Path::parent)
        .and_then(Path::file_name)
        .is_some_and(|d| d.to_string_lossy().starts_with(&mine))
}

impl App {
    /// The Connection window edits a draft. Once it is left (or a job is about to start) what was not saved is dropped.
    pub(super) fn settle_conn_window(&mut self, starting: bool) {
        if !self.conn_open || (!starting && self.modal == Some(Modal::Connection)) {
            return;
        }
        self.conn_open = false;
        let live = self.drill.engine.connection();
        self.conn.kind = live.kind;
        self.conn.rs232_port = live.rs232_port;
        self.conn.usb_port = live.usb_port;
        self.conn.node_address = live.node_address;
        self.conn.node_token = live.node_token;
        self.conn.server_address = live.server_address;
        self.conn.server_token = live.server_token;
        self.conn.server_machine = live.server_machine;
        self.conn_result = None;
    }

    /// Says so, and returns true, while a job is in hand: what was shown to the person (or what the machine already runs) does not change under it.
    pub(super) fn numbers_held(&mut self) -> bool {
        let held = self.job_in_hand();
        if held {
            self.message = Some(words::job_holds(self.lang).to_string());
        }
        held
    }

    /// The server is not told where the board was dragged to: a board that is not where it was when the window took the settings is not sent to it.
    pub(super) fn moved_for_server(&self) -> bool {
        self.drill.engine.connection().kind == LinkKind::Server
            && [&self.drill, &self.route]
                .iter()
                .zip(self.offset_loaded)
                .any(|(side, was)| {
                    side.engine.settings().is_some_and(|s| {
                        (s.offset_mm.0 - was.0).abs() > 0.005
                            || (s.offset_mm.1 - was.1).abs() > 0.005
                    })
                })
    }

    /// A spindle started by hand is left turning when the window is put away (the person wants it so), and it is said.
    pub(super) fn hand_away(&mut self, ctx: &egui::Context) {
        let away = ctx
            .input(|i| i.viewport().minimized == Some(true) || i.viewport().focused == Some(false));
        let turning = self.hand_busy()
            && self
                .hand
                .session
                .as_ref()
                .is_some_and(crate::handtool::HandSession::is_spindle);
        if away && turning && !self.spindle_away_said {
            self.message = Some(words::spindle_still_turns(self.lang).to_string());
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                egui::UserAttentionType::Critical,
            ));
        }
        self.spindle_away_said = away && turning;
    }

    /// Whether there is work that only the window holds: an edit of the design, or numbers of the machine or of the tools not saved.
    pub(super) fn has_unsaved(&self) -> bool {
        is_edit(&self.drill_path)
            || is_edit(&self.route_path)
            || self.unsaved_machine
            || self.unsaved_tools
    }

    /// Asks before a file takes the place of an edited design; true when the question is up and nothing must be opened yet.
    pub(super) fn ask_before_opening(&mut self, drill: bool, route: bool, next: Pending) -> bool {
        let lost = (drill && is_edit(&self.drill_path)) || (route && is_edit(&self.route_path));
        if !lost || self.discard_ok {
            return false;
        }
        self.discard = Some(next);
        self.show_modal(Modal::Discard);
        true
    }

    /// Asks before the window closes with a job in hand; true when the question is up and nothing was stopped. A stop that was already sent is not asked
    /// about again, and a picture taken from the command line closes by itself.
    pub(super) fn ask_before_leaving_job(&mut self) -> bool {
        if self.modal == Some(Modal::LeaveJob) {
            return true;
        }
        if self.shot.is_some() || !self.job_in_hand() || self.server_stop_sent() {
            return false;
        }
        let back = self.modal;
        self.show_modal(Modal::LeaveJob);
        self.leave_back = back;
        true
    }

    /// The answer of that question: `stop` stops the job and closes the window, else the work goes on.
    pub(super) fn leave_job_answer(&mut self, stop: bool) {
        if self.modal == Some(Modal::LeaveJob) {
            self.modal = self.leave_back.take();
        }
        if stop {
            self.modal = None;
            self.stop_job();
            self.jog_stop_moving();
            self.close = true;
        }
    }

    pub(super) fn paint_leave_job(&self, cv: &mut Cv) {
        let t = cv.t.clone();
        let (x, y) = self.modal_card(cv, words::leave_job_title(self.lang), 260.0);
        cv.text(
            x + 30.0,
            y + 110.0,
            Align2::LEFT_BOTTOM,
            words::leave_job_body(self.lang),
            18.0,
            col(t.text),
        );
        cv.chip(
            x + 30.0,
            y + 170.0,
            320.0,
            44.0,
            words::leave_job_stop(self.lang),
            false,
            Act::LeaveJob(true),
        );
        cv.chip(
            x + 370.0,
            y + 170.0,
            320.0,
            44.0,
            words::leave_job_keep(self.lang),
            true,
            Act::LeaveJob(false),
        );
    }

    /// Asks before the window closes over unsaved work; true when the question is up and the window stays. While a job runs this is not asked: the question
    /// of the job comes first.
    pub(super) fn ask_before_closing(&mut self) -> bool {
        if self.discard_ok || self.job_busy() || !self.has_unsaved() {
            return false;
        }
        self.discard = Some(Pending::Close);
        self.show_modal(Modal::Discard);
        true
    }

    /// The answer of the question.
    pub(super) fn discard_answer(&mut self, yes: bool) {
        self.modal = None;
        let Some(next) = self.discard.take().filter(|_| yes) else {
            return;
        };
        self.discard_ok = true;
        match next {
            Pending::Close => {
                self.close = true;
                return;
            }
            Pending::Open(p) => self.open_path_asking(&p),
            Pending::OpenMany(p) => self.open_many(&p),
            Pending::Entry(i) => self.load_entry(i),
        }
        self.discard_ok = false;
    }

    pub(super) fn paint_discard(&self, cv: &mut Cv) {
        let t = cv.t.clone();
        let (x, y) = self.modal_card(cv, words::discard_title(self.lang), 260.0);
        cv.text(
            x + 30.0,
            y + 110.0,
            Align2::LEFT_BOTTOM,
            words::discard_body(self.lang),
            18.0,
            col(t.text),
        );
        cv.chip(
            x + 30.0,
            y + 170.0,
            320.0,
            44.0,
            words::discard_yes(self.lang),
            false,
            Act::Discard(true),
        );
        cv.chip(
            x + 370.0,
            y + 170.0,
            200.0,
            44.0,
            words::discard_no(self.lang),
            true,
            Act::Discard(false),
        );
    }
}
