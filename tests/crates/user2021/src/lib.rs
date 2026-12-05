//! A `no_std` crate of edition 2021 that uses every feature of morphstate, and checks at run time
//! that each works.
#![no_std]
#![forbid(unsafe_code)]

#[cfg(test)]
extern crate std;

/// The typestate types, shared with the other test crates.
#[path = "../../../shared/machines.rs"]
#[cfg_attr(
    dylint_lib = "dev_lints",
    expect(
        public_newtype_field,
        reason = "the state structs stand in for a user's plain data, where every value of a field's type is a valid state"
    )
)]
pub mod machines;

#[cfg(test)]
#[path = "../../../shared/checks.rs"]
mod checks;
