use ysf::network::*;
use ysf::{Callsign, Extension, Frame, Packet, ParseError, WriteError};

// All plain-YSF tests go through the public alias.
use ysf::YsfPacket as P;

fn cs(s: &str) -> Callsign {
    Callsign::new(s).unwrap()
}

#[test]
fn poll_round_trip() {
    let p = P::Poll {
        callsign: cs("N1ABC"),
    };
    let mut b = [0u8; 64];
    let n = p.write(&mut b).unwrap();
    assert_eq!(&b[..n], b"YSFPN1ABC     ");
    assert_eq!(P::parse(&b[..n]), Ok(p));
}

#[test]
fn unlink_round_trip() {
    let p = P::Unlink {
        callsign: cs("N1ABC"),
    };
    let mut b = [0u8; 64];
    let n = p.write(&mut b).unwrap();
    assert_eq!(&b[..n], b"YSFUN1ABC     ");
    assert_eq!(P::parse(&b[..n]), Ok(p));
}

fn data(counter: u8, end: bool) -> P<'static> {
    let mut f = Frame::new();
    f.0[100] = 0x5A;
    P::Data {
        gateway: cs("GW"),
        source: cs("SRC"),
        dest: cs("ALL"),
        counter,
        end,
        frame: f,
    }
}

#[test]
fn data_counter_and_end() {
    let p = data(0x45, true);
    let mut b = [0u8; 200];
    let n = p.write(&mut b).unwrap();
    assert_eq!(n, DATA_LEN);
    assert_eq!(b[34], 0x8B);
    assert_eq!(&b[..4], b"YSFD");
    assert_eq!(P::parse(&b[..n]), Ok(p));
}

#[test]
fn data_counter_masked() {
    let mut b = [0u8; 200];
    data(0xFF, false).write(&mut b).unwrap();
    assert_eq!(b[34], 0xFE);
    data(0xFF, true).write(&mut b).unwrap();
    assert_eq!(b[34], 0xFF);
}

#[test]
fn options_exact_and_padded() {
    let p = P::Options {
        callsign: cs("N1ABC"),
        text: b"group=91",
    };
    let mut b = [0u8; 64];
    assert_eq!(p.write(&mut b), Ok(22));
    assert_eq!(P::parse(&b[..22]), Ok(p.clone()));
    let mut b = [0u8; 64];
    assert_eq!(p.write_padded(&mut b), Ok(50));
    assert!(b[22..50].iter().all(|&c| c == b' '));
    match P::parse(&b[..50]) {
        Ok(P::Options { text, .. }) => assert_eq!(text.len(), 36),
        other => panic!("{other:?}"),
    }
    let mut small = [0u8; 30];
    assert_eq!(p.write_padded(&mut small), Err(WriteError::BufferTooSmall));
}

#[test]
fn short_inputs_never_panic() {
    for tag in [b"YSFP", b"YSFU", b"YSFD", b"YSFO", b"XXXX"] {
        let mut b = [0u8; 160];
        b[..4].copy_from_slice(tag);
        for n in 0..160 {
            let _ = P::parse(&b[..n]);
        }
    }
    assert_eq!(P::parse(b"YS").err(), Some(ParseError::TooShort));
}

#[test]
fn ysfd_154_bytes_is_too_short() {
    let mut b = [0u8; 154];
    b[..4].copy_from_slice(b"YSFD");
    assert_eq!(P::parse(&b).err(), Some(ParseError::TooShort));
}

#[test]
fn wrong_lengths() {
    let mut b = [0u8; 160];
    for (tag, max) in [(b"YSFP", 14), (b"YSFU", 14), (b"YSFD", 155)] {
        b[..4].copy_from_slice(tag);
        assert_eq!(P::parse(&b[..max - 1]).err(), Some(ParseError::TooShort));
        assert_eq!(P::parse(&b[..max + 1]).err(), Some(ParseError::BadLength));
    }
    b[..4].copy_from_slice(b"YSFO");
    assert_eq!(P::parse(&b[..13]).err(), Some(ParseError::TooShort));
    assert!(P::parse(&b[..14]).is_ok());
}

#[test]
fn write_small_buffer() {
    let mut b = [0u8; 13];
    assert_eq!(
        P::Poll { callsign: cs("A") }.write(&mut b),
        Err(WriteError::BufferTooSmall)
    );
    let mut b = [0u8; 154];
    assert_eq!(
        data(0, false).write(&mut b),
        Err(WriteError::BufferTooSmall)
    );
}

#[test]
fn options_text_too_long() {
    let p = P::Options {
        callsign: cs("A"),
        text: &[b'x'; 37],
    };
    let mut b = [0u8; 64];
    assert_eq!(p.write(&mut b), Err(WriteError::TextTooLong));
    assert_eq!(p.write_padded(&mut b), Err(WriteError::TextTooLong));
    let mut d = [0u8; 51];
    d[..4].copy_from_slice(b"YSFO");
    assert_eq!(P::parse(&d).err(), Some(ParseError::BadLength));
}

#[test]
fn unknown_tag() {
    assert_eq!(
        P::parse(b"YSFIxxxxxxxxxx").err(),
        Some(ParseError::UnknownTag)
    );
}

#[derive(Debug, PartialEq)]
struct TestExt;

impl<'a> Extension<'a> for TestExt {
    fn parse(buf: &'a [u8]) -> Option<Result<Self, ParseError>> {
        buf.starts_with(b"YSFP").then_some(Ok(TestExt))
    }
    fn write(&self, out: &mut [u8]) -> Result<usize, WriteError> {
        out.get_mut(..4)
            .ok_or(WriteError::BufferTooSmall)?
            .copy_from_slice(b"TEST");
        Ok(4)
    }
}

#[test]
fn extension_is_asked_first() {
    let p = Packet::<TestExt>::parse(b"YSFPN1ABC     ");
    assert_eq!(p, Ok(Packet::Ext(TestExt)));
    let mut b = [0u8; 8];
    assert_eq!(Packet::<TestExt>::Ext(TestExt).write(&mut b), Ok(4));
    // Unclaimed tags still reach the core parser.
    assert!(matches!(
        Packet::<TestExt>::parse(b"YSFUN1ABC     "),
        Ok(Packet::Unlink { .. })
    ));
}
