mod common;

#[test]
fn add_matches_g4klx() {
    for (input, expected) in common::cases("crc16") {
        let mut b = input.clone();
        ysf::crc::add_ccitt16(&mut b);
        assert_eq!(b, expected);
    }
}

#[test]
fn check_accepts_g4klx_and_rejects_flip() {
    for (_, out) in common::cases("crc16") {
        assert!(ysf::crc::check_ccitt16(&out));
        let mut bad = out.clone();
        bad[0] ^= 0x01;
        assert!(!ysf::crc::check_ccitt16(&bad));
    }
}

#[test]
fn short_buffers_do_not_panic() {
    ysf::crc::add_ccitt16(&mut [0u8; 2]);
    assert!(!ysf::crc::check_ccitt16(&[0u8; 2]));
}
