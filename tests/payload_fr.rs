mod common;
use common::cases;
use ysf::payload::{read_header, write_header};
use ysf::{Callsign, Frame};

fn cs(b: &[u8]) -> Callsign {
    Callsign::from_bytes(b.try_into().unwrap())
}

#[test]
fn header_write_matches() {
    for (i, o) in cases("header_write") {
        let mut f = Frame::new();
        write_header(
            &mut f,
            i[..20].try_into().unwrap(),
            i[20..].try_into().unwrap(),
        );
        assert_eq!(f.0.to_vec(), o);
    }
}

#[test]
fn header_read_round_trip() {
    for (i, o) in cases("header_write") {
        let h = read_header(&Frame(o.try_into().unwrap())).unwrap();
        assert_eq!(h.dest, cs(&i[..10]));
        assert_eq!(h.source, cs(&i[10..20]));
        assert_eq!(h.downlink, cs(&i[20..30]));
        assert_eq!(h.uplink, cs(&i[30..40]));
    }
}

#[test]
fn header_read_corrects_one_flip_per_block() {
    for (i, o) in cases("header_write") {
        let mut f = Frame(o.try_into().unwrap());
        for k in 0..5 {
            f.0[30 + k * 18 + 3] ^= 0x10;
        }
        let h = read_header(&f).unwrap();
        assert_eq!(h.dest, cs(&i[..10]));
        assert_eq!(h.source, cs(&i[10..20]));
    }
}

#[test]
fn header_read_rejects_garbage() {
    assert!(read_header(&Frame([0xA5; 120])).is_none());
}
