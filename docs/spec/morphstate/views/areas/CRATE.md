# CRATE: The crate

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

How morphstate is built and shipped: its crates, its dependencies, the Rust versions and platforms it supports, and how its behaviour is checked.

- **Risk:** low
- **Autonomy:** ceiling autonomous
- **Deferred:** review until when event `second-user` fires: Every item of the area was reviewed when 0.1.0 was published, with no change, so the area is next looked at as a whole when a second user brings new information.

## Requirements

### <a id="crate-r001"></a>CRATE-R001 Generated code needs only core

> morphstate SHALL generate code that needs only core.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of a crate without the standard library shows what the generated code needs)
- **Refines:** [NEED-006](../needs.md#need-006) No standard library needed
- **Cites:** [CRATE-D001](../areas/CRATE.md#crate-d001) How the crate is split; [CRATE-D004](../areas/CRATE.md#crate-d004) How the crate is verified
- **Terms:** `code`, `core`
- **Implemented in:** `src/transition.rs::build` (autonomous), `src/transition.rs::literal` (autonomous), `src/typestate.rs::hidden_macro` (autonomous)
- **Enforced in:** test: `tests/crates/user2021/src/lib.rs` (autonomous), test: `tests/crates/user2024/src/lib.rs` (autonomous)

**Summary.**

A crate without the standard library, such as firmware, can use morphstate only if the code it generates names nothing outside `core` (NEED-006).

**Overview.**

It covers every item the expansion names: paths are written as `::core::...`, never `::std::...`, and nothing needs `alloc`. It leaves out the user's own code, which the macros pass through as written.

The two sample crates declare `#![no_std]` and use every feature, so a stray `std` path fails their build. A path that only some input reaches is caught only if a sample uses that input.

**Record.**

Drafted with the requirements of every area on 2026-11-26 (commit 935cd3e), from NEED-006 and nikessel's wish in session 1 (EV-002, Footprint) that it suit an IoT device as well as a server.

- **Refers to:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="crate-r002"></a>CRATE-R002 No unsafe code in the crate

> morphstate SHALL hold no unsafe code.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-11-26
- **Last write:** 2026-12-14 linked at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** construction
- **Refines:** [NEED-007](../needs.md#need-007) No unsafe code in the library
- **Cites:** [CRATE-D004](../areas/CRATE.md#crate-d004) How the crate is verified
- **Terms:** `unsafe code`
- **Implemented in:** `src/lib.rs:230` (autonomous)
- **Enforced in:** construction: `Cargo.toml::lints::rust::unsafe_code` (autonomous)

**Summary.**

nikessel wants a library with no unsafe code of its own (NEED-007), so a user can trust it without reading it for soundness.

**Overview.**

It covers morphstate's own source. It does not limit the user's crates, and unsafe code a user writes in their input is the subject of CRATE-R003.

`unsafe_code = "forbid"` in `Cargo.toml` makes any `unsafe` in the crate a build error that no inner attribute can allow again.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e) from NEED-007, which nikessel split from a single need for no unsafe code on 2026-11-24 (EV-002, Review of the needs).

- **Refers to:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="crate-r003"></a>CRATE-R003 No unsafe code generated

> morphstate SHALL generate unsafe code only where its input holds unsafe code.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (rustc does not lint unsafe code from the macro of another crate, and the lint on quote sources (DEV-R011) does not see interpolated tokens, so a test compares the unsafe tokens of each expansion with its input)
- **Refines:** [NEED-010](../needs.md#need-010) No unsafe code generated
- **Refined by:** [DEV-R011](../areas/DEV.md#dev-r011) No unsafe token written in a quote
- **Cites:** [CRATE-D004](../areas/CRATE.md#crate-d004) How the crate is verified; [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro
- **Terms:** `unsafe code`
- **Implemented in:** `src/transition.rs::build` (autonomous), `src/typestate.rs::generate` (autonomous)
- **Enforced in:** test: `src/tests/no_unsafe.rs::the_expansion_adds_no_unsafe` (autonomous)

**Summary.**

The macros may pass on unsafe code the author wrote, but must add none of their own (NEED-010), so that safe input gives safe output.

**Overview.**

It covers every expansion of the three macros: every `unsafe` token in the output must start where an `unsafe` token of the input does, so each one is the author's own. It does not judge the user's own unsafe code.

rustc does not lint unsafe code that comes from another crate's macro (EV-005), so `#![forbid(unsafe_code)]` in a user crate cannot hold it; the test compares tokens instead. It holds only for the inputs the tests expand.

DEV-R011 now fails the build on `unsafe` written in a quote; the token test still covers interpolated tokens.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e) from NEED-010. An earlier draft of CRATE-D004 held it with a sample crate under `#![forbid(unsafe_code)]`; the spike of EV-005, run the same day after an independent review, showed that such a crate passes whatever the macros add, so the requirement was written with the token test.

- **Refers to:** [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro
- **Quotes** [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro: "A test crate with `#![forbid(unsafe_code)]` therefore cannot show that the macros add no unsafe code; a test must look at the tokens the macros produce."

### <a id="crate-r004"></a>CRATE-R004 Editions 2021 and 2024

> morphstate SHALL accept code of each edition from 2021 to 2024.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample crates on each edition shows it)
- **Refines:** [NEED-002](../needs.md#need-002) Data held by its state
- **Cites:** [CRATE-D003](../areas/CRATE.md#crate-d003) The oldest Rust release and the editions supported; [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro
- **Terms:** `code`, `edition`
- **Implemented in:** `src/transition.rs::build` (autonomous)
- **Enforced in:** test: `tests/crates/user2021/src/lib.rs` (autonomous), test: `tests/crates/user2024/src/lib.rs` (autonomous)

**Summary.**

Users write their structs and transition bodies in the edition of their own crate, so the macros must give code that builds on each edition CRATE-D003 supports.

**Overview.**

It covers editions 2021 and 2024, the ones CRATE-D003 names; 2018 is not tested. The edition matters where the generated code mixes the macro's tokens with the user's: what a closure around a transition body captures follows the edition of its span (EV-005), and an async body keeps the user's edition.

Two sample crates, one per edition, hold the same source, so a construct that builds on one edition and not the other fails the tests.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e) under NEED-002, since moving the data held by the old state is what the editions change. The reason for leaving 2018 out was corrected the same day by EV-005.

- **Refers to:** [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro; [CRATE-D003](../areas/CRATE.md#crate-d003) The oldest Rust release and the editions supported

## Decisions

### <a id="crate-d001"></a>CRATE-D001 How the crate is split

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** major
- **Lock:** not locked
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code
- **Terms:** `token`

**Summary.**

How morphstate is cut into crates: one `proc-macro` crate, or a library crate in front of the macros, or a third crate for the logic. The cut fixes the path users name the macros by, and where any item needed at run time could live.

**Overview.**

A `proc-macro` crate (one with `proc-macro = true`) can export only macros: no traits, types or functions. A macro crate whose output needs an item at run time therefore usually sits behind a library crate that exports both the item and the macros.

What morphstate's output names decides how much that matters. MACRO-D002 lets the output name only items of `core`, and MACRO-D001 links the `transitions` macro to the type through a hidden `macro_rules!` callback that the output names as `::morphstate::__transitions_with!`, so the crate users depend on must be called `morphstate`. TYPE-D008 leaves out an erased enum of all states; a feature like it could later want a trait at run time.

The cut also decides how the logic is tested. `proc_macro::TokenStream` exists only inside a running macro, so tests call functions that take and return `proc_macro2::TokenStream`. Where those functions live is part of the question.

It touches NEED-006 (no standard library) and the unit and snapshot tests of CRATE-D004.

**Detail.**

The three cuts, as `Cargo.toml` would show them:

```toml
# one crate
[package] name = "morphstate"
[lib] proc-macro = true

# facade
[package] name = "morphstate"          # re-exports the macros, holds run-time items
[dependencies] morphstate-macros = "=0.1.0"

# third crate for the logic
morphstate          # facade or proc-macro
morphstate-macros   # proc-macro, thin
morphstate-core     # the parser and generator on proc_macro2
```

The hard case is a later need for a run-time item. With one crate, the macros then move to a new crate under users, and `morphstate` becomes a facade of the same name; paths such as `morphstate::typestate` and the callback `::morphstate::` can stay valid, but the crate's layout changes in a release. A facade from the start has a home for the item ready, and keeps two version numbers in step for every release until then. A third crate for the logic is independent of both: it changes how tests link to the code, not what users name.

Comparable crates, from memory and not checked here: `serde` and `thiserror` are facades over a derive crate; `serde`'s derived code implements the traits the facade exports.

**Record.**

The question came from the agent's batch of decisions for every area on 2026-11-26 (commit 3ffc7ec), drafted from the previous crate (EV-001), which was one `proc-macro` crate with no crate for run time. nikessel said nothing on this question before it was decided.

- **Refers to:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [MACRO-D001](../areas/MACRO.md#macro-d001) How an impl reads its struct; [MACRO-D002](../areas/MACRO.md#macro-d002) Types the macros see only as tokens; [TYPE-D008](../areas/TYPE.md#type-d008) An enum over all states of a value

**Question.** How many crates should morphstate be, and what does each hold?

- **Option** `core-lib`: A third crate that holds the logic, shared by the macros and by tests.
  - **Gains:** The parser and generator are an ordinary library: tests, benchmarks and other tools can link to it without the `proc-macro` crate type, and its API is explicit.
  - **Costs:** A third crate to publish and version, with a public API that exists only for morphstate's own use and that semver then covers.
  - **Shape** (summary):

    ```rust
    // morphstate-core/src/lib.rs
    pub fn expand_typestate(attr: TokenStream, item: TokenStream) -> TokenStream;
    ```

- **Option** `facade`: A small library crate that exports the macros of a second, `proc-macro` crate.
  - **Gains:** A trait or type needed at run time can be added at any time without moving the macros, and the shape is the one most macro crates use, so readers know it.
  - **Costs:** Two crates to publish and keep at the same version on every release, for a library crate that would hold nothing but re-exports until such an item exists.
  - **Shape** (summary):

    ```rust
    // morphstate/src/lib.rs
    #![no_std]
    pub use morphstate_macros::{typestate, transitions, transition};
    ```

- **Option** `one-crate`: One `proc-macro` crate named morphstate, whose macros only convert tokens and call functions on `proc_macro2`.
  - **Gains:** One name, one version and one crate to publish; users depend on `morphstate` and nothing else, and the macro callback path `::morphstate::` is always right.
  - **Costs:** If a run-time item is ever needed, the macros must move to a new crate behind a facade of the same name, a change to the crate's layout made under users.
  - **Shape** (summary):

    ```toml
    [lib]
    proc-macro = true
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> morphstate is one `proc-macro` crate with no crate for run time, and its logic works on `proc_macro2` tokens so that tests can call it.

- **Chosen:** `one-crate`. Because: The generated code needs nothing at run time, so a second crate would only add a name to keep in step.
- **Rejected:** `core-lib`. Because: Tests can call functions on `proc_macro2` inside the one crate, so a third crate gains nothing.
- **Rejected:** `facade`. Because: It is the usual shape when a macro needs items at run time, and morphstate needs none.
- **Taken on behalf of:** nikessel (high/likely, review when event `second-user` fires): The old crate was one proc-macro crate too, and nothing in the needs asks for items at run time.

</details>

### <a id="crate-d002"></a>CRATE-D002 The major version of syn

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Grounds:** [EV-004](../needs.md#ev-004) Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features

**Summary.**

Which major version of `syn`, the parser most proc macros use, morphstate builds on. Two major versions are in use, and a build compiles each version that any of its crates asks for.

**Overview.**

`syn` parses Rust source into a syntax tree. A proc-macro crate depends on one major version; when the crates of a user's build ask for two, both are compiled, which costs build time on every clean build.

The facts were checked on 2026-11-26 (EV-004): `syn` 3.0.10 is the newest release and needs Rust 1.71, below the release CRATE-D003 weighs. The derive crates behind `serde`, `thiserror` and `tokio` ask for `syn` 3. The previous crate used `syn` 3 (EV-001), and the namespace spike (MACRO-E001) used `syn` 2 and found nothing tied to the major version.

`syn` is a private dependency: no type of it shows in morphstate's API, so changing the major version later touches only morphstate's own code.

**Record.**

The question came from the agent's batch of decisions on 2026-11-26 (commit 3ffc7ec), after the facts of EV-004 were checked for it. nikessel said nothing on it before it was decided.

- **Refers to:** [EV-004](../needs.md#ev-004) Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features; [MACRO-E001](../areas/MACRO.md#macro-e001) Spike: linking an impl to its struct through the macro namespace

**Question.** Which major version of `syn` should morphstate parse its input with?

- **Option** `syn2`: `syn` 2, which the namespace spike used.
  - **Gains:** The longest-used version, with the most examples and answers, and the spike's code carries over unchanged.
  - **Costs:** A build that already holds `syn` 3 through other crates compiles `syn` a second time, and a move to 3 is likely later anyway.
  - **Shape** (summary):

    ```toml
    syn = { version = "2", default-features = false, features = ["full", "parsing", "printing", "proc-macro"] }
    ```

- **Option** `syn3`: `syn` 3, the current major release.
  - **Gains:** It matches the derive crates most builds already hold, so `syn` is compiled once, and it gets fixes and new syntax first.
  - **Costs:** A newer major version has had less time in use, and code or examples written for `syn` 2 may need small changes.
  - **Shape** (summary):

    ```toml
    syn = { version = "3", default-features = false, features = ["full", "parsing", "printing", "proc-macro"] }
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> morphstate parses its input with `syn` 3.

- **Chosen:** `syn3`. Because: The crates that most builds already hold use `syn` 3, so a build compiles `syn` once.
- **Rejected:** `syn2`. Because: A build that holds `serde_derive`, `thiserror` or `tokio` would compile `syn` twice.
- **Taken on behalf of:** nikessel (high/likely, review when event `second-user` fires): It follows the ecosystem, and syn is not visible to users.

</details>

### <a id="crate-d003"></a>CRATE-D003 The oldest Rust release and the editions supported

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Grounds:** [EV-004](../needs.md#ev-004) Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features; [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro
- **Terms:** `Rust`, `edition`

**Summary.**

The oldest stable Rust that builds morphstate (its MSRV), the edition its own code is written in, and the editions of the user crates it supports. The choice decides which language features the design may use and who can use the crate.

**Overview.**

The MSRV (minimum supported Rust version) is the oldest stable release that builds the crate. An edition is a set of language rules a crate opts into; a crate of one edition can use a macro crate of any other.

Two features of the design set a floor (EV-004): `#[diagnostic::on_unimplemented]`, which gives the sealed state lists of TYPE-D004 their error message, is stable from 1.78; edition 2024 and async closures, which TRANS-D003 weighs for async bodies, are stable from 1.85.

The editions of user crates matter because of closures. What a closure captures follows the edition of its tokens' span (EV-005): from edition 2021 a closure captures single fields, on 2018 the whole of `self`. Tokens the macro makes carry the macro crate's edition, but the tokens of an async body carry the user's, so on 2018 an async body that moves part of the old state fails with E0382. Every supported edition also costs a test crate.

It touches the sealing of TYPE-D004 and the async bodies of TRANS-D003.

**Detail.**

The failing case on edition 2018, from EV-005:

```rust
#[transition(Cart => Placed)]
async fn place(self) -> Result<_, String> {
    let address = self.stage.address;   // moves a field of the old state
    Ok(Placed { address })               // E0382 on 2018: `self` was moved whole
}
```

A sync body compiles on 2018 too, because the macro makes the closure tokens itself. So leaving 2018 out costs only async bodies; supporting it costs a third test crate and a rule that async bodies on 2018 cannot move old data.

Raising an MSRV is commonly treated as a minor-version change, and lowering it costs nothing, so the choice can move later.

**Record.**

The question came from the agent's batch of decisions on 2026-11-26 (commit 3ffc7ec). The previous crate had MSRV 1.85, checked only with `cargo check --lib` (EV-001). The edition reasons were first taken from the body spike (TRANS-E001); an independent review on 2026-11-26 questioned them, and the macro spike (EV-005) corrected them: the 2018 failure holds for async bodies only. nikessel said nothing on the question before it was decided.

- **Refers to:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [EV-004](../needs.md#ev-004) Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features; [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro; [TYPE-D004](../areas/TYPE.md#type-d004) Whether the set of states can be closed; [TRANS-D003](../areas/TRANS.md#trans-d003) How the body of a transition runs

**Question.** Which oldest Rust release should morphstate build with, and which editions should it accept in user crates?

- **Option** `edition-2018`: Support user crates of edition 2018 as well.
  - **Gains:** Older code bases that never moved to 2021 can use the crate, with sync bodies working in full.
  - **Costs:** A third test crate, and a documented rule that an async body on 2018 cannot move data out of the old state.
  - **Shape** (detail):

    ```text
    tests/crates/user2018   # a third sample crate, every feature but async moves
    ```

- **Option** `msrv-178`: Rust 1.78, the oldest release with the `on_unimplemented` attribute, with the crate on edition 2021.
  - **Gains:** Seven more releases of the compiler can build the crate, which helps users pinned to an older toolchain, such as some embedded ones.
  - **Costs:** No async closures, so async bodies need another shape, and the crate is written in an older edition.
  - **Shape** (summary):

    ```toml
    [package]
    edition = "2021"
    rust-version = "1.78"
    ```

- **Option** `msrv-185`: Rust 1.85 as the oldest release, edition 2024 for the crate, and editions 2021 and 2024 for user crates.
  - **Gains:** Every feature the design weighs is available, the crate is written in the newest edition, and two test crates cover the supported editions.
  - **Costs:** Users on a compiler older than 1.85, released in February 2025, cannot use the crate, and 2018 crates are not tested.
  - **Shape** (summary):

    ```toml
    [package]
    edition = "2024"
    rust-version = "1.85"
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> morphstate builds with Rust 1.85 and later, is written in edition 2024, and supports user crates of the 2021 and 2024 editions.

- **Chosen:** `msrv-185`. Because: Edition 2024 needs Rust 1.85, and an async body may move the old data only from edition 2021.
- **Rejected:** `edition-2018`. Because: An async body on edition 2018 cannot move the old data, and each edition costs a test crate.
- **Rejected:** `msrv-178`. Because: It gains users of older compilers, and a new crate has none.
- **Taken on behalf of:** nikessel (high/likely, review when event `second-user` fires): nikessel targets current Rust, and nothing in the needs asks for older compilers.

</details>

### <a id="crate-d004"></a>CRATE-D004 How the crate is verified

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Grounds:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23); [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro
- **Terms:** `Clippy`, `Rust`, `unsafe code`

**Summary.**

Which kinds of test and lint hold morphstate's requirements. A proc macro's worst bug is wrong code that compiles, which no ordinary test shows, so the kinds chosen decide which faults can slip through.

**Overview.**

nikessel named the risk in session 1 (EV-002): a bug in a proc macro shows at compile time, but code that compiles when it should not goes unseen, since nobody writes the invalid call.

The kinds of check available, and what each can show:
- compile-fail tests (`trybuild`): a sample that must not compile, with its expected error checked in;
- tests at run time: each transition kind moves the fields and places the data;
- snapshots (`insta`): the expanded code of a sample, reviewed when it changes;
- a sample crate with `#![no_std]` (NEED-006);
- a token check on each expansion for `unsafe` (NEED-010), since rustc does not lint unsafe code from another crate's macro (EV-005);
- input mutated from valid samples, or random input from a fuzzer, which must give `Ok` or `Err` and never a panic (DIAG-D001);
- Clippy's `disallowed_*` lists, so the macros read nothing but their input and keep no state (MACRO-D003);
- a build with the oldest supported release (CRATE-D003).

Which of these to keep, and whether one kind can carry the rest, is the question.

**Detail.**

Shapes of the less common checks:

```rust
// the token check for unsafe code
let out = expand_typestate(attr, item.clone());
// every `unsafe` in the output starts where one in the input does
assert!(unsafe_starts(&out).iter().all(|s| unsafe_starts(&item).contains(s)));
```

```rust
// a mutation corpus: every input with one token tree deleted
for input in corpus() {
    for i in 0..input.len() {
        let _ = expand_transitions(delete_tree(&input, i)); // must not panic
    }
}
```

```toml
# clippy.toml
disallowed-methods = [{ path = "std::fs::read", reason = "a macro reads only its input" }]
disallowed-types   = [{ path = "std::sync::Mutex", reason = "a macro keeps no state" }]
```

The trade-offs: a fuzzer needs no written corpus and tries inputs nobody thought of, but needs a nightly toolchain and long runs to get far into a parser; a mutation corpus starts from valid inputs, but is only as broad as the corpus. A snapshot catches any change to the expanded code and doubles as an example, but approving one is a review by eye. Compile-fail tests pin rustc's error texts, which change between Rust releases. Every added kind is one more tool for a contributor to learn.

**Record.**

The question came from the agent's batch of decisions on 2026-11-26 (commit 3ffc7ec). In session 1 (EV-002, section Risk), nikessel first held that a proc macro bug is easy to spot because it shows at compile time; after discussion they agreed the risk is code that compiles when it should not, and asked that the spec say compile-fail tests hold it. On the rule that the macros read only their input, they asked for stock Clippy where it can, and a dylint lint only where it cannot. The unsafe token check was added after EV-005 found that a test crate with `#![forbid(unsafe_code)]` cannot show it.

- **Refers to:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23); [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro; [DIAG-D001](../areas/DIAG.md#diag-d001) How the macros report a mistake in their input; [MACRO-D003](../areas/MACRO.md#macro-d003) What holds the rule that the macros read only their input; [CRATE-D003](../areas/CRATE.md#crate-d003) The oldest Rust release and the editions supported
- **Quotes** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23): "Compile-fail tests are how that risk is held, and the spec says so."

**Question.** How should morphstate be verified?

- **Option** `fuzzing`: A fuzzer on random tokens in place of the mutation corpus.
  - **Gains:** It finds panics on inputs nobody thought of, with no corpus to write or keep up to date.
  - **Costs:** It needs a nightly toolchain and a long run, and random tokens rarely get past the first thing the parser expects.
  - **Shape** (summary):

    ```text
    cargo fuzz run expand_typestate
    ```

- **Option** `layered`: Compile-fail tests with `trybuild`, tests at run time, `insta` snapshots, a `no_std` test crate, a mutation corpus, Clippy, and a build with Rust 1.85.
  - **Gains:** Each requirement gets the check that can show it, including the code that must not compile, and no single kind of test carries the whole weight.
  - **Costs:** Eight kinds of check to keep, several tools to learn, and the `trybuild` error texts change with each Rust release and need updating.
  - **Shape** (summary):

    ```text
    tests/ui/fail/*.rs + *.stderr   # trybuild
    src/tests/snapshots/*.snap       # insta
    tests/crates/user2021, user2024  # no_std sample crates
    ```

- **Option** `snapshots-only`: Snapshots of the expansion as the main test.
  - **Gains:** One kind of test that is quick to write: any change to the generated code shows in review, and the snapshots double as examples of the output.
  - **Costs:** A snapshot shows what is generated, so a sample that should fail to compile but does not is still accepted when the snapshot is approved.
  - **Shape** (summary):

    ```rust
    insta::assert_snapshot!(pretty(expand_typestate(attr, item)));
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> morphstate is verified in layers: compile-fail tests, run-time tests, snapshots, a `no_std` crate, a check for unsafe code, a mutation corpus, Clippy and Rust 1.85.

- **Chosen:** `layered`. Because: The risk nikessel named is code that compiles when it should not, which only compile-fail tests show; each other layer covers what that one cannot.
- **Rejected:** `fuzzing`. Because: Random tokens are almost never close to valid input, so they reach few paths of the parser.
- **Rejected:** `snapshots-only`. Because: A snapshot shows what the code is, not that wrong code fails to compile.
- **Taken on behalf of:** nikessel (high/likely, review when event `second-user` fires): It carries out what nikessel said about compile-fail tests in session 1, and adds layers they did not ask against.

</details>
