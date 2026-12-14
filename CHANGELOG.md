# Changelog

All notable changes to morphstate are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/): while the version is 0.x, a minor version may break
the API.

## [Unreleased]

## [0.1.0] - 2026-12-14

The first release.

### Added

- `#[typestate]` makes a struct a typestate type: its state parameters, data fields, marker
  fields and plain fields, and sealed state lists such as `S: Stage in [Cart, Placed]`.
- `#[transitions]` and `#[transition(Old => New)]` generate the transitions of an impl: the body
  returns the data of the new state, and every other field moves over.
- Fallible transitions: `Result<_, E>`, `Result<_, (Self, E)>` that hands the value back,
  `Result<_, _>` with an error state (`else Lost`), and `Option<_>`.
- Async transitions, transitions that change several state parameters at once, and transitions
  from every state through an impl generic over the state.
- The generated code needs only `core` and holds no `unsafe` that its input does not. Supports
  crates of edition 2021 and 2024, from Rust 1.85.

[Unreleased]: https://github.com/nikessel/morphstate/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/nikessel/morphstate/releases/tag/v0.1.0
