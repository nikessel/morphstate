# CRATE: The crate

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

How morphstate is built and shipped: its crates, its dependencies, the Rust versions and platforms it supports, and how its behaviour is checked.

- **Risk:** low
- **Autonomy:** default autonomous, ceiling autonomous
- **Deferred:** build until when event `code-pr` fires: The code comes in its own pull request on top of this spec, so that the spec is reviewed first.
- **Deferred:** review until when event `first-release` fires: The deferred build landed with the code pull request, which nikessel went over and merged, so the area is next checked when morphstate is published.

## Requirements

### <a id="crate-r001"></a>CRATE-R001 Generated code needs only core

> morphstate SHALL generate code that needs only core.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only a build of a crate without the standard library shows what the generated code needs)
- **Refines:** [NEED-006](../needs.md#need-006) No standard library needed
- **Cites:** [CRATE-D001](../areas/CRATE.md#crate-d001) One proc-macro crate, with its logic on proc_macro2; [CRATE-D004](../areas/CRATE.md#crate-d004) How the crate is verified
- **Terms:** `code`, `core`
- **Implemented in:** `src/transition.rs::build`, `src/transition.rs::literal`, `src/typestate.rs::hidden_macro`
- **Enforced in:** test: `tests/crates/user2021/src/lib.rs`, test: `tests/crates/user2024/src/lib.rs`
- **Code mode:** autonomous

### <a id="crate-r002"></a>CRATE-R002 No unsafe code in the crate

> morphstate SHALL hold no unsafe code.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** cheap
- **Enforced by:** construction
- **Refines:** [NEED-007](../needs.md#need-007) No unsafe code in the library
- **Cites:** [CRATE-D004](../areas/CRATE.md#crate-d004) How the crate is verified
- **Terms:** `unsafe code`
- **Implemented in:** `src/lib.rs:256`
- **Enforced in:** construction: `Cargo.toml::lints::rust::unsafe_code`
- **Code mode:** autonomous

### <a id="crate-r003"></a>CRATE-R003 No unsafe code generated

> morphstate SHALL generate unsafe code only where its input holds unsafe code.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (rustc does not lint unsafe code from the macro of another crate, so a test compares the unsafe tokens of each expansion with its input)
- **Refines:** [NEED-010](../needs.md#need-010) No unsafe code generated
- **Cites:** [CRATE-D004](../areas/CRATE.md#crate-d004) How the crate is verified; [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro
- **Terms:** `unsafe code`
- **Implemented in:** `src/transition.rs::build`, `src/typestate.rs::generate`
- **Enforced in:** test: `src/tests/no_unsafe.rs::the_expansion_adds_no_unsafe`
- **Code mode:** autonomous

### <a id="crate-r004"></a>CRATE-R004 Editions 2021 and 2024

> morphstate SHALL accept code of each edition from 2021 to 2024.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample crates on each edition shows it)
- **Refines:** [NEED-002](../needs.md#need-002) Data held by its state
- **Cites:** [CRATE-D003](../areas/CRATE.md#crate-d003) Oldest Rust release 1.85, edition 2024; user crates on editions 2021 and 2024; [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro
- **Terms:** `code`, `edition`
- **Implemented in:** `src/transition.rs::build`
- **Enforced in:** test: `tests/crates/user2021/src/lib.rs`, test: `tests/crates/user2024/src/lib.rs`
- **Code mode:** autonomous

## Decisions

### <a id="crate-d001"></a>CRATE-D001 One proc-macro crate, with its logic on proc_macro2

> morphstate is one `proc-macro` crate with no crate for run time, and its logic works on `proc_macro2` tokens so that tests can call it.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `one-crate`: One `proc-macro` crate named morphstate, whose macros only convert tokens and call functions on `proc_macro2`. Because: The generated code needs nothing at run time, so a second crate would only add a name to keep in step.
- **Rejected:** `core-lib`: A third crate that holds the logic, shared by the macros and by tests. Because: Tests can call functions on `proc_macro2` inside the one crate, so a third crate gains nothing.
- **Rejected:** `facade`: A small library crate that exports the macros of a second, `proc-macro` crate. Because: It is the usual shape when a macro needs items at run time, and morphstate needs none.
- **Lock-in:** costly
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code
- **Terms:** `token`
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): The old crate was one proc-macro crate too, and nothing in the needs asks for items at run time.

A proc-macro crate can export only macros, so a crate that also needs traits or types at run time usually becomes a facade (`morphstate`) over a macro crate (`morphstate-macros`). The generated code here names only items of `core` (see MACRO-D002, syntactic guesses confirmed by the compiler), so no run-time crate is needed. The callback that MACRO-D001 (link through the macro namespace) uses is a hidden function-like macro of the same crate, `::morphstate::__transitions_with!`. Testing: the `#[proc_macro_attribute]` functions convert `proc_macro::TokenStream` to `proc_macro2::TokenStream` and call `expand_typestate(attr, item) -> proc_macro2::TokenStream`; unit tests and expansion snapshots call those functions directly. Cost of the choice: if a run-time item is ever needed (a trait the erased enum of TYPE-D008 would need, for one), the crate must split, which renames the macros' crate for users who name it in paths. The generated macro_rules already names `::morphstate::`, so the facade would have to keep that name.


### <a id="crate-d002"></a>CRATE-D002 Parse with syn 3

> morphstate parses its input with `syn` 3.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `syn3`: `syn` 3, the current major release. Because: The crates that most builds already hold use `syn` 3, so a build compiles `syn` once.
- **Rejected:** `syn2`: `syn` 2, which the old crate and the spike used. Because: A build that holds `serde_derive`, `thiserror` or `tokio` would compile `syn` twice.
- **Lock-in:** cheap
- **Grounds:** [EV-004](../needs.md#ev-004) Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): It follows the ecosystem, and syn is not visible to users.

Facts in EV-004 (facts checked on 2026-11-26): syn 3.0.10 is the latest release (2026-11-09), its MSRV is 1.71, below morphstate's 1.85 (CRATE-D003), and serde_derive 1.0.229, thiserror-impl 2.0.21 and tokio-macros 2.7.2 depend on syn ^3. The namespace spike (MACRO-E001) used syn 2; nothing in it depends on the major version. The lock-in is cheap: syn is a private dependency of a proc-macro crate, so a later major change touches only morphstate's own code.


### <a id="crate-d003"></a>CRATE-D003 Oldest Rust release 1.85, edition 2024; user crates on editions 2021 and 2024

> morphstate builds with Rust 1.85 and later, is written in edition 2024, and supports user crates of the 2021 and 2024 editions.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `msrv-185`: Rust 1.85 as the oldest release, edition 2024 for the crate, and editions 2021 and 2024 for user crates. Because: Edition 2024 needs Rust 1.85, and an async body may move the old data only from edition 2021.
- **Rejected:** `edition-2018`: Support user crates of edition 2018 as well. Because: An async body on edition 2018 cannot move the old data, and each edition costs a test crate.
- **Rejected:** `msrv-178`: Rust 1.78, the oldest release with the `on_unimplemented` attribute, with the crate on edition 2021. Because: It gains users of older compilers, and a new crate has none.
- **Lock-in:** cheap
- **Grounds:** [EV-004](../needs.md#ev-004) Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features; [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro
- **Terms:** `Rust`, `edition`
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): nikessel targets current Rust, and nothing in the needs asks for older compilers.

MSRV is the oldest stable Rust that builds the crate. Edition 2024 is stable from 1.85 (EV-004). `#[diagnostic::on_unimplemented]`, used by the sealed state lists of TYPE-D004, is stable from 1.78. Async closures, used for async bodies by TRANS-D003, are stable from 1.85. What a closure captures follows the edition of its span (EV-005): the macro makes the closure tokens, so a sync body may move old data on any edition, but an async body keeps the user's edition and fails on 2018 with E0382. A 2018 user crate would still get every other feature; the requirements state only editions 2021 and 2024 as supported, so the test suite does not cover 2018. Raising the MSRV later is a minor-version change by common practice; lowering it is cheap too.


### <a id="crate-d004"></a>CRATE-D004 How the crate is verified

> morphstate is verified in layers: compile-fail tests, run-time tests, snapshots, a `no_std` crate, a check for unsafe code, a mutation corpus, Clippy and Rust 1.85.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `layered`: Compile-fail tests with `trybuild`, tests at run time, `insta` snapshots, a `no_std` test crate, a mutation corpus, Clippy, and a build with Rust 1.85. Because: The risk nikessel named is code that compiles when it should not, which only compile-fail tests show; each other layer covers what that one cannot.
- **Rejected:** `fuzzing`: A fuzzer on random tokens in place of the mutation corpus. Because: Random tokens are almost never close to valid input, so they reach few paths of the parser.
- **Rejected:** `snapshots-only`: Snapshots of the expansion as the main test. Because: A snapshot shows what the code is, not that wrong code fails to compile.
- **Lock-in:** cheap
- **Grounds:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23); [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro
- **Terms:** `Clippy`, `Rust`, `unsafe code`
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): It carries out what nikessel said about compile-fail tests in session 1, and adds layers they did not ask against.

Session 1 (EV-002, Risk): the danger of a proc macro is code that compiles when it should not, held by compile-fail tests. The layers: (1) trybuild ui tests, one per macro error the spec names, one per wrong-state call (NEED-009), and the sealing from another crate, using a helper crate in the workspace; the expected stderr is checked in. (2) run-time tests that call each transition kind and check the fields moved and the data placed. (3) insta snapshots of `expand_*` output for representative inputs, reviewed when they change. (4) a test crate with `#![no_std]` that uses every feature, which holds NEED-006. (4b) a test that expands each input of the tests and finds no `unsafe` token in the output that the input does not hold, which holds the generated-code half of NEED-010: rustc does not report `unsafe_code` for code from another crate's macro (EV-005), so `#![forbid(unsafe_code)]` in a test crate cannot. `#![forbid(unsafe_code)]` in morphstate itself holds NEED-007. (5) a mutation corpus: for each valid input in the tests, every input with one token tree deleted is expanded, and the result must be `Ok` or `Err`, never a panic (DIAG-D001). (6) Clippy with `disallowed_methods` and `disallowed_types` for `std::fs`, `std::env`, `std::process` and `std::net` in `clippy.toml`, with `disallowed_types` for `std::sync` and `std::cell` and `disallowed_macros` for `thread_local`, so the macros keep no state (MACRO-D003). Clippy sees morphstate's own code; `proc-macro2`, `quote` and `syn` read nothing during expansion. (7) `cargo remote +1.85.0 check` (CRATE-D003). The requirements name each of these as their enforcer.
