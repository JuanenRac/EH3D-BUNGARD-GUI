// =============================================================================
// EH3D-BUNGARD-GUI - src/lib.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The modern interface for the Bungard machines. The logic that does not need a window lives here, with tests: what the launcher offers
//! and how it starts the classic programs, what is remembered between runs, how a drilling or a routing file becomes the scene the views
//! draw, and the command line. The window itself is in `gui` (feature `gui`). The machine is driven by the same engines and the same
//! machine file as the classic programs, so every connection they have (the computer's RS-232, a USB-RS232 adapter, the EH3D node
//! directly or through the EH3D server) works here too.

pub mod applog;
pub mod boards;
pub mod care_text;
pub mod catalogue;
pub mod cli;
pub mod configbundle;
pub mod defaults;
pub mod fixing;
pub mod handtool;
pub mod inspection;
pub mod jobflow;
pub mod jobinfo;
pub mod jobs;
pub mod jog;
#[cfg(feature = "gui")]
pub mod jog_text;
pub mod launcher;
pub mod link;
pub mod machinefile;
#[cfg(feature = "gui")]
pub mod machinefile_text;
pub mod machines;
pub mod panes;
pub mod profile;
pub mod recovery;
pub mod report;
pub mod reportcmd;
pub mod server_wire;
pub mod servercmd;
pub mod serverstop;
#[cfg(feature = "gui")]
pub mod serverstop_text;
pub mod slots;
pub mod spindle;
#[cfg(feature = "updates")]
pub mod sshsig;
pub mod strokefont;
#[cfg(feature = "gui")]
pub mod tool_text;
#[cfg(feature = "updates")]
pub mod updates;
#[cfg(feature = "updates")]
pub mod updates_text;

#[cfg(feature = "gui")]
pub mod gui;
