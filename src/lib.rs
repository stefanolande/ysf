//! no_std port of G4KLX's YSF (Yaesu System Fusion) code.
#![no_std]

#[cfg(feature = "std")]
extern crate std;

mod bits;
pub mod convolution;
pub mod crc;
pub mod golay;
