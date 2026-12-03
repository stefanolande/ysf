use ysf::convolution::{Viterbi, encode};
mod common;

fn read_bit(b: &[u8], i: usize) -> u8 {
    (b[i >> 3] >> (7 - (i & 7))) & 1
}

fn check_encode(name: &str, n: usize) {
    for (inp, want) in common::cases(name) {
        let mut out = vec![0u8; want.len()];
        encode(&inp, &mut out, n);
        assert_eq!(out, want);
    }
}

fn check_decode(name: &str, steps: usize, n_bits: usize) {
    for (inp, want) in common::cases(name) {
        let mut v = Viterbi::new();
        for i in 0..steps {
            v.decode(read_bit(&inp, 2 * i), read_bit(&inp, 2 * i + 1));
        }
        let mut out = vec![0u8; want.len()];
        v.chainback(&mut out, n_bits);
        assert_eq!(out, want);
    }
}

#[test]
fn encode_100_matches() {
    check_encode("conv_encode_100", 100);
}
#[test]
fn encode_180_matches() {
    check_encode("conv_encode_180", 180);
}
#[test]
fn decode_96_matches() {
    check_decode("conv_decode_96", 100, 96);
}
#[test]
fn decode_176_matches() {
    check_decode("conv_decode_176", 180, 176);
}
