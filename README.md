# ysf

`no_std` Rust port of G4KLX's YSF (Yaesu System Fusion) protocol code.

License: GPL-2.0-or-later (derived from G4KLX code).

## Reference code (pinned)

- MMDVMHost `348d65ac138162287d5987a1c2d2d09be1cb081b`
- YSFClients `b709e418f21000ebbad0b9599ff0158a7b216137` (reference for the network code).

## Features

- `std`: enables `std` support (the crate is `no_std` by default).

## Example

```rust
use ysf::{Callsign, Dt, Fich, Frame, Packet, payload};

// Build a YSFD datagram: DG-ID 5, V/D mode 2, frame number 1.
let mut fich = Fich::from_raw([0; 4]);
fich.set_dg_id(5);
fich.set_dt(Dt::VdMode2);
fich.set_fn(1);
let mut frame = Frame::new();
frame.set_fich(&fich);
let call = |s| Callsign::new(s).unwrap();
let pkt = Packet::<ysf::NoExtension>::Data {
    gateway: call("GATEWAY"),
    source: call("N0CALL"),
    dest: call("ALL"),
    counter: 0,
    end: false,
    frame,
};
let mut buf = [0u8; 200];
let n = pkt.write(&mut buf).unwrap();

// Parse it, read the DG-ID from the FICH, rewrite the VD2 source DCH (FN 1).
if let Packet::Data { mut frame, .. } = Packet::<ysf::NoExtension>::parse(&buf[..n]).unwrap() {
    let fich = frame.fich().unwrap();
    assert_eq!(fich.dg_id(), 5);
    assert_eq!(fich.dt(), Dt::VdMode2);
    payload::write_vd2_dch(&mut frame, call("M0XYZ").as_bytes());
    assert_eq!(payload::read_vd2_dch(&frame), Some(*call("M0XYZ").as_bytes()));
} else {
    unreachable!();
}
```

## Regenerating the golden fixtures

The tests in `tests/` compare against vectors made by the original C++ code.
`curl`, `make` and a C++17 compiler are needed:

```sh
make -C tools/golden clean fixtures
```

This downloads the pinned MMDVMHost sources into `tools/golden/src/` (not committed)
and rewrites `tests/fixtures/*.txt`. The output is deterministic.
