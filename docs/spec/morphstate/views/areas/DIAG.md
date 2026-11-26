# DIAG: Compile errors

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

Which mistakes are reported, by the macros or by the Rust compiler, where each report points and what it says.

- **Risk:** medium
- **May depend on:** [CRATE](../areas/CRATE.md) The crate, [MACRO](../areas/MACRO.md) How the macros read code and meet, [TRANS](../areas/TRANS.md) Transitions, [TYPE](../areas/TYPE.md) The typestate type
- **Autonomy:** default autonomous, ceiling autonomous

## Decisions

### <a id="diag-d001"></a>DIAG-D001 The error contract

> Each mistake the macros can see is a compile error at the wrong tokens that says what to write, and the macros never panic.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `contract`: Errors at the wrong tokens that say what to write, all at once, never a panic, and the compiler where it does well. Because: Session 1 put malformed input in scope, and an author fixes mistakes faster when the build lists them all at the right place.
- **Rejected:** `duplicate-rustc`: Check in the macro what the compiler already reports, such as an unused parameter. Because: The author would see the same mistake twice, worded in two ways.
- **Rejected:** `first-only`: Stop at the first mistake. Because: The author then fixes one mistake per build.
- **Lock-in:** cheap
- **Grounds:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)
- **Terms:** `compile error`, `panic`, `token`
- **Taken on behalf of:** nikessel (high/likely, review when event `nikessel-review` fires): It carries out NEED-008 in the way most Rust macros aim for.

Session 1 (EV-002, Core dimensions) kept malformed input in scope; NEED-008 asks for errors that point at the mistake. Mechanics: each check returns `syn::Result`, errors are gathered with `syn::Error::combine` and emitted as one `compile_error!` set; parsing uses `syn::parse` and never `unwrap` on user input, and the mutation corpus of CRATE-D004 checks there is no panic. Left to rustc: E0392 (a state parameter used in no field), E0119 (a state listed twice), E0599 (a method called in the wrong state, the core of NEED-009), and the `on_unimplemented` message of a sealed list (TYPE-D004). Each message names the rule and the fix, as in "a field may hold `S` only as its whole type or inside `PhantomData`; to hold an optional state, put the `Option` inside the state type".
