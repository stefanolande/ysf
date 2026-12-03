# `ysf` — a Rust library for Yaesu System Fusion: design

Status: approved 2026-12-03. Changed after approval: extensible packet types, with Brandmeister as the first extension.
Date: 2026-12-03

## Intent and why

YSFBMDirect will be rewritten in Rust. The owner wants this for two reasons:

1. **Learning Rust.**
2. **A smaller binary for pi-star.** At the moment, pi-star runs the gateway with Python 3 and a git clone.

The first part of the rewrite is a standalone YSF library. It has its own repository and crate named `ysf`. The rewritten gateway is its first user. A common YSF library is useful for other projects too, but that is a secondary goal and not a requirement.

No Rust crate for YSF framing exists. Searches of crates.io and GitHub (2026-12-03) found only generic Golay crates (these do not use the MMDVM bit layout) and one small reflector monitor. The name `ysf` is free on crates.io.

The gateway rewrite (tokio, one task with `select!` on two UDP sockets) is a separate project. It gets its own design after this library.

## Goals

- Encode and decode the YSF air-interface frame (120 bytes): sync, FICH, and the data parts of the payload.
- Parse and build the YSF network packets that YSFGateway and reflectors use.
- Give bit-exact results with G4KLX's C++ code (MMDVMHost, YSFClients).
- Give an idiomatic Rust API: value types, no global state, `Result`/`Option` for decode failures.
- Compile for the pi-star targets (`arm-unknown-linux-musleabihf`, `armv7-unknown-linux-musleabihf`) and for desktop.

## Non-goals

- **Audio FEC** (G4KLX `processVDMode1Audio`, `processVDMode2Audio`, `processVoiceFRModeAudio*`). The API must allow it to be added later without breaking changes.
- **Vocoder** (AMBE encode/decode). It is proprietary and out of scope.
- **Sockets, async and I/O.** The library only turns bytes into types and types into bytes. The gateway owns the sockets.
- **Wires-X, DTMF, GPS, APRS** (G4KLX `WiresX.cpp`, `DTMF.cpp`, `GPS.cpp`).
- **Publish on crates.io in v0.1.** Do this later, after the gateway uses the crate. The owner decides when.

## Anti-goals (failure even if it works)

- Output that is different from G4KLX for the same input. The radios and networks depend on that exact behaviour.
- A line-by-line copy of the C++ structure: classes with mutable buffers, `unsigned char*` with offsets, getters for each field. Use G4KLX for behaviour, not for API shape.
- Hidden global state (the Python port uses a module-level `m_fich` and Viterbi state).

## Constraints

- **License: GPL-2.0-or-later.** The code is a port of G4KLX MMDVMHost/YSFClients, which use "GPLv2 or (at your option) any later version", so the port is a derived work. Keep the G4KLX copyright notices in the ported files and add the port author. Projects with MIT or Apache licenses cannot use this crate. The owner accepts this.
- **Reference code:**
  - `g4klx/MMDVMHost` for the air interface (`YSFFICH`, `YSFPayload`, `YSFConvolution`, `Golay24128`, `CRC`, `YSFDefines.h`).
  - `g4klx/YSFClients` `YSFGateway/YSFNetwork.cpp` for the network packets.
  - Pin both at a specific commit and write the commit hashes in the README.
  - The YSFGateway copy of the FICH/Golay code is different from the MMDVMHost copy: YSFGateway does not reject a FICH when Golay cannot correct it. **MMDVMHost is the reference for the air interface.**
  - YSFReflector is no longer in YSFClients (G4KLX removed it in 2023), so it is not a reference.
  - The Python files in YSFBMDirect (`ysf/*.py`) are a secondary reference only.
- **Small binary:** no heavy dependencies. Do not use `bitvec` or `nom`. Write small bit helpers.

## Approaches considered

**Scope** (the owner picked 2):

1. Air-interface coding only. This is the smallest scope, but every user then has to slice network packets by hand.
2. **Air-interface coding plus YSF network packets.** This covers what reflectors, gateways and monitors need. *Picked.*
3. (2) plus audio FEC. This is about three times the work, the gateway does not use it, and it is the most intricate part. It is deferred and can be added later.

**Reference** (the owner picked G4KLX): the Python port is incomplete and has global state. G4KLX is the canonical implementation that MMDVM hotspots use.

**Gateway runtime** (for the next project, recorded here for context): the owner picked tokio over std threads. The reason is learning. The extra binary size (about 1 MB) is acceptable.

## Design

### Repository

A new repository, `ysf` (local: `~/personal-projects/ysf`, GitHub: `stefanolande/ysf`). It is a single library crate, edition 2024, `license = "GPL-2.0-or-later"`. This design doc moves into that repository at `docs/superpowers/specs/` when the repository is created.

### `no_std`

The crate is `#![no_std]` with no `alloc`. All buffers are fixed-size arrays (`[u8; 120]`, `[u8; 25]`, `[u8; 10]`). This costs almost nothing, because the formats are fixed-size, and the crate can then also run on MCU firmware. A `std` feature adds only `std::error::Error` impls.

*My call. Reason: it costs almost nothing and makes the crate more useful.*

### Modules

| Module | Content | G4KLX source |
|---|---|---|
| `crc` | CCITT-16 add/check (`addCCITT162`, `checkCCITT162`) | `CRC.cpp` |
| `golay` | Golay (23,12) and (24,12) encode/decode | `Golay24128.cpp` |
| `convolution` | Rate-1/2 K=5 encoder and Viterbi decoder. The decoder is a value (`Viterbi::new()`), not shared state | `YSFConvolution.cpp` |
| `fich` | `Fich` struct with typed fields; `Fich::decode(&[u8; 25]) -> Option<Fich>`, `Fich::encode(&self) -> [u8; 25]` | `YSFFICH.cpp` |
| `payload` | Two codecs: (a) the FR-mode DT1/DT2 codec, which header/terminator CSD1/CSD2 and data FR mode both use; (b) VD mode 1 and VD mode 2 DCH. Read and write for each | `YSFPayload.cpp` (data parts only) |
| `frame` | `Frame([u8; 120])` with sync check and access to the FICH and payload parts | `YSFDefines.h` |
| `network` | `Packet` enum: parse from `&[u8]`, write to a buffer | `YSFNetwork.cpp`, reflector |
| `callsign` | `Callsign([u8; 10])`: space-padded ASCII, from `&str` with validation | — |

### FICH types

`Fich` keeps the raw 4 data bytes, as G4KLX does, and gives typed getters and setters for each field. This way, decode followed by encode keeps all bits, including bits that have no getter (reserved byte 2 bit 7) and the MR 2-bit read / 3-bit write difference in G4KLX.

- Use enums for the fields with named values in `YSFDefines.h`:
  - `Fi` (Header, Communications, Terminator, Test)
  - `Dt` (VdMode1, DataFrMode, VdMode2, VoiceFrMode)
  - `Cm` (Group1, Group2, Individual, and raw for 0b10)
  - `Mr` (Direct, NotBusy, Busy, and raw for others)
- Use plain integers for `cs`, `bn`, `bt`, `fn_` (`fn` is a Rust keyword), `ft`, and `dg_id` (0–127).
- Use `bool` for `voip`, `dev` and `sql`.
- Decode follows MMDVMHost: it returns `None` when one of the four Golay (24,12) words is uncorrectable, or when the CRC fails.

### Payload API (shape, not final names)

```rust
pub fn read_header(frame: &Frame) -> Option<HeaderData>;        // dest, source, downlink, uplink
pub fn write_header(frame: &mut Frame, csd1: &[u8; 20], csd2: &[u8; 20]);
pub fn read_vd_mode2_dch(frame: &Frame) -> Option<[u8; 10]>;
pub fn write_vd_mode2_dch(frame: &mut Frame, data: &[u8; 10]);
// same for vd_mode1 (20 bytes) and data FR mode
```

The meaning of a DCH block depends on the DT and the FN:
- VD mode 2: FN 0 = dest, FN 1 = source, FN 2/3 = downlink/uplink.
- VD mode 1: FN 0 = CSD1 (dest + source), FN 1 = downlink + uplink.
- Data FR mode: FN 0 = CSD1, FN 1 = CSD3.

MMDVMHost has no VD-mode writer. It only has `process*Data`, which decodes and re-encodes in place. The Rust write functions are new, and their correctness comes from the encode tail of `process*Data`. A higher-level helper must give this meaning, but it must keep the raw read/write functions available. The gateway uses `write_vd_mode2_dch` on FN=1 frames to show `91/N1ABC`, and `write_header` to build the "TG change" acknowledgement transmission.

### Network packets

The packet types are **extensible**. Other code can add packet types (for example a network's own login packets) without a change to the core enum. The owner chose a generic enum. The alternatives were a closed enum with a raw `Other` variant (two parse steps and two enums in each user) and one trait per packet type (each user must write the dispatch code).

```rust
pub trait Extension<'a>: Sized {
    /// `None` = this datagram is not mine. `Some(Err(_))` = mine, but malformed.
    fn parse(buf: &'a [u8]) -> Option<Result<Self, ParseError>>;
    fn write(&self, out: &mut [u8]) -> Result<usize, WriteError>;
}

pub enum NoExtension {}   // the default: plain YSF, no extension packets

pub enum Packet<'a, E = NoExtension> {
    Poll   { callsign: Callsign },                 // "YSFP", 14 bytes
    Unlink { callsign: Callsign },                 // "YSFU", 14 bytes
    Data   { gateway: Callsign, source: Callsign, dest: Callsign,
             counter: u8, end: bool, frame: Frame },   // "YSFD", 155 bytes; byte 34 = counter << 1 | end, counter 0..=127
    Options{ callsign: Callsign, text: &'a [u8] }, // "YSFO", text max 36 bytes
    Ext(E),
}
```

- `Packet::<E>::parse(&'a [u8]) -> Result<Packet<'a, E>, ParseError>` calls `E::parse` first. If it returns `None`, the standard tags are tried. So an extension can also take over a standard tag if it must.
- The extension gets the whole datagram, not a 4-byte tag, because extension tags can have other lengths (BM `YSFACK`/`YSFNAK` are 6 bytes).
- Parse never panics on bad input. This is a trust boundary: it receives bytes from the network.
- `Packet::write(&self, &mut [u8]) -> Result<usize, WriteError>` writes the bytes into a buffer. It returns an error when the buffer is too small.
- Packets with an unknown tag (for example `YSFI` info, which G4KLX throws away) return `ParseError::UnknownTag`. `YSFS` is not included, because current G4KLX does not define it.

`YSFO` has two forms:
- G4KLX YSFGateway always sends 50 bytes: the 36-byte text is padded with spaces.
- The Brandmeister gateway sends the text with no padding (`group=91`).

It is not known if BM accepts the padded form. So `write` sends the exact text length, and `write_padded` sends the G4KLX 50-byte form.

*My call. Reason: both forms cost a few lines, and the gateway does not depend on an unknown BM behaviour.*

### Brandmeister "YSF Direct" extension

The first extension is `Brandmeister`, in the module `network::brandmeister`, behind the cargo feature `brandmeister` (off by default). The feature is needed because the login hash adds the `sha2` dependency, and plain YSF users do not need it. This extension also shows that the extension mechanism works. The gateway uses `Packet<'a, Brandmeister>`.

No public BM spec is known. The reference is the working Python gateway (`ysfd_protocol.py`, `YSFBMDirect.py`):

| Packet | Direction | Layout (from the Python code) |
|---|---|---|
| `YSFL` login | to BM | `"YSFL"` + callsign (10) = 14 bytes |
| `YSFACK` with salt | from BM | 20 bytes; the salt is bytes 16..20 |
| `YSFACK` | from BM | other lengths: a plain acknowledgement |
| `YSFNAK` | from BM | error / login rejected |
| `YSFK` challenge response | to BM | `"YSFK"` + callsign (10) + `sha256(salt ‖ password)` (32) = 46 bytes |
| `YSFO` `group=<tg>` | to BM | the core `Options` packet with the text `group=<tg>`, no padding |
| `YSFU` logout | to BM | the core `Unlink` packet |
| `YSFP` ping reply | from BM | the core `Poll` packet |

API shape:
- `enum Brandmeister { Login { callsign }, AckSalt { salt: [u8; 4] }, Ack, Nak, Challenge { callsign, hash: [u8; 32] } }` implements `Extension`.
- `Brandmeister::challenge(callsign, salt, password)` computes the hash.
- `brandmeister::set_group(callsign, tg, &mut buf)` writes the `YSFO` `group=` packet.

Parsing uses the tag at the start of the packet. The Python code searches for the tag anywhere in the packet; do not copy that.

Left to the builder: bytes 6..16 of the 20-byte `YSFACK` are not used by the Python code. They are probably the callsign. Check this with a real capture before you give them a field. The `YSFNAK` layout after the tag is also unknown; keep the bytes raw.

### Tests

- **Golden vectors from G4KLX.** A small C++ harness (in `tools/`, not part of the crate build) links the pinned MMDVMHost sources and writes known inputs and outputs (FICH, header, Golay, CRC) as fixtures. For VD-mode fixtures, it calls `processVDMode1Data`/`processVDMode2Data` with `setDownlink`/`setUplink` and `gateway=false` (the FN 1 frames for VD1, the FN 2/3 frames for VD2). The Rust tests compare against these fixtures. This is the only way to prove the anti-goal "same output as G4KLX".
- **Round-trip tests:** encode, then decode, gives the same value. Also flip 1–3 bits in an encoded FICH and check that decode corrects it.
- **Real packets:** add a few captured `YSFD` packets from a YSFGateway session, if the owner has some.
- **Fuzz** `Packet::parse` with `cargo fuzz`. This is optional, but it is good learning.

## Left to the builder

- Exact type and function names, and the module boundaries inside the table above.
- How the C++ harness is built (Makefile, `cc` script). It only needs to run once to make the fixtures.
- CI setup (GitHub Actions: test, clippy, cross-build for the arm targets).
- How far the higher-level DCH helper goes for FN 2 to 7.

## Notes for the gateway project

- The current Python `send_tg_change_tx` sends 154-byte `YSFD` packets with no counter/end byte, and its sync and FICH are zero. The Rust gateway builds the TG-change transmission with the library: a correct sync, FICH, and 155-byte packets.
- In the Python code, `timed_checks` calls `send_tg_change_tx(..., default_dgid, ...)` with the DG-ID and not the TG. The Rust gateway uses the TG.
