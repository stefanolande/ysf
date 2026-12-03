use ysf::golay::*;
mod common;

#[test]
fn encode24128_matches() {
    let c = common::cases("golay24128_encode");
    assert_eq!(c.len(), 4096);
    for (i, o) in c {
        let v = u16::from_be_bytes([i[0], i[1]]);
        assert_eq!(
            encode24128(v),
            u32::from_be_bytes([0, o[0], o[1], o[2]]),
            "{v:03x}"
        );
    }
}

#[test]
fn decode24128_matches() {
    for (i, o) in common::cases("golay24128_decode") {
        let code = u32::from_be_bytes([0, i[0], i[1], i[2]]);
        let want = (o[0] != 0).then(|| u16::from_be_bytes([o[1], o[2]]));
        assert_eq!(decode24128(code), want, "{code:06x}");
        assert_eq!(decode24128_bytes(&[i[0], i[1], i[2]]), want);
    }
}

#[test]
fn decode23127_matches() {
    for (i, o) in common::cases("golay23127_decode") {
        let code = u32::from_be_bytes([0, i[0], i[1], i[2]]);
        assert_eq!(
            decode23127(code),
            u16::from_be_bytes([o[0], o[1]]),
            "{code:06x}"
        );
    }
}

#[test]
fn round_trip_all_4096() {
    for v in 0..4096u16 {
        assert_eq!(decode24128(encode24128(v)), Some(v));
        // encode23127 is the 24-bit word without parity; decode23127 takes the 23-bit word.
        assert_eq!(decode23127(encode23127(v) >> 1), v);
    }
}

#[test]
fn decode23127_out_of_range_input_returns() {
    decode23127(0x80_0000);
    decode23127(u32::MAX);
}
