//! 120-byte YSF frame: 5 bytes sync, 25 bytes FICH, 90 bytes payload.
//!
//! Constants port `YSFDefines.h`.
//!
//! Copyright (C) 2015,2016,2017 by Jonathan Naylor G4KLX
//! Rust port (C) 2026 Stefano Lande
//!
//! SPDX-License-Identifier: GPL-2.0-or-later

use crate::{FICH_LEN, FRAME_LEN, SYNC, SYNC_LEN};

/// Length of the payload area in bytes.
pub const PAYLOAD_LEN: usize = FRAME_LEN - SYNC_LEN - FICH_LEN;

/// A YSF frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Frame(pub [u8; FRAME_LEN]);

impl Default for Frame {
    fn default() -> Self {
        Self::new()
    }
}

impl Frame {
    /// Creates a frame with the sync pattern set and the rest zero.
    pub fn new() -> Frame {
        let mut b = [0u8; FRAME_LEN];
        b[..SYNC_LEN].copy_from_slice(&SYNC);
        Frame(b)
    }

    /// Returns true if the first 5 bytes are the sync pattern.
    pub fn has_sync(&self) -> bool {
        self.0[..SYNC_LEN] == SYNC
    }

    /// The FICH bytes (bytes 5..30).
    pub fn fich_bytes(&self) -> &[u8; FICH_LEN] {
        self.0[SYNC_LEN..SYNC_LEN + FICH_LEN]
            .try_into()
            .expect("fixed range")
    }

    /// The FICH bytes, mutable.
    pub fn fich_bytes_mut(&mut self) -> &mut [u8; FICH_LEN] {
        (&mut self.0[SYNC_LEN..SYNC_LEN + FICH_LEN])
            .try_into()
            .expect("fixed range")
    }

    /// The payload bytes (bytes 30..120).
    pub fn payload(&self) -> &[u8; PAYLOAD_LEN] {
        self.0[SYNC_LEN + FICH_LEN..]
            .try_into()
            .expect("fixed range")
    }

    /// The payload bytes, mutable.
    pub fn payload_mut(&mut self) -> &mut [u8; PAYLOAD_LEN] {
        (&mut self.0[SYNC_LEN + FICH_LEN..])
            .try_into()
            .expect("fixed range")
    }
}
