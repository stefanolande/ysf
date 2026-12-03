//! Space-padded 10-byte callsign field.
//!
//! SPDX-License-Identifier: GPL-2.0-or-later

use crate::CALLSIGN_LEN;
use core::fmt::{self, Write};

/// Error building a [`Callsign`] from a string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallsignError {
    /// More than 10 bytes.
    TooLong,
    /// Contains a non-ASCII character.
    NotAscii,
}

impl fmt::Display for CallsignError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooLong => "callsign longer than 10 bytes",
            Self::NotAscii => "callsign is not ASCII",
        })
    }
}

#[cfg(feature = "std")]
impl std::error::Error for CallsignError {}

/// A 10-byte callsign field, padded with spaces.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Callsign(pub [u8; CALLSIGN_LEN]);

impl Callsign {
    /// Builds a callsign from ASCII text, padding with spaces.
    pub fn new(s: &str) -> Result<Callsign, CallsignError> {
        if !s.is_ascii() {
            return Err(CallsignError::NotAscii);
        }
        let b = s.as_bytes();
        if b.len() > CALLSIGN_LEN {
            return Err(CallsignError::TooLong);
        }
        let mut out = [b' '; CALLSIGN_LEN];
        out[..b.len()].copy_from_slice(b);
        Ok(Callsign(out))
    }

    /// Wraps raw bytes (for example from the air or the network) without checks.
    pub fn from_bytes(b: [u8; CALLSIGN_LEN]) -> Callsign {
        Callsign(b)
    }

    /// Returns the raw 10 bytes.
    pub fn as_bytes(&self) -> &[u8; CALLSIGN_LEN] {
        &self.0
    }

    /// Returns the bytes without the trailing spaces.
    pub fn trimmed(&self) -> &[u8] {
        let end = self.0.iter().rposition(|&c| c != b' ').map_or(0, |i| i + 1);
        &self.0[..end]
    }
}

impl fmt::Display for Callsign {
    /// Prints the trimmed callsign; non-ASCII bytes show as `?`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for &c in self.trimmed() {
            f.write_char(if c.is_ascii() { char::from(c) } else { '?' })?;
        }
        Ok(())
    }
}
