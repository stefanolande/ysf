//! YSF network packets (`YSFP`, `YSFU`, `YSFD`, `YSFO`) with an extension hook.
//!
//! Layouts follow `YSFGateway/YSFNetwork.cpp` in G4KLX's YSFClients.
//!
//! Copyright (C) 2009-2014,2016,2017,2018,2020,2025 by Jonathan Naylor G4KLX
//! Rust port (C) 2026 Stefano Lande
//!
//! SPDX-License-Identifier: GPL-2.0-or-later

use crate::{CALLSIGN_LEN, Callsign, FRAME_LEN, Frame};
use core::fmt;

/// Length of a poll packet.
pub const POLL_LEN: usize = 14;
/// Length of an unlink packet.
pub const UNLINK_LEN: usize = 14;
/// Length of a data packet.
pub const DATA_LEN: usize = 155;
/// Length of a padded options packet.
pub const OPTIONS_PADDED_LEN: usize = 50;
/// Maximum length of the options text.
pub const OPTIONS_TEXT_MAX: usize = 36;

const TAG_LEN: usize = 4;
const OPTIONS_MIN_LEN: usize = TAG_LEN + CALLSIGN_LEN;

/// Error parsing a datagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    /// Fewer bytes than the packet needs.
    TooShort,
    /// The tag is not known.
    UnknownTag,
    /// More bytes than the packet allows.
    BadLength,
    /// Options text longer than 36 bytes. Core parsing never returns this;
    /// it is for extensions.
    TextTooLong,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooShort => "datagram too short",
            Self::UnknownTag => "unknown packet tag",
            Self::BadLength => "datagram has a bad length",
            Self::TextTooLong => "options text too long",
        })
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ParseError {}

/// Error writing a packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WriteError {
    /// The output buffer is too small.
    BufferTooSmall,
    /// Options text longer than 36 bytes.
    TextTooLong,
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BufferTooSmall => "output buffer too small",
            Self::TextTooLong => "options text too long",
        })
    }
}

#[cfg(feature = "std")]
impl std::error::Error for WriteError {}

/// A packet type added on top of the core ones.
pub trait Extension<'a>: Sized {
    /// Returns `None` if this extension does not claim the datagram.
    /// It is asked before the core packet types, but only with buffers of
    /// 4 bytes or more: shorter ones fail with `TooShort` first.
    fn parse(buf: &'a [u8]) -> Option<Result<Self, ParseError>>;
    /// Writes the packet to `out` and returns the number of bytes written.
    fn write(&self, out: &mut [u8]) -> Result<usize, WriteError>;
}

/// The empty extension: it claims nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoExtension {}

impl<'a> Extension<'a> for NoExtension {
    fn parse(_buf: &'a [u8]) -> Option<Result<Self, ParseError>> {
        None
    }

    fn write(&self, _out: &mut [u8]) -> Result<usize, WriteError> {
        match *self {}
    }
}

/// A YSF network packet.
#[derive(Debug, Clone, PartialEq)]
pub enum Packet<'a, E = NoExtension> {
    /// `YSFP` keep-alive.
    Poll {
        /// Sender callsign.
        callsign: Callsign,
    },
    /// `YSFU` unlink.
    Unlink {
        /// Sender callsign.
        callsign: Callsign,
    },
    /// `YSFD` voice or data frame.
    Data {
        /// Gateway callsign.
        gateway: Callsign,
        /// Source callsign.
        source: Callsign,
        /// Destination callsign.
        dest: Callsign,
        /// Frame counter (7 bits).
        counter: u8,
        /// True on the last frame of a transmission.
        end: bool,
        /// The frame.
        frame: Frame,
    },
    /// `YSFO` options text.
    Options {
        /// Sender callsign.
        callsign: Callsign,
        /// Text; may include trailing padding spaces.
        text: &'a [u8],
    },
    /// A packet of the extension.
    Ext(E),
}

/// A plain YSF packet with no extension: `Packet<'a, NoExtension>`.
///
/// Use it to build and parse packets with no turbofish, for example
/// `YsfPacket::parse(buf)` or `YsfPacket::Poll { callsign }`.
pub type YsfPacket<'a> = Packet<'a, NoExtension>;

fn callsign_at(buf: &[u8], at: usize) -> Option<Callsign> {
    let b: [u8; CALLSIGN_LEN] = buf.get(at..at + CALLSIGN_LEN)?.try_into().ok()?;
    Some(Callsign::from_bytes(b))
}

fn check_len(len: usize, want: usize) -> Result<(), ParseError> {
    if len < want {
        Err(ParseError::TooShort)
    } else if len > want {
        Err(ParseError::BadLength)
    } else {
        Ok(())
    }
}

impl<'a, E: Extension<'a>> Packet<'a, E> {
    /// Parses a datagram. The extension is asked first, but only for buffers
    /// of 4 bytes or more; shorter ones return `TooShort`.
    pub fn parse(buf: &'a [u8]) -> Result<Self, ParseError> {
        if buf.len() < TAG_LEN {
            return Err(ParseError::TooShort);
        }
        if let Some(r) = E::parse(buf) {
            return r.map(Packet::Ext);
        }
        let cs = |at| callsign_at(buf, at).ok_or(ParseError::TooShort);
        match &buf[..TAG_LEN] {
            b"YSFP" => {
                check_len(buf.len(), POLL_LEN)?;
                Ok(Packet::Poll { callsign: cs(4)? })
            }
            b"YSFU" => {
                check_len(buf.len(), UNLINK_LEN)?;
                Ok(Packet::Unlink { callsign: cs(4)? })
            }
            b"YSFD" => {
                check_len(buf.len(), DATA_LEN)?;
                let mut frame = [0u8; FRAME_LEN];
                frame.copy_from_slice(&buf[35..DATA_LEN]);
                Ok(Packet::Data {
                    gateway: cs(4)?,
                    source: cs(14)?,
                    dest: cs(24)?,
                    counter: buf[34] >> 1,
                    end: buf[34] & 1 != 0,
                    frame: Frame(frame),
                })
            }
            b"YSFO" => {
                if buf.len() < OPTIONS_MIN_LEN {
                    return Err(ParseError::TooShort);
                }
                if buf.len() > OPTIONS_PADDED_LEN {
                    return Err(ParseError::BadLength);
                }
                Ok(Packet::Options {
                    callsign: cs(4)?,
                    text: &buf[OPTIONS_MIN_LEN..],
                })
            }
            _ => Err(ParseError::UnknownTag),
        }
    }

    /// Writes the packet to `out` and returns the number of bytes written.
    pub fn write(&self, out: &mut [u8]) -> Result<usize, WriteError> {
        self.write_inner(out, false)
    }

    /// Like [`write`](Self::write), but `Options` text is padded with spaces to 50 bytes.
    pub fn write_padded(&self, out: &mut [u8]) -> Result<usize, WriteError> {
        self.write_inner(out, true)
    }

    fn write_inner(&self, out: &mut [u8], pad: bool) -> Result<usize, WriteError> {
        match self {
            Packet::Poll { callsign } => put(out, b"YSFP", &[&callsign.0]),
            Packet::Unlink { callsign } => put(out, b"YSFU", &[&callsign.0]),
            Packet::Data {
                gateway,
                source,
                dest,
                counter,
                end,
                frame,
            } => {
                let flags = [(counter << 1) | u8::from(*end)];
                put(
                    out,
                    b"YSFD",
                    &[&gateway.0, &source.0, &dest.0, &flags, &frame.0],
                )
            }
            Packet::Options { callsign, text } => {
                if text.len() > OPTIONS_TEXT_MAX {
                    return Err(WriteError::TextTooLong);
                }
                if pad && out.len() < OPTIONS_PADDED_LEN {
                    return Err(WriteError::BufferTooSmall);
                }
                let n = put(out, b"YSFO", &[&callsign.0, text])?;
                if !pad {
                    return Ok(n);
                }
                // Checked above: out.len() >= OPTIONS_PADDED_LEN.
                out.get_mut(n..OPTIONS_PADDED_LEN)
                    .ok_or(WriteError::BufferTooSmall)?
                    .fill(b' ');
                Ok(OPTIONS_PADDED_LEN)
            }
            Packet::Ext(e) => e.write(out),
        }
    }
}

/// Writes `tag` and `parts` back to back; returns the total length.
fn put(out: &mut [u8], tag: &[u8; TAG_LEN], parts: &[&[u8]]) -> Result<usize, WriteError> {
    let total = TAG_LEN + parts.iter().map(|p| p.len()).sum::<usize>();
    let dst = out.get_mut(..total).ok_or(WriteError::BufferTooSmall)?;
    dst[..TAG_LEN].copy_from_slice(tag);
    let mut at = TAG_LEN;
    for p in parts {
        dst[at..at + p.len()].copy_from_slice(p);
        at += p.len();
    }
    Ok(total)
}
