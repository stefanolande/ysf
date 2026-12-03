//! YSF rate 1/2, K = 5 convolutional encoder and Viterbi decoder (port of `CYSFConvolution`).
//!
//! Copyright (C) 2009-2016,2021,2023,2025 by Jonathan Naylor G4KLX
//! Rust port (C) 2026 Stefano Lande
//!
//! SPDX-License-Identifier: GPL-2.0-or-later

use crate::bits::{read_bit, write_bit};

const BRANCH_TABLE1: [u8; 8] = [0, 0, 0, 0, 1, 1, 1, 1];
const BRANCH_TABLE2: [u8; 8] = [0, 1, 1, 0, 0, 1, 1, 0];
const NUM_OF_STATES_D2: usize = 8;
const NUM_OF_STATES: usize = 16;
const M: u16 = 2;
const K: u32 = 5;
const MAX_STEPS: usize = 180;

/// Encode `n_bits` bits of `input` into `2 * n_bits` bits in `out`.
///
/// # Panics
/// Panics if `input` holds fewer than `n_bits` bits or `out` fewer than `2 * n_bits` bits.
/// This is a caller bug, not an input error.
pub fn encode(input: &[u8], out: &mut [u8], n_bits: usize) {
    let (mut d1, mut d2, mut d3, mut d4) = (false, false, false, false);
    for i in 0..n_bits {
        let d = read_bit(input, i);
        write_bit(out, 2 * i, d ^ d3 ^ d4);
        write_bit(out, 2 * i + 1, d ^ d1 ^ d2 ^ d4);
        (d4, d3, d2, d1) = (d3, d2, d1, d);
    }
}

/// Viterbi decoder for the YSF convolutional code. Holds up to 180 steps.
#[derive(Clone, Debug)]
pub struct Viterbi {
    metrics: [u16; NUM_OF_STATES],
    decisions: [u64; MAX_STEPS],
    steps: usize,
}

impl Default for Viterbi {
    fn default() -> Self {
        Self::new()
    }
}

impl Viterbi {
    /// Create a decoder in the start state.
    pub fn new() -> Self {
        Self {
            metrics: [0; NUM_OF_STATES],
            decisions: [0; MAX_STEPS],
            steps: 0,
        }
    }

    /// Feed one received bit pair (each 0 or 1).
    ///
    /// # Panics
    /// Panics on the 181st call: the decoder holds 180 steps. This is a caller bug.
    pub fn decode(&mut self, s0: u8, s1: u8) {
        let mut new = [0u16; NUM_OF_STATES];
        let mut dec = 0u64;
        for i in 0..NUM_OF_STATES_D2 {
            let j = i * 2;
            let metric = u16::from(BRANCH_TABLE1[i] ^ s0) + u16::from(BRANCH_TABLE2[i] ^ s1);
            let (a, b) = (self.metrics[i], self.metrics[i + NUM_OF_STATES_D2]);

            let m0 = a.wrapping_add(metric);
            let m1 = b.wrapping_add(M.wrapping_sub(metric));
            let d0 = m0 >= m1;
            new[j] = if d0 { m1 } else { m0 };

            let m0 = a.wrapping_add(M.wrapping_sub(metric));
            let m1 = b.wrapping_add(metric);
            let d1 = m0 >= m1;
            new[j + 1] = if d1 { m1 } else { m0 };

            dec |= (u64::from(d1) << (j + 1)) | (u64::from(d0) << j);
        }
        self.decisions[self.steps] = dec;
        self.steps += 1;
        self.metrics = new;
    }

    /// Trace back `n_bits` decoded bits into `out` and return the minimum path metric.
    ///
    /// # Panics
    /// Panics if `n_bits` exceeds the steps decoded so far or `out` is too short.
    /// This is a caller bug.
    pub fn chainback(&self, out: &mut [u8], n_bits: usize) -> u32 {
        let mut state = 0u32;
        let mut p = self.steps;
        for n in (0..n_bits).rev() {
            p -= 1;
            let bit = (self.decisions[p] >> (state >> (9 - K))) & 1;
            state = ((bit as u32) << 7) | (state >> 1);
            write_bit(out, n, bit != 0);
        }
        u32::from(self.metrics.iter().copied().min().unwrap_or(0))
    }
}
