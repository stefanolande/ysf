//! no_std port of G4KLX's YSF (Yaesu System Fusion) code.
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
pub use frame::Frame;
pub use network::{Extension, NoExtension, Packet, ParseError, WriteError};
pub use payload::HeaderData;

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
