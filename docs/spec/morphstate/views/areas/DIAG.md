# DIAG: Compile errors

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

Which mistakes are reported, by the macros or by the Rust compiler, where each report points and what it says.

- **Risk:** medium
- **May depend on:** [CRATE](../areas/CRATE.md) The crate, [MACRO](../areas/MACRO.md) How the macros read code and meet, [TRANS](../areas/TRANS.md) Transitions, [TYPE](../areas/TYPE.md) The typestate type
- **Autonomy:** ceiling autonomous
- **Deferred:** review until when event `second-user` fires: Every item of the area was reviewed when 0.1.0 was published, with no change, so the area is next looked at as a whole when a second user brings new information.

## Requirements

### <a id="diag-r001"></a>DIAG-R001 Errors point at the wrong tokens

> morphstate SHALL report each mistake it finds in its input as a compile error at the tokens that are wrong.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Refined by:** [DEV-R014](../areas/DEV.md#dev-r014) No error at the call site
- **Cites:** [DIAG-D001](../areas/DIAG.md#diag-d001) How the macros report a mistake in their input
- **Terms:** `compile error`, `token`
- **Implemented in:** `src/errors.rs` (autonomous)
- **Enforced in:** test: `tests/ui.rs::ui` (autonomous)

**Summary.**

An error at the attribute, or at a whole struct, leaves the author to find the mistake; at the wrong tokens it shows itself (NEED-008).

**Overview.**

It covers every mistake the macros find themselves, as DIAG-D001 lays them out. Mistakes left to rustc point where rustc puts them. Each sample input in `tests/ui/fail` has its expected error and span checked in, so a span that moves fails the test.

**Record.**

Drafted with the requirements of every area on 2026-11-26 (commit 935cd3e). The previous crate reported some mistakes where they surfaced rather than where they were made (EV-001, Weak points).

- **Refers to:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code

### <a id="diag-r002"></a>DIAG-R002 Every mistake in one build

> morphstate SHALL report every mistake it finds in one macro input in the same build.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [DIAG-D001](../areas/DIAG.md#diag-d001) How the macros report a mistake in their input
- **Implemented in:** `src/errors.rs` (autonomous), `src/machine.rs::<Machine>::read` (autonomous), `src/transition.rs::expand` (autonomous)
- **Enforced in:** test: `tests/ui/fail/many_mistakes.rs` (autonomous), test: `tests/ui/fail/parse_error_and_more.rs` (autonomous)

**Summary.**

An author who fixes one mistake per build waits on the compiler once for each; reporting them all at once saves those rounds (NEED-008).

**Overview.**

It covers the mistakes of one macro input, gathered as DIAG-D001 shows. A mistake that stops an attribute from parsing hides none of the others: the struct or method under it is still checked (`parse_error_and_more`). An item that is no struct gets both its own error and the one for a missing state parameter (`no_state_parameter_not_a_struct`). `many_mistakes` tests the usual case.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e) from DIAG-D001.

### <a id="diag-r003"></a>DIAG-R003 No panic

> morphstate SHALL end each run of its macros without a panic.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 linked at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** analysis (Clippy denies the calls in this crate that can panic, but not a panic inside syn or quote; a test feeds broken inputs and checks that no run panics.); test (no analysis proves that a macro never panics, so a corpus of broken input checks it)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [CRATE-D004](../areas/CRATE.md#crate-d004) How the crate is verified; [DIAG-D001](../areas/DIAG.md#diag-d001) How the macros report a mistake in their input
- **Terms:** `panic`
- **Implemented in:** `src/lib.rs:267-321` (facts_only)
- **Enforced in:** analysis: `Cargo.toml::lints::clippy::unwrap_used` (autonomous), analysis: `Cargo.toml::lints::clippy::expect_used` (autonomous), analysis: `Cargo.toml::lints::clippy::panic` (autonomous), analysis: `Cargo.toml::lints::clippy::indexing_slicing` (autonomous), analysis: `Cargo.toml::lints::clippy::unreachable` (autonomous), test: `src/tests/mutations.rs::no_deletion_panics` (autonomous), analysis: `Cargo.toml::lints::clippy::todo` (autonomous), analysis: `Cargo.toml::lints::clippy::unimplemented` (autonomous)

**Summary.**

A panic in a proc macro shows only "proc macro panicked" at the attribute, with no place or fix, so it defeats NEED-008.

**Overview.**

It covers any input, including input no person would write. Clippy denies the calls in morphstate that can panic; a panic inside `syn` or `quote` is outside its reach, so the mutation corpus of CRATE-D004 expands every input with one token tree deleted and checks that none panics. Inputs far from any sample are not covered.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e) from DIAG-D001; malformed input was kept in scope in session 1 (EV-002, Core dimensions).

- **Refers to:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="diag-r004"></a>DIAG-R004 Calls in a wrong state do not compile

> morphstate SHALL generate each transition only in the impl that holds it.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** critical; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Cites:** [DIAG-D001](../areas/DIAG.md#diag-d001) How the macros report a mistake in their input; [TRANS-D006](../areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes
- **Terms:** `impl`, `transition`
- **Implemented in:** `src/transitions.rs::expand_impl` (autonomous)
- **Enforced in:** test: `tests/ui/fail/wrong_state_call.rs` (autonomous)

**Summary.**

This is what a typestate type is for: a method called in a state where it is not valid must not compile (NEED-009).

**Overview.**

It covers transitions: each is generated in the impl for its old state only, so calling it on another state gives rustc's E0599, which names the states that have it. The error is the compiler's, as DIAG-D001 leaves it. How the old state is found from the impl is TRANS-D006.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from NEED-009, which nikessel stated in session 1.

### <a id="diag-r005"></a>DIAG-R005 The error for an unlisted state names the list

> WHERE a state parameter has a state list, morphstate SHALL make the compile error for an unlisted state name the listed states.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Also refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile, because the unlisted state does not compile
- **Cites:** [DIAG-D001](../areas/DIAG.md#diag-d001) How the macros report a mistake in their input; [TYPE-D004](../areas/TYPE.md#type-d004) Whether the set of states can be closed
- **Terms:** `compile error`, `state`, `state list`, `state parameter`
- **Implemented in:** `src/typestate.rs::state_lists` (autonomous)
- **Enforced in:** test: `tests/ui/fail/unlisted_state.rs` (autonomous)

**Summary.**

When a state outside a sealed list is used, the author needs to see which states are allowed, not only that the bound failed (NEED-008, NEED-009).

**Overview.**

It covers state parameters with a state list (TYPE-D004). The macro puts `#[diagnostic::on_unimplemented]` on the list's trait, with a note that names the listed states, so the E0277 error reads, for example, "the states of `S` in `Order`, which implement `Stage`, are: Cart, Placed".

**Record.**

Drafted on 2026-11-26 (commit 935cd3e) from TYPE-D004 and DIAG-D001.

- **Refers to:** [TYPE-D004](../areas/TYPE.md#type-d004) Whether the set of states can be closed

### <a id="diag-r006"></a>DIAG-R006 The error for an unlisted state names the trait

> WHERE a state parameter has a state list, morphstate SHALL make the compile error for an unlisted state name the trait of the list.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [DIAG-D001](../areas/DIAG.md#diag-d001) How the macros report a mistake in their input; [TYPE-D004](../areas/TYPE.md#type-d004) Whether the set of states can be closed
- **Terms:** `compile error`, `state`, `state list`, `state parameter`, `trait`
- **Implemented in:** `src/typestate.rs::state_lists` (autonomous)
- **Enforced in:** test: `tests/ui/fail/unlisted_state.rs` (autonomous)

**Summary.**

An impl generic over a listed state parameter needs the list's trait as a bound, so the error must name that trait for the author to write it.

**Overview.**

It covers state parameters with a state list (TYPE-D004). The label of the `on_unimplemented` message names the trait, and a note says that an impl generic over the parameter needs the bound, as in `S: Stage`. DIAG-R005 covers the listed states in the same message.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e) from TYPE-D004 and DIAG-D001.

- **Refers to:** [TYPE-D004](../areas/TYPE.md#type-d004) Whether the set of states can be closed

### <a id="diag-r007"></a>DIAG-R007 The macros print nothing

> morphstate SHALL call no `dbg!`, `print!`, `println!`, `eprint!` or `eprintln!` macro.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [DIAG-D001](../areas/DIAG.md#diag-d001) How the macros report a mistake in their input
- **Implemented in:** `Cargo.toml::lints::clippy::dbg_macro` (autonomous), `Cargo.toml::lints::clippy::print_stdout` (autonomous), `Cargo.toml::lints::clippy::print_stderr` (autonomous)
- **Enforced in:** analysis: `Cargo.toml::lints::clippy::dbg_macro` (autonomous), analysis: `Cargo.toml::lints::clippy::print_stdout` (autonomous), analysis: `Cargo.toml::lints::clippy::print_stderr` (autonomous)

**Summary.**

A macro that prints writes noise into the author's build output, at no place in their code. morphstate reports only through compile errors (DIAG-D001).

**Overview.**

Clippy's `dbg_macro`, `print_stdout` and `print_stderr` flag these calls. Printed text can also read as an error that is not one.

## Decisions

### <a id="diag-d001"></a>DIAG-D001 How the macros report a mistake in their input

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Grounds:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)
- **Terms:** `compile error`, `panic`, `token`

**Summary.**

What morphstate does when its input is wrong: where an error points, how many errors one build shows, what a message says, and which mistakes it leaves to the Rust compiler. A proc macro's errors are the only help an author gets when the macro is misused.

**Overview.**

A proc macro reports a mistake by emitting `compile_error!` at a span (a range of the user's tokens); rustc shows it there. If the macro panics instead, rustc shows only "proc macro panicked" at the attribute, with no place in the input.

Session 1 (EV-002, Core dimensions) put malformed input in scope, and NEED-008 asks for errors that say what is wrong. Some mistakes the macros cannot see or the compiler already reports well: a state parameter used in no field (E0392), a state listed twice (E0119), a method called in the wrong state (E0599, the core of NEED-009), and a state missing from a sealed list (TYPE-D004, which can carry its own message).

The question has three parts: whether to stop at the first mistake or gather them, whether to check again what rustc checks, and how far to go to avoid a panic.

**Detail.**

Gathering errors with `syn`:

```rust
let mut errors: Option<syn::Error> = None;
for field in &item.fields {
    if let Err(e) = check_field(field) {
        match &mut errors { Some(all) => all.combine(e), None => errors = Some(e) }
    }
}
if let Some(e) = errors { return e.to_compile_error(); }
```

A message that names the rule and the fix: "a field may hold `S` only as its whole type or inside `PhantomData`; to hold an optional state, put the `Option` inside the state type".

The hard case for gathering is a parse error: after one, the rest of the input may not parse, so later checks would report noise. Stopping at the first mistake avoids that, at the cost of one build per mistake.

Checking in the macro what rustc reports words every message in morphstate's own terms, at a place the macro chooses; rustc still reports the mistake too, and the macro's check must follow the compiler's rule as it changes.

**Record.**

The question came from the agent's batch of decisions on 2026-11-26 (commit 3ffc7ec). The previous crate (EV-001) reported where a mistake surfaced rather than where it was made: a missing case showed where the trait was used, and a wrong position gave a confusing "no method" error. nikessel said nothing on this question before it was decided, beyond keeping malformed input in scope in session 1.

- **Refers to:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23); [TYPE-D004](../areas/TYPE.md#type-d004) Whether the set of states can be closed

**Question.** How should the macros report a mistake in their input?

- **Option** `contract`: Errors at the wrong tokens that say what to write, all at once, never a panic, and the compiler where it does well.
  - **Gains:** The author sees every mistake of one input in one build, each at its place with a fix, and no message twice.
  - **Costs:** Every check must return a `syn::Result` and go on after an error, so the parser is more code, and the messages and their tests need care to keep.
  - **Shape** (summary):

    ```rust
    errors.combine(syn::Error::new_spanned(&field.ty, "a field may hold `S` only as its whole type"));
    ```

- **Option** `duplicate-rustc`: Report every mistake at the author's tokens, never panic, and also check in the macro what the compiler already reports, such as an unused parameter.
  - **Gains:** Every message about a typestate type is worded in morphstate's own terms and points where the macro chooses.
  - **Costs:** The author sees the compiler's error and the macro's for the same mistake, and the macro must follow the compiler's rule as it changes.
  - **Shape** (summary):

    ```text
    error: state parameter `P` is used by no field
    error[E0392]: type parameter `P` is never used
    ```

- **Option** `first-only`: Stop at the first mistake, shown at the author's tokens and never as a panic, and leave to the compiler what it reports well.
  - **Gains:** The simplest parser: each check returns at once with `?`, and no later error can be noise caused by an earlier one.
  - **Costs:** The author fixes one mistake per build, which is slow when the macro's rules are new to them.
  - **Shape** (summary):

    ```rust
    let machine = Machine::read(&item)?;
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> Each mistake the macros can see is a compile error at the wrong tokens that says what to write, and the macros never panic.

- **Chosen:** `contract`. Because: Session 1 put malformed input in scope, and an author fixes mistakes faster when the build lists them all at the right place.
- **Rejected:** `duplicate-rustc`. Because: The author would see the same mistake twice, worded in two ways.
- **Rejected:** `first-only`. Because: The author then fixes one mistake per build.
- **Taken on behalf of:** nikessel (high/likely, review when event `second-user` fires): It carries out NEED-008 in the way most Rust macros aim for.

</details>
