//! CRC-CCITT16 as used by YSF (port of `CCRC::addCCITT162` / `checkCCITT162`).
//!
//! Copyright (C) 2015,2016,2023,2025 by Jonathan Naylor G4KLX
//! Rust port (C) 2026 Stefano Lande
//!
//! SPDX-License-Identifier: GPL-2.0-or-later

/// Table for polynomial 0x1021, identical to G4KLX's `CCITT16_TABLE2`.
const TABLE: [u16; 256] = {
    let mut t = [0u16; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = (i as u16) << 8;
        let mut b = 0;
        while b < 8 {
            c = if c & 0x8000 != 0 {
                (c << 1) ^ 0x1021
            } else {
                c << 1
            };
            b += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
};

/// CRC over all but the last two bytes. The C++ union puts the low byte in
/// `crc8[0]`; explicit shifts keep this independent of target byte order.
fn crc(data: &[u8]) -> u16 {
    let c = data.iter().fold(0u16, |c, &b| {
        (c << 8) ^ TABLE[usize::from((c >> 8) as u8 ^ b)]
    });
    !c
}

/// Writes the CRC of `buf[..len-2]` into the last two bytes (high byte first).
/// Does nothing if `buf.len() < 3`.
pub fn add_ccitt16(buf: &mut [u8]) {
    if buf.len() < 3 {
        return;
    }
    let n = buf.len() - 2;
    let c = crc(&buf[..n]);
    buf[n..].copy_from_slice(&c.to_be_bytes());
}

/// Returns true if the last two bytes of `buf` hold the CRC of the rest.
/// Returns false if `buf.len() < 3`.
pub fn check_ccitt16(buf: &[u8]) -> bool {
    if buf.len() < 3 {
        return false;
    }
    let n = buf.len() - 2;
    buf[n..] == crc(&buf[..n]).to_be_bytes()
}
