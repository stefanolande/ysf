//! Frame Information CHannel Header (FICH): frame type, FN, DT and DG-ID.
//!
//! Copyright (C) 2016,2017,2019,2020,2021,2023,2025 by Jonathan Naylor G4KLX
//! Rust port (C) 2026 Stefano Lande
//!
//! SPDX-License-Identifier: GPL-2.0-or-later

use crate::bits::{read_bit, write_bit};
use crate::convolution::{self, Viterbi};
use crate::golay::{decode24128_bytes, encode24128};
use crate::{Frame, crc};

/// Position of the first bit of each of the 100 bit pairs in the FICH area.
const INTERLEAVE_TABLE: [usize; 100] = {
    let mut t = [0usize; 100];
    let mut i = 0;
    while i < 100 {
        t[i] = (i / 5) * 2 + (i % 5) * 40;
        i += 1;
    }
    t
};

/// Frame indicator.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fi {
    /// Header frame.
    Header = 0,
    /// Communications frame.
    Communications = 1,
    /// Terminator frame.
    Terminator = 2,
    /// Test frame.
    Test = 3,
}

/// Data type.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dt {
    /// V/D mode 1.
    VdMode1 = 0,
    /// Data FR mode.
    DataFrMode = 1,
    /// V/D mode 2.
    VdMode2 = 2,
    /// Voice FR mode.
    VoiceFrMode = 3,
}

/// Call mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cm {
    /// Group call.
    Group1 = 0,
    /// Group call, second code.
    Group2 = 1,
    /// Individual call.
    Individual = 3,
    /// Reserved.
    Reserved = 2,
}

/// Repeater busy state (MR).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mr {
    /// Direct.
    Direct,
    /// Repeater not busy.
    NotBusy,
    /// Repeater busy.
    Busy,
    /// Any other value.
    Other(u8),
}

/// The 4 FICH bytes (before CRC).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Fich {
    raw: [u8; 4],
}

impl Fich {
    /// Builds a FICH from its 4 raw bytes.
    pub fn from_raw(raw: [u8; 4]) -> Fich {
        Fich { raw }
    }

    /// The 4 raw bytes.
    pub fn raw(&self) -> [u8; 4] {
        self.raw
    }

    /// Decodes the 25 FICH bytes of a frame. Returns `None` if a Golay word is
    /// uncorrectable or the CRC fails.
    pub fn decode(bytes: &[u8; 25]) -> Option<Fich> {
        let mut v = Viterbi::new();
        for &n in &INTERLEAVE_TABLE {
            v.decode(read_bit(bytes, n) as u8, read_bit(bytes, n + 1) as u8);
        }
        let mut out = [0u8; 13];
        v.chainback(&mut out, 96);
        let mut b = [0u16; 4];
        for (i, w) in b.iter_mut().enumerate() {
            *w = decode24128_bytes(out[i * 3..i * 3 + 3].try_into().ok()?)?;
        }
        let m = [
            (b[0] >> 4) as u8,
            (b[0] << 4) as u8 & 0xF0 | (b[1] >> 8) as u8 & 0x0F,
            b[1] as u8,
            (b[2] >> 4) as u8,
            (b[2] << 4) as u8 & 0xF0 | (b[3] >> 8) as u8 & 0x0F,
            b[3] as u8,
        ];
        crc::check_ccitt16(&m).then(|| Fich {
            raw: [m[0], m[1], m[2], m[3]],
        })
    }

    /// Encodes to the 25 FICH bytes of a frame (CRC, Golay, convolution, interleave).
    pub fn encode(&self) -> [u8; 25] {
        let mut m = [self.raw[0], self.raw[1], self.raw[2], self.raw[3], 0, 0];
        crc::add_ccitt16(&mut m);
        let m = m.map(u16::from);
        let c = [
            encode24128((m[0] << 4) & 0xFF0 | (m[1] >> 4) & 0x00F),
            encode24128((m[1] << 8) & 0xF00 | m[2] & 0x0FF),
            encode24128((m[3] << 4) & 0xFF0 | (m[4] >> 4) & 0x00F),
            encode24128((m[4] << 8) & 0xF00 | m[5] & 0x0FF),
        ];
        let mut conv = [0u8; 13];
        for (i, w) in c.iter().enumerate() {
            conv[i * 3..i * 3 + 3].copy_from_slice(&w.to_be_bytes()[1..]);
        }
        let mut convolved = [0u8; 25];
        convolution::encode(&conv, &mut convolved, 100);
        let mut out = [0u8; 25];
        for (i, &n) in INTERLEAVE_TABLE.iter().enumerate() {
            write_bit(&mut out, n, read_bit(&convolved, 2 * i));
            write_bit(&mut out, n + 1, read_bit(&convolved, 2 * i + 1));
        }
        out
    }

    fn get(&self, byte: usize, shift: u32, mask: u8) -> u8 {
        (self.raw[byte] >> shift) & mask
    }

    fn set(&mut self, byte: usize, shift: u32, mask: u8, v: u8) {
        let m = mask << shift;
        self.raw[byte] = self.raw[byte] & !m | (v << shift) & m;
    }

    /// Frame indicator.
    pub fn fi(&self) -> Fi {
        match self.get(0, 6, 3) {
            0 => Fi::Header,
            1 => Fi::Communications,
            2 => Fi::Terminator,
            _ => Fi::Test,
        }
    }
    /// Sets the frame indicator.
    pub fn set_fi(&mut self, v: Fi) {
        self.set(0, 6, 3, v as u8)
    }
    /// Callsign/communication squelch type (byte 0 bits 5..4).
    pub fn cs(&self) -> u8 {
        self.get(0, 4, 3)
    }
    /// Sets CS (2 bits).
    pub fn set_cs(&mut self, v: u8) {
        self.set(0, 4, 3, v)
    }
    /// Call mode.
    pub fn cm(&self) -> Cm {
        match self.get(0, 2, 3) {
            0 => Cm::Group1,
            1 => Cm::Group2,
            3 => Cm::Individual,
            _ => Cm::Reserved,
        }
    }
    /// Sets the call mode.
    pub fn set_cm(&mut self, v: Cm) {
        self.set(0, 2, 3, v as u8)
    }
    /// Block number.
    pub fn bn(&self) -> u8 {
        self.get(0, 0, 3)
    }
    /// Sets BN (2 bits).
    pub fn set_bn(&mut self, v: u8) {
        self.set(0, 0, 3, v)
    }
    /// Block total.
    pub fn bt(&self) -> u8 {
        self.get(1, 6, 3)
    }
    /// Sets BT (2 bits).
    pub fn set_bt(&mut self, v: u8) {
        self.set(1, 6, 3, v)
    }
    /// Frame number.
    pub fn fn_(&self) -> u8 {
        self.get(1, 3, 7)
    }
    /// Sets FN (3 bits).
    pub fn set_fn(&mut self, v: u8) {
        self.set(1, 3, 7, v)
    }
    /// Frame total.
    pub fn ft(&self) -> u8 {
        self.get(1, 0, 7)
    }
    /// Sets FT (3 bits).
    pub fn set_ft(&mut self, v: u8) {
        self.set(1, 0, 7, v)
    }
    /// Data type.
    pub fn dt(&self) -> Dt {
        match self.get(2, 0, 3) {
            0 => Dt::VdMode1,
            1 => Dt::DataFrMode,
            2 => Dt::VdMode2,
            _ => Dt::VoiceFrMode,
        }
    }
    /// Sets the data type.
    pub fn set_dt(&mut self, v: Dt) {
        self.set(2, 0, 3, v as u8)
    }
    /// MR (reads 2 bits, as G4KLX).
    pub fn mr(&self) -> Mr {
        match self.get(2, 3, 3) {
            0 => Mr::Direct,
            1 => Mr::NotBusy,
            2 => Mr::Busy,
            n => Mr::Other(n),
        }
    }
    /// Sets MR (writes 3 bits, as G4KLX).
    pub fn set_mr(&mut self, v: Mr) {
        let n = match v {
            Mr::Direct => 0,
            Mr::NotBusy => 1,
            Mr::Busy => 2,
            Mr::Other(n) => n,
        };
        self.set(2, 3, 7, n)
    }
    /// VoIP flag.
    pub fn voip(&self) -> bool {
        self.get(2, 2, 1) != 0
    }
    /// Sets the VoIP flag.
    pub fn set_voip(&mut self, v: bool) {
        self.set(2, 2, 1, v as u8)
    }
    /// Dev flag.
    pub fn dev(&self) -> bool {
        self.get(2, 6, 1) != 0
    }
    /// Sets the Dev flag.
    pub fn set_dev(&mut self, v: bool) {
        self.set(2, 6, 1, v as u8)
    }
    /// Squelch flag (byte 3 bit 7).
    pub fn sql(&self) -> bool {
        self.get(3, 7, 1) != 0
    }
    /// Sets the squelch flag.
    pub fn set_sql(&mut self, v: bool) {
        self.set(3, 7, 1, v as u8)
    }
    /// DG-ID (byte 3 bits 6..0).
    pub fn dg_id(&self) -> u8 {
        self.get(3, 0, 0x7F)
    }
    /// Sets the DG-ID (7 bits, keeps bit 7).
    pub fn set_dg_id(&mut self, v: u8) {
        self.set(3, 0, 0x7F, v)
    }
}

impl Frame {
    /// Decodes the FICH of this frame; `None` if it is corrupt.
    pub fn fich(&self) -> Option<Fich> {
        Fich::decode(self.fich_bytes())
    }

    /// Encodes `f` into the FICH area of this frame.
    pub fn set_fich(&mut self, f: &Fich) {
        *self.fich_bytes_mut() = f.encode();
    }
}
