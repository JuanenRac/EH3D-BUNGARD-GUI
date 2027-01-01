// =============================================================================
// EH3D-BUNGARD-GUI - src/gui/head.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The window of the node of the drill head (EH3D-NODE-BUNGARD-AUX): how it is reached (not used, directly or through the EH3D server), its address and token, the
//! picture of its camera when it is switched on, the speed and the temperature of the spindle and a measure of the table under the head. The node is asked from other
//! threads, so a node that does not answer never holds the window.

use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

use eh3d_aux::{refused_certificate, Heat, Link, Measure, MjpegSplitter, Status};
use eh3d_drillpro::protocol::connection::{head_certificate_value, HeadNode};

use super::*;

/// How often the status is asked.
const POLL: Duration = Duration::from_secs(2);

/// A picture older than this is not shown any more: a camera that stopped sending would look as if the board were still there.
const STALE_PICTURE: Duration = Duration::from_secs(3);

type Frame = (usize, usize, Vec<u8>);

#[derive(Default)]
pub(crate) struct HeadState {
    pub status: Option<Result<Status, String>>,
    status_rx: Option<Receiver<Result<Status, String>>>,
    pub(super) polled: Option<Instant>,
    pub measure: Option<Result<Measure, String>>,
    measure_rx: Option<Receiver<Result<Measure, String>>>,
    frame_rx: Option<Receiver<Frame>>,
    stop_camera: Option<Arc<AtomicBool>>,
    pub texture: Option<egui::TextureHandle>,
    /// When the picture of `texture` arrived.
    frame_at: Option<Instant>,
    /// The person asked to accept the certificate the node or the server shows: nothing is saved until it is confirmed.
    pub(super) accept: Option<Accept>,
    /// The link the status was last asked by: what it answers says nothing about another address, token or certificate.
    asked: Option<Link>,
}

/// Whose certificate is shown: the one of the node asked directly, or the one of the server it is reached through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Whose {
    Node,
    Server,
}

/// The certificate that is waiting for the person to confirm it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Accept {
    pub whose: Whose,
    /// The fingerprint that was shown when it was asked for.
    pub shown: String,
    /// Ticked by the person: it was compared with the panel of the node (needed to replace a saved one).
    pub compared: bool,
}

/// `host` or `host:port` (the port of the node is 80 when it is not said).
fn split_address(a: &str) -> Option<(String, u16)> {
    let a = a.trim();
    if a.is_empty() {
        return None;
    }
    match a.rsplit_once(':') {
        Some((h, p)) if !h.is_empty() => p.parse().ok().map(|p| (h.to_string(), p)),
        _ => Some((a.to_string(), 80)),
    }
}

/// The address of a node asked directly: as [`split_address`], and `https://host[:port]` (port 443 when none is said), with the scheme kept in the host so that
/// the link is made over TLS.
fn node_address(a: &str) -> Option<(String, u16)> {
    let a = a.trim();
    let scheme = a.get(..8).filter(|s| s.eq_ignore_ascii_case("https://"));
    let Some(scheme) = scheme else {
        return split_address(a);
    };
    let rest = a[scheme.len()..].trim_end_matches('/');
    let (host, port) = if rest.contains(':') {
        split_address(rest)?
    } else {
        (split_address(rest)?.0, 443)
    };
    Some((format!("https://{host}"), port))
}

/// The host and the port of the EH3D server (18200 when none is said), with `https://` kept in the host so that the link is made over TLS.
fn server_place(a: &str) -> Option<(String, u16)> {
    let a = a.trim();
    let scheme = a.get(..8).filter(|s| s.eq_ignore_ascii_case("https://"));
    let rest = match scheme {
        Some(s) => a[s.len()..].trim_end_matches('/'),
        None => a,
    };
    let (host, port) = if rest.contains(':') {
        split_address(rest)?
    } else {
        (split_address(rest)?.0, 18200)
    };
    Some(match scheme {
        Some(_) => (format!("https://{host}"), port),
        None => (host, port),
    })
}

/// The saved pins of the server in one line: the first one and how many more there are; empty when none is saved.
fn first_pin(pins: &str) -> String {
    let mut parts = pins.split(',').map(str::trim).filter(|p| !p.is_empty());
    let Some(first) = parts.next() else {
        return String::new();
    };
    match parts.count() {
        0 => first.to_string(),
        more => format!("{first}  (+{more})"),
    }
}

/// Why nothing reaches a node written `https://`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum CertificateTrouble {
    /// No fingerprint is saved; what the node showed, once it was asked.
    Missing(Option<String>),
    /// The node shows another certificate than the saved one: its fingerprint.
    Changed(String),
    /// What is written is not a fingerprint.
    Invalid,
}

impl App {
    /// The node is asked directly and its address is written `https://`.
    pub(crate) fn head_over_tls(&self) -> bool {
        self.conn.head_node == HeadNode::Direct
            && node_address(&self.conn.head_address).is_some_and(|(h, _)| h.starts_with("https://"))
    }

    /// What is wrong with the certificate of the node, if anything. The program never saves the fingerprint a node shows by itself.
    pub(crate) fn head_certificate_trouble(&self) -> Option<CertificateTrouble> {
        if !self.head_over_tls() {
            return None;
        }
        let Some(saved) = head_certificate_value(&self.conn.head_certificate) else {
            return Some(CertificateTrouble::Invalid);
        };
        let shown = match &self.head.status {
            Some(Err(why)) => refused_certificate(why).map(str::to_string),
            _ => None,
        };
        if saved.is_empty() {
            Some(CertificateTrouble::Missing(shown))
        } else {
            shown.map(CertificateTrouble::Changed)
        }
    }

    /// The fingerprint that can be accepted now, and whether it would replace a saved one.
    pub(crate) fn head_certificate_offer(&self) -> Option<(String, bool)> {
        match self.head_certificate_trouble()? {
            CertificateTrouble::Missing(shown) => shown.map(|s| (s, false)),
            CertificateTrouble::Changed(shown) => Some((shown, true)),
            CertificateTrouble::Invalid => None,
        }
    }

    /// The server is the way to the node and its address is written `https://`.
    fn server_over_tls(&self) -> bool {
        self.conn.head_node == HeadNode::Server
            && server_place(&self.conn.server_address)
                .is_some_and(|(h, _)| h.starts_with("https://"))
    }

    /// The fingerprint of the server that can be accepted now, and whether it would replace a saved one (`server_tls_pin`).
    pub(crate) fn server_certificate_offer(&self) -> Option<(String, bool)> {
        if !self.server_over_tls() {
            return None;
        }
        let Some(Err(why)) = &self.head.status else {
            return None;
        };
        let shown = refused_certificate(why)?;
        Some((
            shown.to_string(),
            !self.conn.server_tls_pin.trim().is_empty(),
        ))
    }

    /// What can be accepted now: the certificate of the node or the one of the server, whichever is the way.
    pub(crate) fn certificate_offer(&self) -> Option<(Whose, String, bool)> {
        match self.head_certificate_offer() {
            Some((shown, replaces)) => Some((Whose::Node, shown, replaces)),
            None => self
                .server_certificate_offer()
                .map(|(shown, replaces)| (Whose::Server, shown, replaces)),
        }
    }

    /// Where the accepted certificate is kept.
    fn saved_certificate(&mut self, whose: Whose) -> &mut String {
        match whose {
            Whose::Node => &mut self.conn.head_certificate,
            Whose::Server => &mut self.conn.server_tls_pin,
        }
    }

    /// Shows the fingerprint and asks; nothing is saved yet.
    pub(super) fn head_certificate_ask(&mut self) {
        self.head.accept = self.certificate_offer().map(|(whose, shown, _)| Accept {
            whose,
            shown,
            compared: false,
        });
    }

    /// The person confirmed: the fingerprint that was shown is saved in the machine file. Nothing is saved when another one is shown by now, when a
    /// saved one would be replaced without the tick of the comparison, or when the file cannot be written.
    pub(super) fn head_certificate_accept(&mut self) {
        let Some(accept) = self.head.accept.clone() else {
            return;
        };
        let Some((whose, shown, replaces)) = self.certificate_offer() else {
            self.head.accept = None;
            return;
        };
        if whose != accept.whose || shown != accept.shown {
            self.head.accept = None;
            return;
        }
        if replaces && !accept.compared {
            return;
        }
        let previous = std::mem::replace(self.saved_certificate(whose), shown);
        let was_saved = std::mem::replace(&mut self.saved, false);
        self.conn_save();
        if self.saved {
            crate::applog::info(
                "head",
                match whose {
                    Whose::Node => "the certificate of the node was accepted by the person",
                    Whose::Server => "the certificate of the server was accepted by the person",
                },
            );
            if whose == Whose::Server {
                self.server_pin_accepted();
            }
            self.head_changed();
        } else {
            *self.saved_certificate(whose) = previous;
            self.saved = was_saved;
            self.head.accept = None;
        }
    }

    /// The way to the node changed: what was asked the old way is dropped and the camera opens again.
    pub(super) fn head_changed(&mut self) {
        self.head.accept = None;
        self.head.asked = None;
        self.head_stop_camera();
        self.head.status = None;
        self.head.status_rx = None;
        self.head.measure = None;
        self.head.measure_rx = None;
        self.head.polled = None;
    }

    /// The link to the node: directly with its own address and token, or through the server of the connection window (its address, its token and the id of the
    /// machine; the server holds the token of the node). `None` when the node is off or the data for the way chosen are missing.
    pub(crate) fn head_link(&self) -> Option<Link> {
        match self.conn.head_node {
            HeadNode::Off => None,
            HeadNode::Direct => {
                let (host, port) = node_address(&self.conn.head_address)?;
                Some(
                    Link::new(&host, port, &self.conn.head_token)
                        .with_certificate(&self.conn.head_certificate),
                )
            }
            HeadNode::Server => {
                let machine = self.conn.server_machine.trim();
                if machine.is_empty() {
                    return None;
                }
                let (host, port) = server_place(&self.conn.server_address)?;
                // over TLS the certificate to take is the one of the server, not the one of the node
                Some(
                    Link::via_server(&host, port, &self.conn.server_token, machine)
                        .with_certificate(&self.conn.server_tls_pin),
                )
            }
        }
    }

    /// Asks the node for its status now.
    pub(crate) fn head_poll(&mut self) {
        let Some(link) = self.head_link() else {
            self.head.status = None;
            return;
        };
        let (tx, rx) = channel();
        self.head.asked = Some(link.clone());
        std::thread::spawn(move || {
            let _t = crate::applog::thread_guard("node-status");
            let _ = tx.send(link.status());
        });
        self.head.status_rx = Some(rx);
        self.head.polled = Some(Instant::now());
    }

    /// One measure of the table under the head.
    pub(crate) fn head_measure(&mut self) {
        let Some(link) = self.head_link() else { return };
        let (tx, rx) = channel();
        crate::applog::info("head", "measure of the table asked");
        std::thread::spawn(move || {
            let _t = crate::applog::thread_guard("node-measure");
            let _ = tx.send(link.measure(0));
        });
        self.head.measure_rx = Some(rx);
        self.head.measure = None;
    }

    fn head_stop_camera(&mut self) {
        if let Some(stop) = self.head.stop_camera.take() {
            crate::applog::info("head", "camera stream stopped");
            stop.store(true, Ordering::SeqCst);
        }
        self.head.frame_rx = None;
        self.head.frame_at = None;
        self.head.texture = None;
    }

    fn head_start_camera(&mut self) {
        let Some(link) = self.head_link() else { return };
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = channel::<Frame>();
        let flag = stop.clone();
        crate::applog::info("head", "camera stream started");
        std::thread::spawn(move || {
            let _t = crate::applog::thread_guard("camera");
            while !flag.load(Ordering::SeqCst) {
                let opened = link.open_stream();
                if let Err(e) = &opened {
                    crate::applog::warn("head", format!("the camera stream did not open: {e}"));
                }
                if let Ok(mut s) = opened {
                    let mut split = MjpegSplitter::new();
                    let mut buf = [0u8; 16 * 1024];
                    while !flag.load(Ordering::SeqCst) {
                        let n = match s.read(&mut buf) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => n,
                        };
                        for jpeg in split.push(&buf[..n]) {
                            let mut d = jpeg_decoder::Decoder::new(&jpeg[..]);
                            if let (Ok(px), Some(info)) = (d.decode(), d.info()) {
                                if info.pixel_format == jpeg_decoder::PixelFormat::RGB24
                                    && tx
                                        .send((info.width as usize, info.height as usize, px))
                                        .is_err()
                                {
                                    return;
                                }
                            }
                        }
                    }
                }
                // a node that is not there yet: try again in a while
                for _ in 0..20 {
                    if flag.load(Ordering::SeqCst) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        });
        self.head.stop_camera = Some(stop);
        self.head.frame_rx = Some(rx);
    }

    /// Called on every frame: while the window is open the node is asked, and its camera runs only when it is switched on and the window is open.
    pub(super) fn head_tick(&mut self, ctx: &egui::Context) {
        // the camera and the status are followed while the window of the node or the one of the quality check is open
        let open = matches!(self.modal, Some(Modal::Head | Modal::Inspect));
        // a question left behind is not answered later
        if self.modal != Some(Modal::Head) {
            self.head.accept = None;
        }
        self.insp_tick();
        let link = self.head_link();
        // the address, the token or the certificate changed in another window: what was answered the old way is dropped
        if self.head.asked.is_some() && self.head.asked != link {
            self.head_changed();
        }
        if let Some(r) = self
            .head
            .status_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
        {
            if let Err(e) = &r {
                crate::applog::warn("head", format!("the node did not give its status: {e}"));
            }
            self.head.status = Some(r);
            self.head.status_rx = None;
            // something else is shown than what is being asked about: the person has to look again
            let offered = self
                .certificate_offer()
                .map(|(whose, shown, _)| (whose, shown));
            if self
                .head
                .accept
                .as_ref()
                .map(|a| (a.whose, a.shown.clone()))
                != offered
            {
                self.head.accept = None;
            }
        }
        if let Some(r) = self
            .head
            .measure_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
        {
            match &r {
                Ok(_) => crate::applog::info("head", "measure of the table received"),
                Err(e) => crate::applog::warn("head", format!("measure of the table failed: {e}")),
            }
            self.head.measure = Some(r);
            self.head.measure_rx = None;
        }
        // the quality check needs the picture whatever the window of the node says
        let camera =
            open && link.is_some() && (self.conn.head_camera || self.modal == Some(Modal::Inspect));
        if camera && self.head.stop_camera.is_none() {
            self.head_start_camera();
        } else if !camera && self.head.stop_camera.is_some() {
            self.head_stop_camera();
        }
        if let Some(rx) = &self.head.frame_rx {
            let mut last = None;
            while let Ok(f) = rx.try_recv() {
                last = Some(f);
            }
            if let Some((w, h, rgb)) = last {
                let image = egui::ColorImage::from_rgb([w, h], &rgb);
                self.insp.picture = (w, h);
                self.head.texture =
                    Some(ctx.load_texture("head-camera", image, egui::TextureOptions::LINEAR));
                self.head.frame_at = Some(Instant::now());
            }
        }
        if self
            .head
            .frame_at
            .is_some_and(|t| t.elapsed() >= STALE_PICTURE)
        {
            self.head.frame_at = None;
            self.head.texture = None;
        }
        if open
            && link.is_some()
            && self.head.status_rx.is_none()
            && self.head.polled.is_none_or(|t| t.elapsed() >= POLL)
        {
            self.head_poll();
        }
        if open {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    /// The text boxes of the window, over the card.
    pub(super) fn head_fields(&mut self, ctx: &egui::Context) {
        // the question about a certificate takes the whole card
        if self.head.accept.is_some() {
            return;
        }
        let u = self.ui_scale;
        let fields = if self.head_over_tls() { 3 } else { 2 };
        for i in 0..fields {
            let pos = Pos2::new(
                self.ui_origin.x + 700.0 * u,
                self.ui_origin.y + (130.0 + 150.0 + i as f32 * 58.0) * u,
            );
            let buf = match i {
                0 => &mut self.conn.head_address,
                1 => &mut self.conn.head_token,
                _ => &mut self.conn.head_certificate,
            };
            // the 64 digits of a fingerprint have to fit in the box
            let size = if i == 2 { 13.0 } else { 18.0 };
            let mut changed = false;
            egui::Area::new(egui::Id::unique(("head-field", i)))
                .fixed_pos(pos)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    let r = super::look::text_box(
                        ui,
                        egui::TextEdit::singleline(buf)
                            .desired_width(430.0 * u)
                            .font(FontId::proportional(size * u))
                            .password(i == 1),
                    );
                    changed = r.changed();
                });
            if changed {
                self.saved = false;
                self.head_changed();
            }
        }
    }

    /// The question before a certificate is saved: the fingerprint, what to compare it with and, when it replaces a saved one, the stronger warning.
    fn paint_head_accept(&self, cv: &mut Cv, x: f32, y: f32, accept: &Accept) {
        use crate::care_text as words;
        let t = cv.t.clone();
        let server = accept.whose == Whose::Server;
        let (address, saved) = match accept.whose {
            Whose::Node => (
                &self.conn.head_address,
                head_certificate_value(&self.conn.head_certificate).unwrap_or_default(),
            ),
            Whose::Server => (
                &self.conn.server_address,
                first_pin(&self.conn.server_tls_pin),
            ),
        };
        let replaces = !saved.is_empty();
        let line = |at: f32, text: &str, size: f32, color: Color32| {
            cv.text(x + 30.0, y + at, Align2::LEFT_BOTTOM, text, size, color);
        };
        line(100.0, address.trim(), 17.0, col(t.accent));
        let compare = if server {
            words::certificate_compare_server(self.lang)
        } else {
            words::certificate_compare(self.lang)
        };
        line(140.0, compare, 15.0, col(t.text));
        line(
            165.0,
            words::certificate_no_compare(self.lang),
            15.0,
            col(t.text),
        );
        if replaces {
            let danger = col(t.danger);
            let (warning, reason) = if server {
                (
                    words::certificate_replace_warning_server(self.lang),
                    words::certificate_replace_reason_server(self.lang),
                )
            } else {
                (
                    words::certificate_replace_warning(self.lang),
                    words::certificate_replace_reason(self.lang),
                )
            };
            line(210.0, warning, 19.0, danger);
            line(236.0, reason, 15.0, danger);
            line(
                272.0,
                words::certificate_saved_one(self.lang),
                15.0,
                col(t.dim),
            );
            line(292.0, &saved, 13.0, col(t.dim));
        }
        let shows = if server {
            words::certificate_shown_server(self.lang)
        } else {
            words::certificate_shown(self.lang)
        };
        line(322.0, shows, 15.0, col(t.text));
        line(344.0, &accept.shown, 14.0, col(t.text));
        if replaces {
            cv.checkbox(
                x + 30.0,
                y + 362.0,
                680.0,
                if server {
                    words::certificate_compared_server(self.lang)
                } else {
                    words::certificate_compared(self.lang)
                },
                accept.compared,
                Act::HeadCertificateCompared,
            );
        }
        // a saved certificate is not replaced without the tick: there is no button to press until then
        if !replaces || accept.compared {
            let label = if replaces {
                words::certificate_replace(self.lang)
            } else {
                words::certificate_confirm(self.lang)
            };
            cv.chip(
                x + 30.0,
                y + 420.0,
                420.0,
                44.0,
                label,
                false,
                Act::HeadCertificateAccept,
            );
        }
        cv.chip(
            x + 470.0,
            y + 420.0,
            240.0,
            44.0,
            words::discard_no(self.lang),
            true,
            Act::HeadCertificateCancel,
        );
    }

    pub(super) fn paint_head(&self, cv: &mut Cv) {
        let t = cv.t.clone();
        // the row of the certificate pushes the rest down
        let tls = self.head_over_tls();
        let dy = if tls { 60.0 } else { 0.0 };
        let (x, y) = self.modal_card(cv, self.tr(Text::HeadTitle), 700.0 + dy);
        if let Some(accept) = &self.head.accept {
            self.paint_head_accept(cv, x, y, accept);
            return;
        }
        for (i, (mode, label)) in [
            (HeadNode::Off, Text::HeadOff),
            (HeadNode::Direct, Text::HeadDirect),
            (HeadNode::Server, Text::HeadServer),
        ]
        .into_iter()
        .enumerate()
        {
            cv.chip(
                x + 30.0 + i as f32 * 232.0,
                y + 84.0,
                220.0,
                44.0,
                self.tr(label),
                self.conn.head_node == mode,
                Act::HeadMode(mode),
            );
        }
        cv.text(
            x + 30.0,
            y + 180.0,
            Align2::LEFT_BOTTOM,
            self.tr(Text::ConnAddress),
            17.0,
            col(t.text),
        );
        cv.text(
            x + 30.0,
            y + 238.0,
            Align2::LEFT_BOTTOM,
            self.tr(Text::ConnToken),
            17.0,
            col(t.text),
        );
        if tls {
            cv.text(
                x + 30.0,
                y + 296.0,
                Align2::LEFT_BOTTOM,
                crate::care_text::head_certificate(self.lang),
                17.0,
                col(t.text),
            );
        }
        // everything from here on goes under that row
        let y = y + dy;
        cv.checkbox(
            x + 30.0,
            y + 262.0,
            680.0,
            self.tr(Text::HeadCamera),
            self.conn.head_camera,
            Act::HeadCamera,
        );
        let link = self.head_link();
        let note = match (self.conn.head_node, &link) {
            (HeadNode::Server, None) => Some((self.tr(Text::HeadNoServer), col(t.dim))),
            (HeadNode::Server, Some(_)) => Some((self.tr(Text::HeadServerNote), col(t.dim))),
            (HeadNode::Direct, None) => Some((self.tr(Text::HeadNoLink), col(t.dim))),
            _ => None,
        };
        if let Some((s, c)) = note {
            cv.text(x + 30.0, y + 330.0, Align2::LEFT_BOTTOM, s, 16.0, c);
        }
        let trouble = self.head_certificate_trouble();
        if let Some(trouble) = &trouble {
            let (words, shown) = match trouble {
                CertificateTrouble::Missing(shown) => (
                    crate::care_text::certificate_missing(self.lang),
                    shown.as_deref(),
                ),
                CertificateTrouble::Changed(shown) => (
                    crate::care_text::certificate_changed(self.lang),
                    Some(shown.as_str()),
                ),
                CertificateTrouble::Invalid => {
                    (crate::care_text::certificate_invalid(self.lang), None)
                }
            };
            let danger = col(t.danger);
            cv.text(
                x + 30.0,
                y + 320.0,
                Align2::LEFT_BOTTOM,
                words,
                15.0,
                danger,
            );
            if let Some(shown) = shown {
                let line = format!("{} {shown}", crate::care_text::certificate_shown(self.lang));
                cv.text(
                    x + 30.0,
                    y + 342.0,
                    Align2::LEFT_BOTTOM,
                    &line,
                    13.0,
                    danger,
                );
            }
        }
        if self.conn.head_node == HeadNode::Server
            && matches!(&self.head.status, Some(Err(why)) if refused_certificate(why).is_some())
        {
            cv.text(
                x + 30.0,
                y + 342.0,
                Align2::LEFT_BOTTOM,
                crate::care_text::certificate_of_server(self.lang),
                15.0,
                col(t.danger),
            );
        }
        // the camera
        let (cx, cy, cw, ch) = (x + 30.0, y + 350.0, 400.0, 270.0);
        cv.p.rect_filled(
            cv.rect(cx, cy, cw, ch),
            4.0 * cv.u,
            alpha(col(t.panel_raised), 255),
        );
        match &self.head.texture {
            Some(tex) => {
                cv.p.image(
                    tex.id(),
                    cv.rect(cx, cy, cw, ch),
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            None => {
                let s = if self.conn.head_camera && link.is_some() {
                    self.tr(Text::HeadWaiting)
                } else {
                    self.tr(Text::HeadCameraOff)
                };
                cv.text(
                    cx + cw / 2.0,
                    cy + ch / 2.0,
                    Align2::CENTER_CENTER,
                    s,
                    16.0,
                    col(t.dim),
                );
            }
        }
        // what the node says
        let rx = x + 450.0;
        if self.certificate_offer().is_some() {
            cv.chip(
                rx,
                y + 356.0,
                260.0,
                40.0,
                crate::care_text::certificate_accept(self.lang),
                false,
                Act::HeadCertificateAsk,
            );
        }
        match &self.head.status {
            Some(Ok(s)) => {
                let heat = match s.heat {
                    Heat::Ok => Text::HeatOk,
                    Heat::Warm => Text::HeatWarm,
                    Heat::Hot => Text::HeatHot,
                    Heat::Unknown => Text::HeatUnknown,
                };
                let temp = s.temp_c.map_or("-".to_string(), |c| format!("{c:.1} C"));
                let lines = [
                    (
                        if s.camera_model.is_empty() {
                            format!("{}  {}", s.node, s.version)
                        } else {
                            // the model of the camera in brackets: the line has to fit the card (the label of the model is in the title of the window of the node)
                            format!("{}  {}  ({})", s.node, s.version, s.camera_model)
                        },
                        col(t.accent),
                    ),
                    (
                        format!("{}: {:.0} rpm", self.tr(Text::HeadSpeed), s.rpm),
                        col(t.text),
                    ),
                    (
                        format!("{}: {temp}  ({})", self.tr(Text::HeadTemp), self.tr(heat)),
                        col(t.text),
                    ),
                    (
                        self.tr(if s.protect_open {
                            Text::HeadProtectOpen
                        } else {
                            Text::HeadProtectClosed
                        })
                        .to_string(),
                        if s.protect_open {
                            col(t.danger)
                        } else {
                            col(t.ok)
                        },
                    ),
                ];
                for (i, (l, c)) in lines.into_iter().enumerate() {
                    cv.text(
                        rx,
                        y + 372.0 + i as f32 * 34.0,
                        Align2::LEFT_BOTTOM,
                        &l,
                        17.0,
                        c,
                    );
                }
            }
            // said in the words of the program, above
            Some(Err(_)) if trouble.is_some() => {}
            Some(Err(e)) => {
                let e: String = e.chars().take(60).collect();
                cv.text(rx, y + 372.0, Align2::LEFT_BOTTOM, &e, 15.0, col(t.danger));
            }
            None => {
                if link.is_some() {
                    cv.text(
                        rx,
                        y + 372.0,
                        Align2::LEFT_BOTTOM,
                        self.tr(Text::HeadWaiting),
                        16.0,
                        col(t.dim),
                    );
                }
            }
        }
        if link.is_some() {
            // the ring of LEDs around the camera
            match &self.head.status {
                Some(Ok(s)) if s.light => {
                    let on = s.light_on;
                    cv.text(
                        rx,
                        y + 496.0,
                        Align2::LEFT_BOTTOM,
                        &if on {
                            format!("{} {} %", self.tr(Text::LightOn), s.light_level)
                        } else {
                            self.tr(Text::LightOff).to_string()
                        },
                        15.0,
                        col(t.text),
                    );
                    cv.chip(rx, y + 504.0, 60.0, 34.0, "0", !on, Act::HeadLight(None));
                    for (i, level) in [30u32, 60, 80].into_iter().enumerate() {
                        cv.chip(
                            rx + 64.0 + i as f32 * 62.0,
                            y + 504.0,
                            58.0,
                            34.0,
                            &format!("{level}"),
                            on && s.light_level == level,
                            Act::HeadLight(Some(level)),
                        );
                    }
                }
                Some(Ok(_)) => {
                    cv.text(
                        rx,
                        y + 496.0,
                        Align2::LEFT_BOTTOM,
                        &format!(
                            "{}: {}",
                            self.tr(Text::LightTitle),
                            self.tr(Text::LightNone)
                        ),
                        14.0,
                        col(t.dim),
                    );
                }
                _ => {}
            }
            cv.chip(
                rx,
                y + 552.0,
                250.0,
                40.0,
                self.tr(Text::HeadMeasure),
                false,
                Act::HeadMeasure,
            );
            match &self.head.measure {
                Some(Ok(m)) if m.ok => {
                    let l = format!(
                        "{:+.3} mm  (\u{b1} {:.3})",
                        m.height_mm().unwrap_or(0.0),
                        m.sigma_mm
                    );
                    cv.text(rx, y + 622.0, Align2::LEFT_BOTTOM, &l, 17.0, col(t.ok));
                }
                Some(Ok(m)) => {
                    cv.text(
                        rx,
                        y + 622.0,
                        Align2::LEFT_BOTTOM,
                        &m.why,
                        16.0,
                        col(t.danger),
                    );
                }
                Some(Err(e)) => {
                    let e: String = e.chars().take(60).collect();
                    cv.text(rx, y + 622.0, Align2::LEFT_BOTTOM, &e, 15.0, col(t.danger));
                }
                None => {}
            }
            // the quality check of the work
            cv.chip(
                x + 30.0,
                y + 650.0,
                280.0,
                44.0,
                self.tr(Text::InspOpen),
                false,
                Act::InspOpen,
            );
        }
        cv.chip(
            x + 330.0,
            y + 650.0,
            180.0,
            44.0,
            self.tr(Text::Save),
            false,
            Act::ConnSave,
        );
        cv.chip(
            x + 530.0,
            y + 650.0,
            180.0,
            44.0,
            self.tr(Text::Close),
            true,
            Act::CloseModal,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A node that answers two requests (the status, then a measure) and keeps what it was asked.
    fn fake_node() -> (u16, std::thread::JoinHandle<Vec<String>>) {
        use std::io::Write;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let h = std::thread::spawn(move || {
            let mut asked = Vec::new();
            for body in [
                r#"{"node":"head-1","version":"0.0.1","camera":false,"laser":true,"rpm_sensor":true,"rpm":24000,"temp_c":40.0,"heat":"ok","protect_open":false,"uptime_s":5}"#,
                r#"{"ok":true,"why":"ok","distance_mm":100.5,"sigma_mm":0.02,"asked":7,"used":7,"rejected":0}"#,
            ] {
                let (mut s, _) = listener.accept().unwrap();
                let mut buf = [0u8; 1024];
                let n = s.read(&mut buf).unwrap();
                asked.push(
                    String::from_utf8_lossy(&buf[..n])
                        .lines()
                        .next()
                        .unwrap_or("")
                        .to_string(),
                );
                s.write_all(format!("HTTP/1.0 200 OK\r\n\r\n{body}").as_bytes())
                    .unwrap();
            }
            asked
        });
        (port, h)
    }

    #[test]
    fn a_camera_that_stops_sending_does_not_leave_its_last_picture() {
        let mut a = App::new(&crate::cli::Options {
            data: Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata")),
            screen: Some(crate::cli::Screen::Viewer),
            ..Default::default()
        });
        let ctx = egui::Context::default();
        let image = egui::ColorImage::from_rgb([1, 1], &[0, 0, 0]);
        a.head.texture = Some(ctx.load_texture("t", image, egui::TextureOptions::LINEAR));
        a.head.frame_at = Some(Instant::now());
        a.head_tick(&ctx);
        assert!(a.head.texture.is_some(), "a picture just received is shown");
        a.head.frame_at = Instant::now().checked_sub(STALE_PICTURE * 2);
        a.head_tick(&ctx);
        assert!(a.head.texture.is_none());
    }

    #[test]
    fn the_window_asks_the_node_and_shows_what_it_says() {
        let mut a = App::new(&crate::cli::Options {
            data: Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata")),
            screen: Some(crate::cli::Screen::Viewer),
            ..Default::default()
        });
        // not used: nothing is asked
        assert!(a.head_link().is_none());
        a.act(Act::HeadMode(HeadNode::Direct));
        assert!(a.head_link().is_none(), "no address yet");
        let (port, node) = fake_node();
        a.conn.head_address = format!("127.0.0.1:{port}");
        a.conn.head_token = "abcdefgh12".into();
        assert!(a.head_link().is_some());
        a.head_poll();
        for _ in 0..600 {
            a.head_tick(&egui::Context::default());
            if a.head.status.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let s = a
            .head
            .status
            .clone()
            .expect("the status")
            .expect("an answer");
        assert_eq!(
            (s.node.as_str(), s.rpm, s.protect_open),
            ("head-1", 24000.0, false)
        );
        a.act(Act::HeadMeasure);
        for _ in 0..600 {
            a.head_tick(&egui::Context::default());
            if a.head.measure.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let m = a
            .head
            .measure
            .clone()
            .expect("the measure")
            .expect("an answer");
        assert!(m.ok && (m.height_mm().unwrap() + 100.5).abs() < 1e-9);
        let asked = node.join().unwrap();
        assert_eq!(
            asked,
            vec![
                "GET /api/status HTTP/1.0".to_string(),
                "POST /api/measure HTTP/1.0".to_string()
            ]
        );
        // through the server it needs the server of the connection window and the id of the machine; the paths are the ones of the machine on the server
        a.act(Act::HeadMode(HeadNode::Server));
        assert!(a.head_link().is_none(), "no server yet");
        a.conn.server_address = "10.0.0.2".into();
        assert!(a.head_link().is_none(), "no machine yet");
        a.conn.server_machine = "bench-1".into();
        a.conn.server_token = "login".into();
        let via = a.head_link().expect("the server and the machine are set");
        assert_eq!((via.port, via.machine.as_str()), (18200, "bench-1"));
        assert_eq!(
            via.path("/api/status"),
            "/api/v1/machines/bench-1/head/status"
        );
        a.conn.server_address = "10.0.0.2:8443".into();
        assert_eq!(a.head_link().unwrap().port, 8443);
        // the choice is kept in the machine file the other programs read
        a.act(Act::HeadMode(HeadNode::Direct));
        assert!(crate::link::pairs(&a.conn)
            .iter()
            .any(|(k, v)| *k == "head_node" && v == "direct"));
    }

    fn https_window() -> App {
        let mut a = App::new(&crate::cli::Options {
            data: Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata")),
            screen: Some(crate::cli::Screen::Viewer),
            ..Default::default()
        });
        a.act(Act::HeadMode(HeadNode::Direct));
        a.conn.head_address = "https://head.local".into();
        a.conn.head_token = "abcdefgh12".into();
        a
    }

    #[test]
    fn a_node_written_https_is_linked_over_tls_with_the_saved_certificate() {
        let mut a = https_window();
        a.conn.head_certificate = "a".repeat(64);
        let link = a.head_link().expect("the address is set");
        assert!(link.tls && link.host == "head.local" && link.port == 443);
        assert_eq!(link.certificate, "a".repeat(64));
        a.conn.head_address = " HTTPS://10.0.0.7:8443/ ".into();
        let link = a.head_link().expect("the address is set");
        assert!(link.tls && link.host == "10.0.0.7" && link.port == 8443);
    }

    #[test]
    fn a_missing_a_changed_and_a_wrong_certificate_are_told_apart() {
        let shown = "b".repeat(64);
        let refused = format!(
            "head.local:443: the certificate of the server is not a pinned one (it shows the fingerprint {shown}); nothing was sent"
        );
        let mut a = https_window();
        assert_eq!(
            a.head_certificate_trouble(),
            Some(CertificateTrouble::Missing(None))
        );
        a.head.status = Some(Err(refused.clone()));
        assert_eq!(
            a.head_certificate_trouble(),
            Some(CertificateTrouble::Missing(Some(shown.clone())))
        );
        // the fingerprint a node shows is never taken by the program itself
        assert!(a.conn.head_certificate.is_empty());
        a.conn.head_certificate = "a".repeat(64);
        assert_eq!(
            a.head_certificate_trouble(),
            Some(CertificateTrouble::Changed(shown))
        );
        a.head.status = Some(Err("head.local: timed out".into()));
        assert_eq!(a.head_certificate_trouble(), None);
        a.conn.head_certificate = "abc".into();
        assert_eq!(
            a.head_certificate_trouble(),
            Some(CertificateTrouble::Invalid)
        );
        a.conn.head_address = "192.168.0.60".into();
        assert_eq!(a.head_certificate_trouble(), None, "plain HTTP has none");
    }

    #[test]
    fn a_fingerprint_is_saved_in_the_machine_file_and_a_wrong_one_is_not() {
        let dir = std::env::temp_dir().join(format!("eh3d-gui-head-cert-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut a = https_window();
        a.conn_path = dir.join("machine.cfg");
        a.conn.head_certificate = "abc".into();
        a.act(Act::ConnSave);
        assert!(!a.conn_path.exists(), "no program could read that file");
        assert_eq!(
            a.message.as_deref(),
            Some(crate::care_text::certificate_invalid(a.lang))
        );
        a.conn.head_certificate = "AB:".repeat(31) + "AB";
        a.act(Act::ConnSave);
        let text = std::fs::read_to_string(&a.conn_path).unwrap();
        assert!(
            text.contains(&format!("head_certificate = {}", "ab".repeat(32))),
            "{text}"
        );
        a.conn.head_certificate.clear();
        a.act(Act::ConnSave);
        let text = std::fs::read_to_string(&a.conn_path).unwrap();
        assert!(!text.contains("head_certificate"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn refusal(shown: &str) -> Option<Result<Status, String>> {
        Some(Err(format!(
            "head.local:443: the certificate of the server is not a pinned one (it shows the fingerprint {shown}); nothing was sent"
        )))
    }

    fn window_with_a_file(name: &str) -> (App, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("eh3d-gui-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut a = https_window();
        a.conn_path = dir.join("machine.cfg");
        a.modal = Some(Modal::Head);
        (a, dir)
    }

    #[test]
    fn a_shown_certificate_is_saved_only_when_the_person_confirms_it() {
        let shown = "b".repeat(64);
        let (mut a, dir) = window_with_a_file("accept-cert");
        a.act(Act::HeadCertificateAsk);
        assert!(a.head.accept.is_none(), "the node has shown nothing yet");
        a.head.status = refusal(&shown);
        a.act(Act::HeadCertificateAccept);
        assert!(a.conn.head_certificate.is_empty(), "nobody was asked");
        a.act(Act::HeadCertificateAsk);
        assert!(a.head.accept.is_some());
        assert!(a.conn.head_certificate.is_empty() && !a.conn_path.exists());
        a.act(Act::HeadCertificateCancel);
        assert!(a.head.accept.is_none() && !a.conn_path.exists());
        a.act(Act::HeadCertificateAsk);
        a.act(Act::HeadCertificateAccept);
        assert_eq!(a.conn.head_certificate, shown);
        let text = std::fs::read_to_string(&a.conn_path).unwrap();
        assert!(
            text.contains(&format!("head_certificate = {shown}")),
            "{text}"
        );
        assert!(a.head.accept.is_none() && a.head.status.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_saved_certificate_is_replaced_only_with_the_tick_of_the_comparison() {
        let (old, new) = ("a".repeat(64), "b".repeat(64));
        let (mut a, dir) = window_with_a_file("replace-cert");
        a.conn.head_certificate = old.clone();
        a.head.status = refusal(&new);
        assert_eq!(a.head_certificate_offer(), Some((new.clone(), true)));
        a.act(Act::HeadCertificateAsk);
        a.act(Act::HeadCertificateAccept);
        assert_eq!(a.conn.head_certificate, old);
        assert!(!a.conn_path.exists());
        a.act(Act::HeadCertificateCompared);
        a.act(Act::HeadCertificateAccept);
        assert_eq!(a.conn.head_certificate, new);
        assert!(std::fs::read_to_string(&a.conn_path)
            .unwrap()
            .contains(&new));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn another_certificate_or_a_closed_window_drops_the_question() {
        let (mut a, dir) = window_with_a_file("dropped-cert");
        a.head.status = refusal(&"b".repeat(64));
        a.act(Act::HeadCertificateAsk);
        a.head.status = refusal(&"c".repeat(64));
        a.act(Act::HeadCertificateAccept);
        assert!(a.conn.head_certificate.is_empty() && a.head.accept.is_none());
        a.act(Act::HeadCertificateAsk);
        a.modal = None;
        a.head_tick(&egui::Context::default());
        assert!(a.head.accept.is_none());
        assert!(!a.conn_path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_server_written_https_is_linked_with_its_own_certificate() {
        let mut a = https_window();
        a.act(Act::HeadMode(HeadNode::Server));
        a.conn.server_address = "https://eh3d.local".into();
        a.conn.server_machine = "bench-1".into();
        a.conn.server_tls_pin = "c".repeat(64);
        a.conn.head_certificate = "a".repeat(64);
        let link = a.head_link().expect("the server and the machine are set");
        assert!(link.tls && link.host == "eh3d.local" && link.port == 18200);
        assert_eq!(link.certificate, "c".repeat(64));
        a.conn.server_address = "HTTPS://10.0.0.2:8443/".into();
        let link = a.head_link().expect("the server and the machine are set");
        assert!(link.tls && link.host == "10.0.0.2" && link.port == 8443);
        // what a server shows is never offered as the certificate of the node
        a.head.status = refusal(&"d".repeat(64));
        assert_eq!(a.head_certificate_offer(), None);
    }

    fn window_through_a_server(name: &str) -> (App, std::path::PathBuf) {
        let (mut a, dir) = window_with_a_file(name);
        a.act(Act::HeadMode(HeadNode::Server));
        a.conn.server_address = "https://eh3d.local".into();
        a.conn.server_machine = "bench-1".into();
        (a, dir)
    }

    #[test]
    fn the_certificate_of_the_server_is_saved_only_when_the_person_confirms_it() {
        let shown = "b".repeat(64);
        let (mut a, dir) = window_through_a_server("accept-server-cert");
        a.head.status = refusal(&shown);
        assert_eq!(
            a.certificate_offer(),
            Some((Whose::Server, shown.clone(), false))
        );
        a.act(Act::HeadCertificateAccept);
        assert!(a.conn.server_tls_pin.is_empty(), "nobody was asked");
        a.act(Act::HeadCertificateAsk);
        assert!(a.conn.server_tls_pin.is_empty() && !a.conn_path.exists());
        a.act(Act::HeadCertificateCancel);
        assert!(a.head.accept.is_none() && !a.conn_path.exists());
        a.act(Act::HeadCertificateAsk);
        a.act(Act::HeadCertificateAccept);
        assert_eq!(a.conn.server_tls_pin, shown);
        assert!(a.conn.head_certificate.is_empty());
        let text = std::fs::read_to_string(&a.conn_path).unwrap();
        assert!(
            text.contains(&format!("server_tls_pin = {shown}")),
            "{text}"
        );
        let link = a.head_link().expect("the server and the machine are set");
        assert_eq!(link.certificate, shown);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_saved_certificate_of_the_server_is_replaced_only_with_the_tick() {
        let (old, new) = ("a".repeat(64), "b".repeat(64));
        let (mut a, dir) = window_through_a_server("replace-server-cert");
        a.conn.server_tls_pin = old.clone();
        a.head.status = refusal(&new);
        assert_eq!(a.server_certificate_offer(), Some((new.clone(), true)));
        a.act(Act::HeadCertificateAsk);
        a.act(Act::HeadCertificateAccept);
        assert_eq!(a.conn.server_tls_pin, old);
        assert!(!a.conn_path.exists());
        a.act(Act::HeadCertificateCompared);
        a.act(Act::HeadCertificateAccept);
        assert_eq!(a.conn.server_tls_pin, new);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_answer_of_the_old_server_address_is_not_offered_for_the_new_one() {
        let (mut a, dir) = window_through_a_server("moved-server");
        // addresses of this computer where nothing listens: the tick asks the new one
        a.conn.server_address = "https://127.0.0.1:1".into();
        a.head.asked = a.head_link();
        a.head.status = refusal(&"b".repeat(64));
        a.act(Act::HeadCertificateAsk);
        // changed in the window of the connection, which says nothing to this one
        a.conn.server_address = "https://127.0.0.1:2".into();
        a.head_tick(&egui::Context::default());
        assert!(a.head.accept.is_none());
        assert_eq!(a.certificate_offer(), None);
        a.act(Act::HeadCertificateAccept);
        assert!(a.conn.server_tls_pin.is_empty() && !a.conn_path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_pins_of_the_server_are_shown_as_the_first_and_how_many_more() {
        assert_eq!(first_pin(" "), "");
        assert_eq!(first_pin("aa"), "aa");
        assert_eq!(first_pin("aa, bb,cc"), "aa  (+2)");
    }

    #[test]
    fn an_address_has_a_port_or_the_port_of_the_web() {
        assert_eq!(
            split_address("192.168.0.60"),
            Some(("192.168.0.60".to_string(), 80))
        );
        assert_eq!(
            split_address(" head.local:8080 "),
            Some(("head.local".to_string(), 8080))
        );
        assert_eq!(split_address(""), None);
        assert_eq!(split_address("host:x"), None);
    }
}
