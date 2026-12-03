mod common;
use common::cases;
use ysf::payload::{
    DchContent, dch_content, read_vd1_dch, read_vd2_dch, write_vd1_dch, write_vd2_dch,
};
use ysf::{Dt, Frame};

#[test]
fn vd1_write_matches() {
    for (i, o) in cases("vd1_dch_write") {
        let mut f = Frame::new();
        write_vd1_dch(&mut f, i[..].try_into().unwrap());
        assert_eq!(f.0.to_vec(), o);
    }
}

#[test]
fn vd2_write_matches() {
    for (i, o) in cases("vd2_dch_write") {
        let mut f = Frame::new();
        write_vd2_dch(&mut f, i[..].try_into().unwrap());
        assert_eq!(f.0.to_vec(), o);
    }
}

#[test]
fn vd1_read_round_trip() {
    for (i, o) in cases("vd1_dch_write") {
        let dt = read_vd1_dch(&Frame(o.try_into().unwrap())).unwrap();
        assert_eq!(dt.to_vec(), i);
    }
}

#[test]
fn vd2_read_round_trip() {
    for (i, o) in cases("vd2_dch_write") {
        let dt = read_vd2_dch(&Frame(o.try_into().unwrap())).unwrap();
        assert_eq!(dt.to_vec(), i);
    }
}

#[test]
fn vd2_write_keeps_voice_bits() {
    let mut f = Frame::new();
    f.0.fill(0x5A);
    write_vd2_dch(&mut f, &[b'N'; 10]);
    for g in 0..5 {
        let base = 30 + g * 18;
        assert!(f.0[base + 5..base + 18].iter().all(|&b| b == 0x5A));
    }
}

#[test]
fn dch_content_table() {
    use DchContent::*;
    for (dt, n, want) in [
        (Dt::VdMode2, 0, Dest),
        (Dt::VdMode2, 1, Source),
        (Dt::VdMode2, 2, Downlink),
        (Dt::VdMode2, 3, Uplink),
        (Dt::VdMode2, 4, Other),
        (Dt::VdMode1, 0, Csd1),
        (Dt::VdMode1, 1, DownlinkUplink),
        (Dt::VdMode1, 2, Other),
        (Dt::DataFrMode, 0, Csd1),
        (Dt::DataFrMode, 1, Csd3),
        (Dt::DataFrMode, 2, Other),
        (Dt::VoiceFrMode, 0, Other),
    ] {
        assert_eq!(dch_content(dt, n), want);
    }
}
