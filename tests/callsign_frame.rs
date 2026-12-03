use ysf::{Callsign, Frame};

#[test]
fn callsign_pads() {
    assert_eq!(Callsign::new("N1ABC").unwrap().0, *b"N1ABC     ");
}
#[test]
fn callsign_rejects_long() {
    assert!(Callsign::new("ABCDEFGHIJK").is_err());
}
#[test]
fn callsign_rejects_non_ascii() {
    assert!(Callsign::new("NÖ1").is_err());
}
#[test]
fn callsign_from_raw_bytes_never_fails() {
    let c = Callsign::from_bytes([0xFF; 10]);
    assert_eq!(c.trimmed().len(), 10);
}
#[test]
fn callsign_trimmed_and_as_bytes() {
    let c = Callsign::new("N1ABC").unwrap();
    assert_eq!(c.trimmed(), b"N1ABC");
    assert_eq!(c.as_bytes(), b"N1ABC     ");
}
#[test]
fn frame_new_has_sync() {
    let f = Frame::new();
    assert!(f.has_sync());
    assert_eq!(f.0[5..], [0u8; 115]);
}
#[test]
fn frame_regions() {
    let mut f = Frame::new();
    f.fich_bytes_mut()[0] = 1;
    f.payload_mut()[89] = 2;
    assert_eq!((f.0[5], f.0[119]), (1, 2));
    assert_eq!((f.fich_bytes()[0], f.payload()[89]), (1, 2));
}
