# `ysf` Rust library Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a `no_std` Rust crate `ysf` that encodes and decodes the YSF air-interface frame and the YSF network packets bit-exactly like G4KLX, with an extensible packet enum and a Brandmeister extension.

**Architecture:** A single library crate in a new repository. Low-level codecs (CRC, Golay, convolution) are ported from pinned MMDVMHost sources. FICH and payload sit on top of them. A generic `Packet<'a, E: Extension>` enum handles the network layer. Correctness is proven by golden-vector fixtures that a C++ harness generates from the pinned G4KLX code.

**Tech Stack:** Rust (edition 2024, stable), `#![no_std]`, no `alloc`. Optional dependency: `sha2` (feature `brandmeister`). Test harness: C++17 + `make`, used only to generate fixtures.

**Spec:** `docs/superpowers/specs/2026-12-03-ysf-rust-library-design.md` (copied into the new repository in Task 1).

## Global Constraints

- License: `GPL-2.0-or-later`. Each ported file keeps the G4KLX copyright notice and adds "Rust port (C) 2026 Stefano Lande".
- References, pinned: `g4klx/MMDVMHost` @ `348d65ac138162287d5987a1c2d2d09be1cb081b` (air interface); `g4klx/YSFClients` @ `b709e418f21000ebbad0b9599ff0158a7b216137` (`YSFGateway/YSFNetwork.cpp`, network packets). MMDVMHost wins when the two differ.
- `#![no_std]`, no `alloc` in the library. Feature `std` adds only `impl std::error::Error`. Feature `brandmeister` adds the `sha2` dependency (`default-features = false`).
- No other dependencies. No `bitvec`, no `nom`.
- Library code never panics on input from outside (network bytes, frames). No `unwrap`, no unchecked indexing on such input.
- Builds for `arm-unknown-linux-musleabihf` and `armv7-unknown-linux-musleabihf`.
- Each public item has a doc comment. `cargo clippy --all-features -- -D warnings` is clean.

## Review Focus

1. **Short or truncated datagrams** (0 bytes, only the 4-byte tag, `YSFD` with 154 bytes like the Python gateway sends): `parse` returns `Err(ParseError::TooShort)`, no panic. → tests in Task 9.
2. **Callsigns that are not clean ASCII** (lowercase, more than 10 chars, non-ASCII bytes from the network): `Callsign::from_str` rejects >10 chars and non-ASCII. Parse from bytes keeps the raw bytes and does not fail. → tests in Task 5.
3. **FICH with too many bit errors**: decode returns `None`, never a wrong FICH with a valid-looking DG-ID. → test in Task 6.
4. **Output buffer too small for `write`**: returns `Err(WriteError::BufferTooSmall)`, writes nothing past the end. → tests in Task 9.
5. **`YSFO` text longer than 36 bytes**: `parse` and `write_padded` reject it with an error; `write` also rejects it. → tests in Task 9.

---

## File Structure

New repository `~/personal-projects/ysf`:

```
Cargo.toml
LICENSE                      GPL-2.0 text
README.md                    purpose, pinned G4KLX commits, features
.github/workflows/ci.yml
docs/superpowers/specs/2026-12-03-ysf-rust-library-design.md
docs/superpowers/plans/2026-12-03-ysf-rust-library.md
src/lib.rs                   module list, re-exports, consts from YSFDefines.h
src/bits.rs                  read_bit / write_bit (MSB-first, like READ_BIT1/WRITE_BIT1)
src/crc.rs
src/golay.rs
src/convolution.rs
src/callsign.rs
src/frame.rs
src/fich.rs
src/payload.rs               FR-mode DT1/DT2 codec, header, VD1/VD2 DCH
src/network/mod.rs           Extension, Packet, NoExtension, errors
src/network/brandmeister.rs
tests/common/mod.rs          fixture loader
tests/fixtures/*.txt         generated, committed
tests/*.rs                   one file per module
tools/golden/Makefile        fetches pinned sources, builds and runs the harness
tools/golden/golden.cpp
tools/golden/stubs/          Log.h / Log.cpp stubs if needed
```

**Fixture format** (all files in `tests/fixtures/`): one case per line, `<input_hex> <output_hex>`, lowercase hex with no separators. Lines that start with `#` are comments.

---

### Task 1: Repository, harness and golden fixtures

**Files:**
- Create: `Cargo.toml`, `LICENSE`, `README.md`, `src/lib.rs` (empty modules), `.gitignore` (`/target`, `tools/golden/src/`, `tools/golden/golden`)
- Create: `tools/golden/Makefile`, `tools/golden/golden.cpp`
- Create: `tests/fixtures/*.txt` (output of the harness), `tests/common/mod.rs`
- Copy: the spec and this plan into `docs/superpowers/`

**Interfaces:**
- Produces: `tests/common/mod.rs`: `pub fn cases(name: &str) -> Vec<(Vec<u8>, Vec<u8>)>`. It reads `tests/fixtures/{name}.txt`.
- Produces: these fixture files (inputs come from a xorshift32 PRNG with seed `0x59534621`, so the output is deterministic):

| File | Input | Output | Cases |
|---|---|---|---|
| `crc16.txt` | N bytes (N in 3..=40), last 2 = 0 | the same bytes after `CCRC::addCCITT162(buf, N)` | 200 |
| `golay24128_encode.txt` | 12-bit value, 2 bytes BE | `encode24128`, 3 bytes BE | all 4096 |
| `golay24128_decode.txt` | 24-bit codeword with 0–4 random bit flips, 3 bytes BE | 1 byte valid (0/1) + 2 bytes BE value, from `decode24128(unsigned int, unsigned int&)` | 1000 |
| `golay23127_decode.txt` | 23-bit codeword with 0–3 bit flips, 3 bytes BE | 2 bytes BE, from `decode23127` | 1000 |
| `conv_encode_100.txt` | 13 bytes | 25 bytes, `encode(in, out, 100)` | 100 |
| `conv_encode_180.txt` | 23 bytes | 45 bytes, `encode(in, out, 180)` | 100 |
| `conv_decode_96.txt` | 25 bytes (an encoded block with 0–6 bit flips; feed bit pairs 0..200 in order) | 13 bytes, `chainback(out, 96)` | 200 |
| `conv_decode_176.txt` | 45 bytes (same, 360 bits) | 23 bytes, `chainback(out, 176)` | 200 |
| `fich_encode.txt` | 4 FICH bytes | the 25 bytes `CYSFFICH::encode` writes after the sync | 300 |
| `fich_decode.txt` | 25 FICH bytes with 0–12 bit flips | `00` if `decode` is false, else `01` + the 4 FICH bytes | 500 |
| `header_write.txt` | csd1 (20) + csd2 (20) | the 120-byte frame after `writeHeader` on a frame that is zero except the sync | 100 |
| `vd1_dch_write.txt` | 20 bytes DT | the 120-byte frame (see below) | 100 |
| `vd2_dch_write.txt` | 10 bytes DT | the 120-byte frame (see below) | 100 |

MMDVMHost has no VD-mode writer, so `golden.cpp` contains `writeVD1(data, dt20)` and `writeVD2(data, dt10)`. These are verbatim copies of the encode tail of `processVDMode1Data` / `processVDMode2Data` (from "`for (i < 20) output[i] ^= WHITENING_DATA[i]`" / "`i < 10`" to the final `memcpy` loop). The harness then calls `processVDMode1Data(frame, 1, true)` / `processVDMode2Data(frame, 1, true)` on the result and aborts if it returns false. This proves that the copied tail is what MMDVMHost decodes.

- [ ] **Step 1: Create the crate**

`cargo new --lib ysf` in `~/personal-projects/`. In `Cargo.toml`: `edition = "2024"`, `license = "GPL-2.0-or-later"`, `rust-version` = the current stable, `[features] std = []`, `brandmeister = ["dep:sha2"]`, `sha2 = { version = "0.10", default-features = false, optional = true }`. Put `#![no_std]` and `#![cfg_attr(feature = "std", ...)]` handling in `src/lib.rs` (`#[cfg(feature = "std")] extern crate std;`).

- [ ] **Step 2: Write the harness Makefile**

The `fetch` target downloads the MMDVMHost files at the pinned commit into `tools/golden/src/` with `curl https://raw.githubusercontent.com/g4klx/MMDVMHost/<sha>/<file>`: `CRC.{h,cpp}`, `Golay24128.{h,cpp}`, `YSFConvolution.{h,cpp}`, `YSFFICH.{h,cpp}`, `YSFPayload.{h,cpp}`, `YSFDefines.h`, `AMBEFEC.{h,cpp}`, `Hamming.{h,cpp}`, `Utils.{h,cpp}`, `Defines.h`, and any further headers the build needs. Stub `Log.h` with no-op `LogMessage`/`LogDebug` macros in `tools/golden/stubs/` when the real one pulls in too much. Compile with `-std=c++17 -DUSE_YSF -I stubs -I src`. The `fixtures` target runs `./golden ../../tests/fixtures`.

- [ ] **Step 3: Write `golden.cpp`**

It writes every file in the table above. The bit flips use the same PRNG. Run `make -C tools/golden fixtures`.
Expected: 13 files in `tests/fixtures/`, line counts as in the table (plus comment lines).

- [ ] **Step 4: Write `tests/common/mod.rs` and a smoke test**

```rust
// tests/fixtures_load.rs
mod common;
#[test]
fn fixtures_load() {
    assert_eq!(common::cases("golay24128_encode").len(), 4096);
    assert_eq!(common::cases("golay24128_encode")[1].1.len(), 3);
}
```

Run: `cargo test --test fixtures_load` → PASS.

- [ ] **Step 5: Write the README and commit**

The README contains: purpose, license, the two pinned commits, how to regenerate the fixtures, and the features. Then `git init`, commit everything (fixtures included, `tools/golden/src/` excluded). Create the GitHub repository `stefanolande/ysf` only when the owner asks.

---

### Task 2: CRC-CCITT16

**Files:** Create `src/crc.rs`, `tests/crc.rs`

**Interfaces:**
- Produces: `pub fn add_ccitt16(buf: &mut [u8])` (writes the CRC into the last 2 bytes; no-op if `buf.len() < 3`); `pub fn check_ccitt16(buf: &[u8]) -> bool` (false if `buf.len() < 3`).

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn add_matches_g4klx() {
    for (input, expected) in common::cases("crc16") {
        let mut b = input.clone(); ysf::crc::add_ccitt16(&mut b); assert_eq!(b, expected);
    }
}
#[test] fn check_accepts_g4klx_and_rejects_flip() {
    for (_, out) in common::cases("crc16") {
        assert!(ysf::crc::check_ccitt16(&out));
        let mut bad = out.clone(); bad[0] ^= 0x01; assert!(!ysf::crc::check_ccitt16(&bad));
    }
}
#[test] fn short_buffers_do_not_panic() { ysf::crc::add_ccitt16(&mut [0u8; 2]); assert!(!ysf::crc::check_ccitt16(&[0u8; 2])); }
```

- [ ] **Step 2:** `cargo test --test crc` → FAIL (module missing).
- [ ] **Step 3: Implement** by porting `CCRC::addCCITT162`/`checkCCITT162` and `CCITT16_TABLE2` from `CRC.cpp`. The C++ code uses a union, which assumes little endian: `crc8[0]` is the low byte. Write it with explicit shifts so the result does not depend on the target's byte order.
- [ ] **Step 4:** `cargo test --test crc` → PASS.
- [ ] **Step 5: Commit** `feat: CRC-CCITT16`.

---

### Task 3: Golay (23,12) and (24,12)

**Files:** Create `src/golay.rs`, `tests/golay.rs`

**Interfaces:**
- Produces: `pub fn encode23127(data: u16) -> u32`, `pub fn encode24128(data: u16) -> u32`, `pub fn decode23127(code: u32) -> u16`, `pub fn decode24128(code: u32) -> Option<u16>` (`None` = uncorrectable, like the C++ `bool`), `pub fn decode24128_bytes(b: &[u8; 3]) -> Option<u16>` (BE).

- [ ] **Step 1: Write the failing tests** `encode24128_matches` (all 4096), `decode24128_matches` (`None` when the fixture valid byte is 0, else `Some(value)`), `decode23127_matches`, and `round_trip_all_4096` (`decode24128(encode24128(v)) == Some(v)`).
- [ ] **Step 2:** `cargo test --test golay` → FAIL.
- [ ] **Step 3: Implement** by porting `Golay24128.cpp` (the `ENCODING_TABLE_23127`, `ENCODING_TABLE_24128`, `DECODING_TABLE_23127` tables as `static` arrays, and `get_syndrome_23127`). Keep the tables in `golay.rs`.
- [ ] **Step 4:** `cargo test --test golay` → PASS.
- [ ] **Step 5: Commit** `feat: Golay 23/12 and 24/12`.

---

### Task 4: Convolutional encoder and Viterbi decoder

**Files:** Create `src/bits.rs`, `src/convolution.rs`, `tests/convolution.rs`

**Interfaces:**
- Produces (`bits.rs`, `pub(crate)`): `fn read_bit(buf: &[u8], i: usize) -> bool`, `fn write_bit(buf: &mut [u8], i: usize, v: bool)` (bit 0 = MSB of byte 0).
- Produces: `pub fn encode(input: &[u8], out: &mut [u8], n_bits: usize)` (panics only on a caller bug: `input`/`out` too short for `n_bits`, documented). `pub struct Viterbi` with `pub fn new() -> Self`, `pub fn decode(&mut self, s0: u8, s1: u8)`, `pub fn chainback(&self, out: &mut [u8], n_bits: usize) -> u32` (returns the minimum metric, like C++). `Viterbi` holds fixed arrays: 16 states, and a decision array with room for 180 steps (`[u64; 180]`).

- [ ] **Step 1: Write the failing tests** `encode_100_matches`, `encode_180_matches`, `decode_96_matches`, `decode_176_matches`. A decode test feeds the fixture input as bit pairs (`read_bit(in, 2*i)`, `read_bit(in, 2*i+1)`) for 100 or 180 steps, then compares `chainback`'s output to the fixture.
- [ ] **Step 2:** `cargo test --test convolution` → FAIL.
- [ ] **Step 3: Implement** by porting `YSFConvolution.cpp` (`BRANCH_TABLE1/2`, K = 5, `NUM_OF_STATES` = 16). Keep the 16-bit metric arithmetic and its wrap behaviour the same as the C++ `uint16_t`.
- [ ] **Step 4:** `cargo test --test convolution` → PASS.
- [ ] **Step 5: Commit** `feat: YSF convolution and Viterbi`.

---

### Task 5: Callsign and Frame

**Files:** Create `src/callsign.rs`, `src/frame.rs`, `tests/callsign_frame.rs`; modify `src/lib.rs` (constants)

**Interfaces:**
- Produces (`lib.rs`): `pub const FRAME_LEN: usize = 120; SYNC: [u8; 5] = [0xD4, 0x71, 0xC9, 0x63, 0x4D]; SYNC_LEN: usize = 5; FICH_LEN: usize = 25; CALLSIGN_LEN: usize = 10;`
- Produces: `#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub struct Callsign(pub [u8; 10])`. `Callsign::new(s: &str) -> Result<Callsign, CallsignError>` pads with spaces (0x20) and rejects >10 bytes or non-ASCII. `Callsign::from_bytes(b: [u8; 10]) -> Callsign` accepts any bytes. `Callsign::as_bytes(&self) -> &[u8; 10]`. `Callsign::trimmed(&self) -> &[u8]` (without the trailing spaces). `impl Display` prints ASCII and `?` for other bytes.
- Produces: `#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub struct Frame(pub [u8; 120])`. `Frame::new() -> Frame` (sync set, the rest zero). `has_sync(&self) -> bool`. `fich_bytes(&self) -> &[u8; 25]`, `fich_bytes_mut(&mut self) -> &mut [u8; 25]` (bytes 5..30). `payload(&self) -> &[u8; 90]`, `payload_mut` (bytes 30..120).

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn callsign_pads() { assert_eq!(Callsign::new("N1ABC").unwrap().0, *b"N1ABC     "); }
#[test] fn callsign_rejects_long() { assert!(Callsign::new("ABCDEFGHIJK").is_err()); }
#[test] fn callsign_rejects_non_ascii() { assert!(Callsign::new("NÖ1").is_err()); }
#[test] fn callsign_from_raw_bytes_never_fails() { let c = Callsign::from_bytes([0xFF; 10]); assert_eq!(c.trimmed().len(), 10); }
#[test] fn frame_new_has_sync() { let f = Frame::new(); assert!(f.has_sync()); assert_eq!(f.0[5..], [0u8; 115]); }
```

- [ ] **Step 2:** FAIL. **Step 3:** implement. **Step 4:** PASS.
- [ ] **Step 5: Commit** `feat: Callsign and Frame`.

---

### Task 6: FICH

**Files:** Create `src/fich.rs`, `tests/fich.rs`

**Interfaces:**
- Consumes: `golay::{encode24128, decode24128_bytes}`, `convolution::{encode, Viterbi}`, `crc`, `bits`, `Frame`.
- Produces: `#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)] pub struct Fich { raw: [u8; 4] }`.
  - `Fich::from_raw([u8; 4]) -> Fich`, `raw(&self) -> [u8; 4]`.
  - `Fich::decode(bytes: &[u8; 25]) -> Option<Fich>`. It returns `None` if any Golay word is uncorrectable or the CRC fails (MMDVMHost `CYSFFICH::decode`).
  - `encode(&self) -> [u8; 25]` (CRC over the 4 bytes + 2 CRC bytes, Golay, convolution, interleave, like `CYSFFICH::encode`).
  - `Frame::fich(&self) -> Option<Fich>` and `Frame::set_fich(&mut self, &Fich)` as convenience methods.
  - Enums: `Fi { Header=0, Communications=1, Terminator=2, Test=3 }`, `Dt { VdMode1=0, DataFrMode=1, VdMode2=2, VoiceFrMode=3 }`, `Cm { Group1, Group2, Individual, Reserved }` (0, 1, 3, 2), `Mr { Direct, NotBusy, Busy, Other(u8) }`.
  - Getters and setters, with the masks of `YSFFICH.cpp` and the Python `ysffich.py` for `cs`/`sql`: `fi`/`set_fi`, `cs`/`set_cs` (byte 0 bits 5..4), `cm`/`set_cm`, `bn`/`set_bn`, `bt`/`set_bt`, `fn_`/`set_fn`, `ft`/`set_ft`, `dt`/`set_dt`, `mr`/`set_mr` (read 2 bits `>>3 & 0x03`, write 3 bits mask `0x38`, as in G4KLX), `voip`/`set_voip`, `dev`/`set_dev`, `sql`/`set_sql` (byte 3 bit 7), `dg_id`/`set_dg_id` (byte 3 bits 6..0; the setter keeps bit 7). The setters mask the value to the field width and never touch other bits.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn encode_matches() { for (i, o) in cases("fich_encode") { assert_eq!(Fich::from_raw(i.try_into().unwrap()).encode().to_vec(), o); } }
#[test] fn decode_matches() { for (i, o) in cases("fich_decode") {
    let got = Fich::decode(&i.try_into().unwrap());
    if o[0] == 0 { assert!(got.is_none()) } else { assert_eq!(got.unwrap().raw().to_vec(), o[1..]) } } }
#[test] fn heavy_corruption_is_rejected() { // Review Focus 3
    let mut b = Fich::from_raw([0x41, 0x2A, 0x02, 0x5B]).encode(); for x in b.iter_mut().take(8) { *x ^= 0xFF; }
    assert!(Fich::decode(&b).is_none()); }
#[test] fn setters_touch_only_their_bits() {
    let mut f = Fich::from_raw([0xFF; 4]); f.set_dg_id(0); assert_eq!(f.raw(), [0xFF, 0xFF, 0xFF, 0x80]);
    let mut f = Fich::from_raw([0; 4]); f.set_fn(7); assert_eq!(f.raw(), [0, 0x38, 0, 0]); }
#[test] fn getters_on_known_value() { let f = Fich::from_raw([0x41, 0x2A, 0x02, 0x5B]);
    assert_eq!(f.fi(), Fi::Communications); assert_eq!(f.fn_(), 5); assert_eq!(f.dt(), Dt::VdMode2); assert_eq!(f.dg_id(), 0x5B); }
```

- [ ] **Step 2:** FAIL. **Step 3:** implement (port of `YSFFICH.cpp`, `INTERLEAVE_TABLE` for 100 bit pairs). **Step 4:** PASS.
- [ ] **Step 5: Commit** `feat: FICH encode/decode`.

---

### Task 7: FR-mode DT codec and header

**Files:** Create `src/payload.rs`, `tests/payload_fr.rs`

**Interfaces:**
- Consumes: `convolution`, `crc`, `bits`, `Frame`, `Callsign`.
- Produces:
  - `pub fn write_fr_dt1(frame: &mut Frame, dt: &[u8; 20])`, `pub fn write_fr_dt2(frame: &mut Frame, dt: &[u8; 20])` (port of `writeDataFRModeData1/2`: whitening, CRC over 22 bytes, 180-bit convolution, `INTERLEAVE_TABLE_9_20`, 5 × 9 bytes at offset 30 with stride 18; DT2 starts at offset 39).
  - `pub fn read_fr_dt1(frame: &Frame) -> Option<[u8; 20]>`, `pub fn read_fr_dt2(frame: &Frame) -> Option<[u8; 20]>` (the inverse; `None` on CRC failure).
  - `pub fn write_header(frame: &mut Frame, csd1: &[u8; 20], csd2: &[u8; 20])` = `write_fr_dt1` + `write_fr_dt2`.
  - `pub struct HeaderData { pub dest: Callsign, pub source: Callsign, pub downlink: Callsign, pub uplink: Callsign }` and `pub fn read_header(frame: &Frame) -> Option<HeaderData>` (CSD1 = dest + source, CSD2 = downlink + uplink; `None` if CSD1 fails; downlink/uplink are spaces if CSD2 fails, as G4KLX ignores a bad CSD2).
  - The constants `WHITENING_DATA: [u8; 20]`, `INTERLEAVE_TABLE_9_20`, `INTERLEAVE_TABLE_5_20` are `pub(crate)` in `payload.rs`.

- [ ] **Step 1: Write the failing tests** `header_write_matches` (fixture `header_write`: `Frame::new()`, `write_header(&mut f, in[..20], in[20..])`, compare all 120 bytes), `header_read_round_trip` (`read_header` of each fixture output gives back the input callsigns), `header_read_corrects_one_flip_per_block` (flip 1 bit in each of the 5 DT1 blocks → same result), `header_read_rejects_garbage` (`Frame([0xA5; 120])` → `None`).
- [ ] **Step 2:** FAIL. **Step 3:** implement. **Step 4:** PASS.
- [ ] **Step 5: Commit** `feat: FR-mode DT codec and header`.

---

### Task 8: VD mode 1 and VD mode 2 DCH

**Files:** Modify `src/payload.rs`; create `tests/payload_vd.rs`

**Interfaces:**
- Produces:
  - `pub fn write_vd1_dch(frame: &mut Frame, dt: &[u8; 20])`, `pub fn read_vd1_dch(frame: &Frame) -> Option<[u8; 20]>` (port of the encode/decode parts of `processVDMode1Data`: 180 bits, `INTERLEAVE_TABLE_9_20`, 5 × 9 bytes, stride 18).
  - `pub fn write_vd2_dch(frame: &mut Frame, dt: &[u8; 10])`, `pub fn read_vd2_dch(frame: &Frame) -> Option<[u8; 10]>` (from `processVDMode2Data`: whitening of 10 bytes, CRC over 12, 100 bits, `INTERLEAVE_TABLE_5_20`, 5 × 5 bytes, stride 18).
  - The FN meaning helper: `pub enum DchContent { Dest, Source, Downlink, Uplink, Csd1, DownlinkUplink, Other }` and `pub fn dch_content(dt: Dt, fn_: u8) -> DchContent`. VD2: 0 Dest, 1 Source, 2 Downlink, 3 Uplink. VD1: 0 Csd1, 1 DownlinkUplink. Everything else: Other. (Data FR mode's FN 1 = CSD3 is also `Other`, because no task needs it.)

- [ ] **Step 1: Write the failing tests** `vd1_write_matches`, `vd2_write_matches` (fixtures, from `Frame::new()`), `vd1_read_round_trip`, `vd2_read_round_trip`, `vd2_write_keeps_voice_bits` (fill a frame with 0x5A, `write_vd2_dch`, check that bytes 35..48 of each 18-byte group are unchanged), and `dch_content_table` (each mapping above).
- [ ] **Step 2:** FAIL. **Step 3:** implement. **Step 4:** PASS.
- [ ] **Step 5: Commit** `feat: VD mode 1/2 DCH`.

---

### Task 9: Network packets with extensions

**Files:** Create `src/network/mod.rs`, `tests/network.rs`

**Interfaces:**
- Consumes: `Callsign`, `Frame`.
- Produces:

```rust
pub enum ParseError { TooShort, UnknownTag, BadLength, TextTooLong }
pub enum WriteError { BufferTooSmall, TextTooLong }
pub trait Extension<'a>: Sized {
    fn parse(buf: &'a [u8]) -> Option<Result<Self, ParseError>>;
    fn write(&self, out: &mut [u8]) -> Result<usize, WriteError>;
}
pub enum NoExtension {}                 // impl Extension: parse → None, write → unreachable (empty match)
pub enum Packet<'a, E = NoExtension> { Poll { callsign: Callsign }, Unlink { callsign: Callsign },
    Data { gateway: Callsign, source: Callsign, dest: Callsign, counter: u8, end: bool, frame: Frame },
    Options { callsign: Callsign, text: &'a [u8] }, Ext(E) }
impl<'a, E: Extension<'a>> Packet<'a, E> {
    pub fn parse(buf: &'a [u8]) -> Result<Self, ParseError>;
    pub fn write(&self, out: &mut [u8]) -> Result<usize, WriteError>;
    pub fn write_padded(&self, out: &mut [u8]) -> Result<usize, WriteError>; // Options → 50 bytes; others = write
}
pub const POLL_LEN: usize = 14; UNLINK_LEN: usize = 14; DATA_LEN: usize = 155; OPTIONS_PADDED_LEN: usize = 50; OPTIONS_TEXT_MAX: usize = 36;
```

Layouts: `YSFP`/`YSFU` = tag + callsign. `YSFD` = tag, gateway 4..14, source 14..24, dest 24..34, byte 34 = `counter << 1 | end` (`counter` is masked to 7 bits on write), frame 35..155. `YSFO` = tag + callsign + text (exact length) or text padded with spaces to 36 bytes. Parse rules: a buffer shorter than 4 bytes → `TooShort`; the extension is asked first; a known tag with the wrong length → `TooShort` (shorter) or `BadLength` (longer, except `YSFO` up to 50); `YSFO` text > 36 → `TextTooLong`; any other tag → `UnknownTag`. When parsing a padded `YSFO`, keep the spaces in `text` (the caller can trim them).

- [ ] **Step 1: Write the failing tests**

```rust
type P<'a> = Packet<'a>;
#[test] fn poll_round_trip() { let p = P::Poll { callsign: Callsign::new("N1ABC").unwrap() };
    let mut b = [0u8; 64]; let n = p.write(&mut b).unwrap(); assert_eq!(&b[..n], b"YSFPN1ABC     "); assert!(matches!(P::parse(&b[..n]), Ok(P::Poll { .. }))); }
#[test] fn data_counter_and_end() { /* counter 0x45, end true → byte 34 == 0x8B; parse gives back 0x45, true; a full 155-byte round trip */ }
#[test] fn data_counter_masked() { /* counter 0xFF → byte 34 == 0xFE | end */ }
#[test] fn options_exact_and_padded() { /* text b"group=91": write → 22 bytes; write_padded → 50 bytes, bytes 22..50 == b' ' */ }
#[test] fn short_inputs_never_panic() {
    for tag in [b"YSFP", b"YSFU", b"YSFD", b"YSFO", b"XXXX"] {
        let mut b = [0u8; 160]; b[..4].copy_from_slice(tag);
        for n in 0..160 { let _ = P::parse(&b[..n]); } }
    assert_eq!(P::parse(b"YS").err(), Some(ParseError::TooShort)); }
#[test] fn ysfd_154_bytes_is_too_short() { let mut b = [0u8; 154]; b[..4].copy_from_slice(b"YSFD"); assert_eq!(P::parse(&b).err(), Some(ParseError::TooShort)); }  // Review Focus 1
#[test] fn write_small_buffer() { let mut b = [0u8; 13]; assert_eq!(P::Poll { callsign: Callsign::new("A").unwrap() }.write(&mut b), Err(WriteError::BufferTooSmall)); } // Review Focus 4
#[test] fn options_text_too_long() { /* 37-byte text: write, write_padded → TextTooLong; a 51+ byte YSFO datagram → parse BadLength */ } // Review Focus 5
#[test] fn unknown_tag() { assert_eq!(P::parse(b"YSFIxxxxxxxxxx").err(), Some(ParseError::UnknownTag)); }
#[test] fn extension_is_asked_first() { /* a test-only extension that claims "YSFP" → Packet::<TestExt>::parse(b"YSFPN1ABC     ") gives Ext(..) */ }
```

- [ ] **Step 2:** FAIL. **Step 3:** implement. Derive `Debug, Clone, Copy, PartialEq, Eq` for `ParseError`/`WriteError`, and `Debug, Clone, PartialEq` for `Packet` where `E` allows it; add `impl Display` and, under `std`, `impl std::error::Error`. **Step 4:** PASS.
- [ ] **Step 5: Commit** `feat: extensible YSF network packets`.

---

### Task 10: Brandmeister extension

**Files:** Create `src/network/brandmeister.rs`, `tests/brandmeister.rs` (`#![cfg(feature = "brandmeister")]`)

**Interfaces:**
- Consumes: `Extension`, `Packet`, `Callsign`, `ParseError`, `WriteError`.
- Produces:

```rust
pub enum Brandmeister<'a> { Login { callsign: Callsign }, AckSalt { salt: [u8; 4] }, Ack, Nak { rest: &'a [u8] },
                            Challenge { callsign: Callsign, hash: [u8; 32] } }
impl<'a> Extension<'a> for Brandmeister<'a> { ... }
impl Brandmeister<'_> { pub fn challenge(callsign: Callsign, salt: &[u8; 4], password: &[u8]) -> Self; } // hash = sha256(salt ‖ password)
pub fn set_group(callsign: Callsign, tg: u32, out: &mut [u8]) -> Result<usize, WriteError>; // YSFO + callsign + "group=<tg>", no padding, no alloc
pub type BmPacket<'a> = Packet<'a, Brandmeister<'a>>;
```

Parse rules: the tag is at offset 0. `YSFACK` with length 20 → `AckSalt` (salt = bytes 16..20). `YSFACK` with any other length → `Ack`. `YSFNAK` → `Nak` (bytes after the tag, raw). `YSFL` (14) → `Login`. `YSFK` (46) → `Challenge`. Anything else → `None`, so the core tags are parsed by `Packet`. Check `YSFACK`/`YSFNAK` (6 bytes) before 4-byte tags.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn ack_with_salt() { let mut b = [0u8; 20]; b[..6].copy_from_slice(b"YSFACK"); b[16..].copy_from_slice(&[1,2,3,4]);
    assert!(matches!(BmPacket::parse(&b), Ok(Packet::Ext(Brandmeister::AckSalt { salt: [1,2,3,4] })))); }
#[test] fn plain_ack_and_nak() { /* b"YSFACKN1ABC     " → Ack; b"YSFNAKxyz" → Nak { rest: b"xyz" } */ }
#[test] fn challenge_bytes() { let c = Brandmeister::challenge(Callsign::new("N1ABC").unwrap(), &[0xDE,0xAD,0xBE,0xEF], b"secret");
    let mut b = [0u8; 64]; let n = Packet::Ext(c).write(&mut b).unwrap(); assert_eq!(n, 46); assert_eq!(&b[..14], b"YSFKN1ABC     ");
    /* bytes 14..46 == sha256(DEADBEEF ‖ "secret"); compute the expected value once with Python hashlib and put the hex in the test */ }
#[test] fn login_bytes() { /* "YSFL" + callsign, 14 bytes, round trip */ }
#[test] fn set_group_bytes() { let mut b = [0u8; 64]; let n = set_group(Callsign::new("N1ABC").unwrap(), 2231, &mut b).unwrap();
    assert_eq!(&b[..n], b"YSFON1ABC     group=2231"); }
#[test] fn core_packets_still_parse() { assert!(matches!(BmPacket::parse(b"YSFPBM        "), Ok(Packet::Poll { .. }))); }
#[test] fn tag_must_be_at_start() { assert!(BmPacket::parse(b"xxYSFACKxxxxxxxxxxxx").is_err()); } // the Python code finds tags anywhere
```

- [ ] **Step 2:** `cargo test --features brandmeister --test brandmeister` → FAIL.
- [ ] **Step 3:** implement. Write the decimal TG into the buffer without `alloc` (a small itoa into a `[u8; 10]`).
- [ ] **Step 4:** PASS.
- [ ] **Step 5: Commit** `feat: Brandmeister YSF Direct extension`.

---

### Task 11: CI and cross-build

**Files:** Create `.github/workflows/ci.yml`; modify `README.md`

- [ ] **Step 1: Write the workflow.** Jobs: `cargo fmt --check`; `cargo clippy --all-features -- -D warnings`; `cargo test` and `cargo test --all-features`; `cargo build --no-default-features --target thumbv7em-none-eabihf` (proves `no_std` without `alloc`); `cargo build --all-features --target arm-unknown-linux-musleabihf` and `armv7-unknown-linux-musleabihf` with `cross` or `cargo-zigbuild`.
- [ ] **Step 2: Run the same commands locally.** Expected: all pass. Install the targets with `rustup target add` first.
- [ ] **Step 3: Add the README sections** "Features" (`std`, `brandmeister`) and "Example" (parse a `YSFD`, read the DG-ID from the FICH, rewrite the VD2 source DCH; this example also goes in `src/lib.rs` as a doctest).
- [ ] **Step 4:** `cargo test --doc --all-features` → PASS.
- [ ] **Step 5: Commit** `ci: tests, clippy, no_std and arm builds`.
