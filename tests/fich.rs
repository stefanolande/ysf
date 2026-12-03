mod common;
use common::cases;
use ysf::{Dt, Fi, Fich};

#[test]
fn encode_matches() {
    for (i, o) in cases("fich_encode") {
        assert_eq!(Fich::from_raw(i.try_into().unwrap()).encode().to_vec(), o);
    }
}

#[test]
fn decode_matches() {
    for (i, o) in cases("fich_decode") {
        let got = Fich::decode(&i.try_into().unwrap());
        if o[0] == 0 {
            assert!(got.is_none())
        } else {
            assert_eq!(got.unwrap().raw().to_vec(), o[1..])
        }
    }
}

#[test]
fn heavy_corruption_is_rejected() {
    let mut b = Fich::from_raw([0x41, 0x2A, 0x02, 0x5B]).encode();
    for x in b.iter_mut().take(8) {
        *x ^= 0xFF;
    }
    assert!(Fich::decode(&b).is_none());
}

#[test]
fn setters_touch_only_their_bits() {
    let mut f = Fich::from_raw([0xFF; 4]);
    f.set_dg_id(0);
    assert_eq!(f.raw(), [0xFF, 0xFF, 0xFF, 0x80]);
    let mut f = Fich::from_raw([0; 4]);
    f.set_fn(7);
    assert_eq!(f.raw(), [0, 0x38, 0, 0]);
}

#[test]
fn getters_on_known_value() {
    let f = Fich::from_raw([0x41, 0x2A, 0x02, 0x5B]);
    assert_eq!(f.fi(), Fi::Communications);
    assert_eq!(f.fn_(), 5);
    assert_eq!(f.dt(), Dt::VdMode2);
    assert_eq!(f.dg_id(), 0x5B);
}

#[test]
fn frame_roundtrip() {
    let f = Fich::from_raw([0x41, 0x2A, 0x02, 0x5B]);
    let mut fr = ysf::Frame::new();
    fr.set_fich(&f);
    assert_eq!(fr.fich(), Some(f));
}
