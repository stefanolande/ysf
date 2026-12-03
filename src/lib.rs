// Constants port `YSFDefines.h`.
//
// Copyright (C) 2015,2016,2017 by Jonathan Naylor G4KLX
// Rust port (C) 2026 Stefano Lande
//
// SPDX-License-Identifier: GPL-2.0-or-later
#![doc = include_str!("../README.md")]
#![no_std]

#[cfg(feature = "std")]
extern crate std;

mod bits;
pub mod convolution;
pub mod crc;
pub mod golay;

pub mod callsign;
pub mod fich;
pub mod frame;
pub mod network;
pub mod payload;

pub use callsign::{Callsign, CallsignError};
pub use fich::{Cm, Dt, Fi, Fich, Mr};
pub use frame::{Frame, PAYLOAD_LEN};
pub use network::{Extension, NoExtension, Packet, ParseError, WriteError, YsfPacket};
pub use payload::{DchContent, HeaderData};

/// Length of a YSF frame in bytes.
pub const FRAME_LEN: usize = 120;
/// Frame sync pattern.
pub const SYNC: [u8; 5] = [0xD4, 0x71, 0xC9, 0x63, 0x4D];
/// Length of the sync pattern in bytes.
pub const SYNC_LEN: usize = 5;
/// Length of the FICH area in bytes.
pub const FICH_LEN: usize = 25;
/// Length of a callsign field in bytes.
pub const CALLSIGN_LEN: usize = 10;
