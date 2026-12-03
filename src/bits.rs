//! Bit helpers: bit 0 is the MSB of byte 0.
//!
//! Copyright (C) 2009-2016,2021,2023,2025 by Jonathan Naylor G4KLX
//! Rust port (C) 2026 Stefano Lande
//!
//! SPDX-License-Identifier: GPL-2.0-or-later

pub(crate) fn read_bit(buf: &[u8], i: usize) -> bool {
    buf[i >> 3] & (0x80 >> (i & 7)) != 0
}

pub(crate) fn write_bit(buf: &mut [u8], i: usize, v: bool) {
    let m = 0x80 >> (i & 7);
    if v {
        buf[i >> 3] |= m;
    } else {
        buf[i >> 3] &= !m;
    }
}
