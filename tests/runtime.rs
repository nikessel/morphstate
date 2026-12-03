//! Run-time checks of every feature, in this crate's edition 2024. The same machines and checks
//! run in the `no_std` crates of editions 2021 and 2024 under `tests/crates`.

#[path = "shared/machines.rs"]
#[allow(missing_docs)]
pub mod machines;

#[path = "shared/checks.rs"]
mod checks;
