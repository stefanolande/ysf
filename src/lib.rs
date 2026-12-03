//! no_std port of G4KLX's YSF (Yaesu System Fusion) code.
//!
//! # Example
//!
//! ```rust
//! use ysf::{Callsign, Dt, Fich, Frame, Packet, payload};
//!
//! // Build a YSFD datagram: DG-ID 5, V/D mode 2, frame number 3.
//! let mut fich = Fich::from_raw([0; 4]);
//! fich.set_dg_id(5);
//! fich.set_dt(Dt::VdMode2);
//! fich.set_fn(3);
//! let mut frame = Frame::new();
//! frame.set_fich(&fich);
//! let call = |s| Callsign::new(s).unwrap();
//! let pkt = Packet::<ysf::NoExtension>::Data {
//!     gateway: call("GATEWAY"),
//!     source: call("N0CALL"),
//!     dest: call("ALL"),
//!     counter: 0,
//!     end: false,
//!     frame,
//! };
//! let mut buf = [0u8; 200];
//! let n = pkt.write(&mut buf).unwrap();
//!
//! // Parse it, read the DG-ID from the FICH, rewrite the VD2 source DCH.
//! if let Packet::Data { mut frame, .. } = Packet::<ysf::NoExtension>::parse(&buf[..n]).unwrap() {
//!     let fich = frame.fich().unwrap();
//!     assert_eq!(fich.dg_id(), 5);
//!     assert_eq!(fich.dt(), Dt::VdMode2);
//!     payload::write_vd2_dch(&mut frame, call("M0XYZ").as_bytes());
//!     assert_eq!(payload::read_vd2_dch(&frame), Some(*call("M0XYZ").as_bytes()));
//! } else {
//!     unreachable!();
//! }
//! ```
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
