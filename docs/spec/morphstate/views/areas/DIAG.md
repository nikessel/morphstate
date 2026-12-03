# DIAG: Compile errors

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

Which mistakes are reported, by the macros or by the Rust compiler, where each report points and what it says.

- **Risk:** medium
- **May depend on:** [CRATE](../areas/CRATE.md) The crate, [MACRO](../areas/MACRO.md) How the macros read code and meet, [TRANS](../areas/TRANS.md) Transitions, [TYPE](../areas/TYPE.md) The typestate type
- **Autonomy:** default autonomous, ceiling autonomous
- **Deferred:** build until when event `code-pr` fires: The code comes in its own pull request on top of this spec, so that the spec is reviewed first.
- **Deferred:** review until when event `first-release` fires: The deferred build landed with the code pull request, which nikessel went over and merged, so the area is next checked when morphstate is published.

## Requirements

### <a id="diag-r001"></a>DIAG-R001 Errors point at the wrong tokens

> morphstate SHALL report each mistake it finds in its input as a compile error at the tokens that are wrong.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [DIAG-D001](../areas/DIAG.md#diag-d001) The error contract
- **Terms:** `compile error`, `token`
- **Implemented in:** `src/errors.rs`
- **Enforced in:** test: `tests/ui.rs::ui`
- **Code mode:** autonomous

### <a id="diag-r002"></a>DIAG-R002 Every mistake in one build

> morphstate SHALL report every mistake it finds in one macro input in the same build.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [DIAG-D001](../areas/DIAG.md#diag-d001) The error contract
- **Implemented in:** `src/errors.rs`, `src/machine.rs::<Machine>::read`, `src/transition.rs::expand`
- **Enforced in:** test: `tests/ui/fail/many_mistakes.rs`, test: `tests/ui/fail/parse_error_and_more.rs`
- **Code mode:** autonomous

### <a id="diag-r003"></a>DIAG-R003 No panic

> morphstate SHALL end each run of its macros without a panic.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** analysis (Clippy denies the calls in this crate that can panic, but not a panic inside syn or quote; a test feeds broken inputs and checks that no run panics.); test (no analysis proves that a macro never panics, so a corpus of broken input checks it)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [CRATE-D004](../areas/CRATE.md#crate-d004) How the crate is verified; [DIAG-D001](../areas/DIAG.md#diag-d001) The error contract
- **Terms:** `panic`
- **Implemented in:** `src/lib.rs:283-342`
- **Enforced in:** analysis: `Cargo.toml::lints::clippy::unwrap_used`, analysis: `Cargo.toml::lints::clippy::expect_used`, analysis: `Cargo.toml::lints::clippy::panic`, analysis: `Cargo.toml::lints::clippy::indexing_slicing`, analysis: `Cargo.toml::lints::clippy::unreachable`, test: `src/tests/mutations.rs::no_deletion_panics`
- **Code mode:** autonomous

### <a id="diag-r004"></a>DIAG-R004 Calls in a wrong state do not compile

> morphstate SHALL generate each transition only in the impl that holds it.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** critical; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Cites:** [DIAG-D001](../areas/DIAG.md#diag-d001) The error contract; [TRANS-D006](../areas/TRANS.md#trans-d006) The old state is found by its spelling, through defaults
- **Terms:** `impl`, `transition`
- **Implemented in:** `src/transitions.rs::expand_impl`
- **Enforced in:** test: `tests/ui/fail/wrong_state_call.rs`
- **Code mode:** autonomous

### <a id="diag-r005"></a>DIAG-R005 The error for an unlisted state names the list

> WHERE a state parameter has a state list, morphstate SHALL make the compile error for an unlisted state name the listed states.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Also refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile, because the unlisted state does not compile
- **Cites:** [DIAG-D001](../areas/DIAG.md#diag-d001) The error contract; [TYPE-D004](../areas/TYPE.md#type-d004) Sealed state lists, with the bound added by the macro
- **Terms:** `compile error`, `state`, `state list`, `state parameter`
- **Implemented in:** `src/typestate.rs::state_lists`
- **Enforced in:** test: `tests/ui/fail/unlisted_state.rs`
- **Code mode:** autonomous

### <a id="diag-r006"></a>DIAG-R006 The error for an unlisted state names the trait

> WHERE a state parameter has a state list, morphstate SHALL make the compile error for an unlisted state name the trait of the list.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [DIAG-D001](../areas/DIAG.md#diag-d001) The error contract; [TYPE-D004](../areas/TYPE.md#type-d004) Sealed state lists, with the bound added by the macro
- **Terms:** `compile error`, `state`, `state list`, `state parameter`, `trait`
- **Implemented in:** `src/typestate.rs::state_lists`
- **Enforced in:** test: `tests/ui/fail/unlisted_state.rs`
- **Code mode:** autonomous

## Decisions

### <a id="diag-d001"></a>DIAG-D001 The error contract

> Each mistake the macros can see is a compile error at the wrong tokens that says what to write, and the macros never panic.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `contract`: Errors at the wrong tokens that say what to write, all at once, never a panic, and the compiler where it does well. Because: Session 1 put malformed input in scope, and an author fixes mistakes faster when the build lists them all at the right place.
- **Rejected:** `duplicate-rustc`: Check in the macro what the compiler already reports, such as an unused parameter. Because: The author would see the same mistake twice, worded in two ways.
- **Rejected:** `first-only`: Stop at the first mistake. Because: The author then fixes one mistake per build.
- **Lock-in:** cheap
- **Grounds:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)
- **Terms:** `compile error`, `panic`, `token`
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): It carries out NEED-008 in the way most Rust macros aim for.

Session 1 (EV-002, Core dimensions) kept malformed input in scope; NEED-008 asks for errors that point at the mistake. Mechanics: each check returns `syn::Result`, errors are gathered with `syn::Error::combine` and emitted as one `compile_error!` set; parsing uses `syn::parse` and never `unwrap` on user input, and the mutation corpus of CRATE-D004 checks there is no panic. Left to rustc: E0392 (a state parameter used in no field), E0119 (a state listed twice), E0599 (a method called in the wrong state, the core of NEED-009), and the `on_unimplemented` message of a sealed list (TYPE-D004). Each message names the rule and the fix, as in "a field may hold `S` only as its whole type or inside `PhantomData`; to hold an optional state, put the `Option` inside the state type".
