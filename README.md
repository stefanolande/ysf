# ysf

`no_std` Rust port of G4KLX's YSF (Yaesu System Fusion) protocol code.

License: GPL-2.0-or-later (derived from G4KLX code).

## Reference code (pinned)

- MMDVMHost `348d65ac138162287d5987a1c2d2d09be1cb081b`
- YSFClients: commit hash to be pinned (not needed by the fixtures; reference for the network code).

## Features

- `std`: enables `std` support (the crate is `no_std` by default).
- `brandmeister`: BrandMeister helpers; pulls in `sha2`.

## Regenerating the golden fixtures

The tests in `tests/` compare against vectors made by the original C++ code.
`curl`, `make` and a C++17 compiler are needed:

    make -C tools/golden clean fixtures

This downloads the pinned MMDVMHost sources into `tools/golden/src/` (not committed)
and rewrites `tests/fixtures/*.txt`. The output is deterministic.
