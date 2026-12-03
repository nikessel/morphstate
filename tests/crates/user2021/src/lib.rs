//! A `no_std` crate of edition 2021 that uses every feature of morphstate, and checks at run time
//! that each works.
#![no_std]
#![forbid(unsafe_code)]

#[cfg(test)]
extern crate std;

/// The typestate types, shared with the other test crates.
#[path = "../../../shared/machines.rs"]
pub mod machines;

#[cfg(test)]
#[path = "../../../shared/checks.rs"]
mod checks;
