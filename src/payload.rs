//! FR-mode data (DT) blocks, the header frame payload, VD1/VD2 data channel
//! (DCH) callsigns and [`dch_content`].
//!
//! Copyright (C) 2016,2017,2020,2023,2025 Jonathan Naylor, G4KLX
//! Copyright (C) 2016 Mathias Weyland, HB9FRV
//! Rust port (C) 2026 Stefano Lande
//!
//! SPDX-License-Identifier: GPL-2.0-or-later

use crate::bits::{read_bit, write_bit};
use crate::convolution::{self, Viterbi};
use crate::{CALLSIGN_LEN, Callsign, Dt, Frame, crc};

/// Position of each of the 180 bit pairs in a 45-byte DT block.
pub(crate) const INTERLEAVE_TABLE_9_20: [usize; 180] = {
    let mut t = [0usize; 180];
    let mut i = 0;
    while i < 180 {
        t[i] = (i / 9) * 2 + (i % 9) * 40;
        i += 1;
    }
    t
};

/// Position of each of the 100 bit pairs in a 25-byte block.
pub(crate) const INTERLEAVE_TABLE_5_20: [usize; 100] = {
    let mut t = [0usize; 100];
    let mut i = 0;
    while i < 100 {
        t[i] = (i / 5) * 2 + (i % 5) * 40;
        i += 1;
    }
    t
};

/// XOR mask applied to the 20 data bytes of a DT block.
pub(crate) const WHITENING_DATA: [u8; 20] = [
    0x93, 0xD7, 0x51, 0x21, 0x9C, 0x2F, 0x6C, 0xD0, 0xEF, 0x0F, 0xF8, 0x3D, 0xF1, 0x73, 0x20, 0x94,
    0xED, 0x1E, 0x7C, 0xD8,
];

/// Callsigns carried by a header frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HeaderData {
    /// Destination callsign (CSD1, first half).
    pub dest: Callsign,
    /// Source callsign (CSD1, second half).
    pub source: Callsign,
    /// Downlink callsign (CSD2, first half).
    pub downlink: Callsign,
    /// Uplink callsign (CSD2, second half).
    pub uplink: Callsign,
}

/// Writes one DT block; `offset` is 0 for DT1 and 9 for DT2.
fn write_dt(frame: &mut Frame, dt: &[u8; 20], offset: usize) {
    let mut data = [0u8; 23];
    for (o, (d, w)) in data.iter_mut().zip(dt.iter().zip(&WHITENING_DATA)) {
        *o = d ^ w;
    }
    crc::add_ccitt16(&mut data[..22]);

    let mut convolved = [0u8; 45];
    convolution::encode(&data, &mut convolved, 180);

    let mut bytes = [0u8; 45];
    for (i, &n) in INTERLEAVE_TABLE_9_20.iter().enumerate() {
        write_bit(&mut bytes, n, read_bit(&convolved, 2 * i));
        write_bit(&mut bytes, n + 1, read_bit(&convolved, 2 * i + 1));
    }

    let payload = frame.payload_mut();
    for i in 0..5 {
        payload[offset + i * 18..offset + i * 18 + 9].copy_from_slice(&bytes[i * 9..i * 9 + 9]);
    }
}

/// Reads one DT block; `None` if the CRC fails.
fn read_dt(frame: &Frame, offset: usize) -> Option<[u8; 20]> {
    let payload = frame.payload();
    let mut dch = [0u8; 45];
    for i in 0..5 {
        dch[i * 9..i * 9 + 9].copy_from_slice(&payload[offset + i * 18..offset + i * 18 + 9]);
    }

    let mut v = Viterbi::new();
    for &n in &INTERLEAVE_TABLE_9_20 {
        v.decode(read_bit(&dch, n) as u8, read_bit(&dch, n + 1) as u8);
    }
    let mut out = [0u8; 23];
    v.chainback(&mut out, 176);
    if !crc::check_ccitt16(&out[..22]) {
        return None;
    }
    let mut dt = [0u8; 20];
    for (o, (d, w)) in dt.iter_mut().zip(out.iter().zip(&WHITENING_DATA)) {
        *o = d ^ w;
    }
    Some(dt)
}

/// Writes the first FR-mode data block (20 bytes) into the payload.
pub fn write_fr_dt1(frame: &mut Frame, dt: &[u8; 20]) {
    write_dt(frame, dt, 0);
}

/// Writes the second FR-mode data block (20 bytes) into the payload.
pub fn write_fr_dt2(frame: &mut Frame, dt: &[u8; 20]) {
    write_dt(frame, dt, 9);
}

/// Reads the first FR-mode data block; `None` if its CRC fails.
pub fn read_fr_dt1(frame: &Frame) -> Option<[u8; 20]> {
    read_dt(frame, 0)
}

/// Reads the second FR-mode data block; `None` if its CRC fails.
pub fn read_fr_dt2(frame: &Frame) -> Option<[u8; 20]> {
    read_dt(frame, 9)
}

/// Writes a header frame payload from the two 20-byte CSD blocks.
pub fn write_header(frame: &mut Frame, csd1: &[u8; 20], csd2: &[u8; 20]) {
    write_fr_dt1(frame, csd1);
    write_fr_dt2(frame, csd2);
}

fn callsign_at(b: &[u8; 20], i: usize) -> Callsign {
    let mut c = [b' '; CALLSIGN_LEN];
    c.copy_from_slice(&b[i..i + CALLSIGN_LEN]);
    Callsign::from_bytes(c)
}

/// Reads the callsigns of a header frame. `None` if CSD1 fails its CRC;
/// downlink and uplink are spaces if CSD2 fails (as in the C++ code).
pub fn read_header(frame: &Frame) -> Option<HeaderData> {
    let csd1 = read_fr_dt1(frame)?;
    let blank = Callsign::from_bytes([b' '; CALLSIGN_LEN]);
    let (downlink, uplink) = match read_fr_dt2(frame) {
        Some(c) => (callsign_at(&c, 0), callsign_at(&c, CALLSIGN_LEN)),
        None => (blank, blank),
    };
    Some(HeaderData {
        dest: callsign_at(&csd1, 0),
        source: callsign_at(&csd1, CALLSIGN_LEN),
        downlink,
        uplink,
    })
}

/// Writes the V/D mode 1 data channel (20 bytes); same layout as FR DT1.
pub fn write_vd1_dch(frame: &mut Frame, dt: &[u8; 20]) {
    write_dt(frame, dt, 0);
}

/// Reads the V/D mode 1 data channel; `None` if its CRC fails.
pub fn read_vd1_dch(frame: &Frame) -> Option<[u8; 20]> {
    read_dt(frame, 0)
}

/// Writes the V/D mode 2 data channel (10 bytes: one callsign).
pub fn write_vd2_dch(frame: &mut Frame, dt: &[u8; 10]) {
    let mut data = [0u8; 13];
    for (o, (d, w)) in data.iter_mut().zip(dt.iter().zip(&WHITENING_DATA)) {
        *o = d ^ w;
    }
    crc::add_ccitt16(&mut data[..12]);

    let mut convolved = [0u8; 25];
    convolution::encode(&data, &mut convolved, 100);

    let mut bytes = [0u8; 25];
    for (i, &n) in INTERLEAVE_TABLE_5_20.iter().enumerate() {
        write_bit(&mut bytes, n, read_bit(&convolved, 2 * i));
        write_bit(&mut bytes, n + 1, read_bit(&convolved, 2 * i + 1));
    }

    let payload = frame.payload_mut();
    for i in 0..5 {
        payload[i * 18..i * 18 + 5].copy_from_slice(&bytes[i * 5..i * 5 + 5]);
    }
}

/// Reads the V/D mode 2 data channel; `None` if its CRC fails.
pub fn read_vd2_dch(frame: &Frame) -> Option<[u8; 10]> {
    let payload = frame.payload();
    let mut dch = [0u8; 25];
    for i in 0..5 {
        dch[i * 5..i * 5 + 5].copy_from_slice(&payload[i * 18..i * 18 + 5]);
    }

    let mut v = Viterbi::new();
    for &n in &INTERLEAVE_TABLE_5_20 {
        v.decode(read_bit(&dch, n) as u8, read_bit(&dch, n + 1) as u8);
    }
    let mut out = [0u8; 13];
    v.chainback(&mut out, 96);
    if !crc::check_ccitt16(&out[..12]) {
        return None;
    }
    let mut dt = [0u8; 10];
    for (o, (d, w)) in dt.iter_mut().zip(out.iter().zip(&WHITENING_DATA)) {
        *o = d ^ w;
    }
    Some(dt)
}

/// What a data channel frame carries, by data type and frame number.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum DchContent {
    /// Destination callsign (V/D mode 2, FN 0).
    Dest,
    /// Source callsign (V/D mode 2, FN 1).
    Source,
    /// Downlink callsign (V/D mode 2, FN 2).
    Downlink,
    /// Uplink callsign (V/D mode 2, FN 3).
    Uplink,
    /// Destination and source callsigns (V/D mode 1 or Data FR mode, FN 0).
    Csd1,
    /// Downlink and uplink callsigns (V/D mode 1, FN 1).
    DownlinkUplink,
    /// Third callsign data block (Data FR mode, FN 1).
    Csd3,
    /// Anything else.
    Other,
}

/// Tells what the data channel of a frame carries.
pub fn dch_content(dt: Dt, fn_: u8) -> DchContent {
    match (dt, fn_) {
        (Dt::VdMode2, 0) => DchContent::Dest,
        (Dt::VdMode2, 1) => DchContent::Source,
        (Dt::VdMode2, 2) => DchContent::Downlink,
        (Dt::VdMode2, 3) => DchContent::Uplink,
        (Dt::VdMode1 | Dt::DataFrMode, 0) => DchContent::Csd1,
        (Dt::DataFrMode, 1) => DchContent::Csd3,
        (Dt::VdMode1, 1) => DchContent::DownlinkUplink,
        _ => DchContent::Other,
    }
}
