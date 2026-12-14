# MACRO: How the macros read code and meet

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

How the macros read the code they are given, and how the macro on an impl learns the struct it belongs to; not what the generated methods do.

- **Risk:** medium
- **May depend on:** [CRATE](../areas/CRATE.md) The crate
- **Autonomy:** ceiling autonomous
- **Deferred:** review until when event `second-user` fires: Every item of the area was reviewed when 0.1.0 was published, with no change, so the area is next looked at as a whole when a second user brings new information.

## Requirements

### <a id="macro-r001"></a>MACRO-R001 An impl may be in any module

> morphstate SHALL accept an impl with the transitions attribute in any module of the crate of its typestate type.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [MACRO-D001](../areas/MACRO.md#macro-d001) How an impl reads its struct; [MACRO-E001](../areas/MACRO.md#macro-e001) Spike: linking an impl to its struct through the macro namespace
- **Terms:** `impl`, `module`, `transitions attribute`, `typestate type`
- **Implemented in:** `src/typestate.rs::hidden_macro` (autonomous), `src/transitions.rs::expand` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::a_state_parameter_not_named_keeps_its_state` (autonomous)

**Summary.**

Authors split a type's transitions across modules as their code grows, and NEED-001 holds only if an impl anywhere in the crate gets its transitions.

**Overview.**

It covers impls in the struct's module or any other module of the same crate, reaching the struct by `use`, a full path, a glob or `super::`. It leaves out impls in another crate, which Rust's orphan rule forbids anyway. The link is MACRO-D001's hidden macro; the spike (MACRO-E001) tried each path form, and the shared test machines put transitions in submodules.

**Record.**

Drafted with the requirements of every area on 2026-11-26 (commit 935cd3e), from MACRO-D001.

- **Refers to:** [MACRO-E001](../areas/MACRO.md#macro-e001) Spike: linking an impl to its struct through the macro namespace

### <a id="macro-r002"></a>MACRO-R002 Generated code names items by absolute path

> morphstate SHALL give generated code an absolute path for each item that the input does not name.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (a lint checks the paths written in each quote (DEV-R012, DEV-R013) but not those that come in through an interpolation, so snapshots of the expansion show them)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Refined by:** [DEV-R012](../areas/DEV.md#dev-r012) Standard library paths in a quote start at ::core; [DEV-R013](../areas/DEV.md#dev-r013) No bare prelude name in a quote; [DEV-R015](../areas/DEV.md#dev-r015) Names the macros make up are mixed-site
- **Cites:** [MACRO-D002](../areas/MACRO.md#macro-d002) Types the macros see only as tokens
- **Terms:** `absolute path`, `code`
- **Implemented in:** `src/transition.rs::build` (autonomous), `src/transition.rs::literal` (autonomous), `src/typestate.rs::hidden_macro` (autonomous)
- **Enforced in:** test: `tests/ui/pass/names_of_the_user.rs` (autonomous)

**Summary.**

A relative path in generated code resolves in the user's module, where a type of the same name can take its place; an absolute path cannot be shadowed (MACRO-D002).

**Overview.**

It covers every item the macros name that the input does not, such as `::core::result::Result` and `::core::marker::PhantomData`. Names the author wrote stay as written. A sample input shadows `core`, `Result`, `Option`, `PhantomData` and the variants of the prelude, so a relative path in the output fails to build. DEV-R012 and DEV-R013 add a lint on the sources: outside test code, such a path written in a quote fails the build. The sample input still checks the output.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e) from MACRO-D002.

### <a id="macro-r003"></a>MACRO-R003 Macros read only their input

> morphstate SHALL read nothing but the tokens that each macro is given.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 linked at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (Rust cannot forbid a call at the type level, so Clippy refuses the calls that read files and the environment)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Refined by:** [DEV-R024](../areas/DEV.md#dev-r024) Restricted paths stay in their modules; [DEV-R025](../areas/DEV.md#dev-r025) No hash order in written output
- **Cites:** [MACRO-D003](../areas/MACRO.md#macro-d003) What holds the rule that the macros read only their input; [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)
- **Terms:** `token`
- **Implemented in:** `src/lib.rs:267-321` (facts_only)
- **Enforced in:** analysis: `Cargo.toml::lints::clippy::disallowed_methods` (autonomous), analysis: `Cargo.toml::lints::clippy::disallowed_macros` (autonomous)

**Summary.**

An expansion that reads files, the environment or a clock can differ between builds of the same source; nikessel ruled the macros read only their input (MACRO-D003).

**Overview.**

It covers morphstate's own code, which Clippy's `disallowed_methods` and `disallowed_macros` lists hold. Its dependencies are outside Clippy's reach; `proc-macro2`, `quote` and `syn` read nothing during expansion. A path the lists do not name is not caught.

**Record.**

From nikessel's session-1 ruling (EV-002), drafted on 2026-11-26 (commit 935cd3e).

### <a id="macro-r004"></a>MACRO-R004 Macros keep no state

> morphstate SHALL keep no state from one macro call to the next.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 linked at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (Rust cannot forbid a static at the type level, so Clippy refuses the types and macros that keep state)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Cites:** [MACRO-D003](../areas/MACRO.md#macro-d003) What holds the rule that the macros read only their input; [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)
- **Terms:** `state`
- **Implemented in:** `src/lib.rs:267-321` (facts_only)
- **Enforced in:** analysis: `Cargo.toml::lints::clippy::disallowed_types` (autonomous), analysis: `Cargo.toml::lints::clippy::disallowed_macros` (autonomous)

**Summary.**

State kept between macro calls makes an expansion depend on the order the compiler expands items in, which is not fixed; session 1 ruled it out (EV-002).

**Overview.**

It covers statics, cells, locks, atomics and thread-locals in morphstate's own code, which Clippy's `disallowed_types` and `disallowed_macros` lists refuse (MACRO-D003). The link between an impl and its struct passes tokens through a macro instead (MACRO-D001).

**Record.**

From session 1 (EV-002, Core dimensions), drafted on 2026-11-26 (commit 935cd3e).

### <a id="macro-r005"></a>MACRO-R005 The documentation names the dependency

> morphstate SHALL state in its documentation that its macros work only where a crate depends on it by the name morphstate.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 linked at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** inspection (only a reader can tell what the documentation says)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [MACRO-D001](../areas/MACRO.md#macro-d001) How an impl reads its struct
- **Terms:** `state`
- **Implemented in:** `src/lib.rs:74-84` (autonomous), `README.md:139-140` (autonomous)
- **Enforced in:** inspection: `src/lib.rs:74-84` (autonomous)

**Summary.**

A crate that renames the dependency gets an error about an unresolved `::morphstate::` path, which is hard to trace without a word in the docs (MACRO-D001).

**Overview.**

It covers the section "Depending on morphstate" of the crate documentation, which says the macros need the name `morphstate` and why. Only a reader can check what the documentation says, so it is held by inspection.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from the first cost MACRO-D001's spike found.

## Decisions

### <a id="macro-d001"></a>MACRO-D001 How an impl reads its struct

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** major
- **Lock:** not locked
- **Grounds:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states; [MACRO-E001](../areas/MACRO.md#macro-e001) Spike: linking an impl to its struct through the macro namespace
- **Terms:** `struct`, `transitions attribute`, `typestate attribute`

**Summary.**

How the `transitions` macro on an impl learns what the `typestate` macro saw on the struct: its fields, state parameters, defaults and state lists. An attribute macro sees only the item it is on, so without a link an impl cannot rebuild the struct in a new state.

**Overview.**

Rust runs each attribute macro on its own item and shares no state between calls; MACRO-D003 also rules out reading files. Yet a transition must know the struct's field names to move the old data into the new value (TRANS-D003), and its defaults and state lists to find the old state (TRANS-D006).

Rust has two places a name can live that matter here: the type namespace, where the struct `Order` is, and the macro namespace, where a `macro_rules!` can be bound under the same name. A path such as `super::Order` resolves in both.

The link must work wherever the impl is: another module, through `use`, a glob, `super::`, a re-export, or a struct inside a function body. What it costs shows in three places: the names it takes, the errors an author sees when the link is missing, and whether the user's crate must name the dependency in a particular way.

**Detail.**

The macro-namespace shape, as the spike MACRO-E001 wrote it:

```rust
#[typestate(S)] pub struct Order<S> { .. }
// also emits:
#[doc(hidden)]
macro_rules! __morphstate_Order {
    ($($t:tt)*) => { ::morphstate::__transitions_with! { { /* struct tokens */ } $($t)* } };
}
#[doc(hidden)] pub(crate) use __morphstate_Order as Order;

#[transitions] impl Order<Cart> { .. }
// emits:
Order! { impl Order<Cart> { .. } }
```

The spike found it resolves through `use`, full paths, globs, `super::`, a `pub use` re-export and a struct in a function body, on Rust 1.85. The hard cases of this shape: the dependency must be named `morphstate`, since the callback names `::morphstate::`; an impl on a struct without `#[typestate]`, or through a type alias, gets rustc's "cannot find macro `Order`", which points at the right tokens but does not name morphstate; and the name `Order` is taken in the macro namespace of the struct's module.

The other shapes and their hard cases:

- Positional helpers per state parameter, as the old crate had, need no callback and allow any dependency name, but carry no field names and shift when a const parameter comes first.
- Helper traits with `on_unimplemented` give errors worded by morphstate and resolve across crates, but carry types, not field names or defaults.
- A public `#[macro_export]` macro per struct is reachable from anywhere as `crate::__morphstate_Order!`, but adds a public name at the crate root for each struct, and two structs of one name clash.
- One attribute on a module (`#[morphstate::machine] mod order { .. }`) sees the whole machine with no link, but the struct and every impl must sit in one inline module.
- A build script that parses `src/**/*.rs` with `syn` sees the whole crate before expansion, with no constraint on layout, but every user adds it and the macros then depend on files.

**Record.**

Point 8 of what went wrong in the session-2 briefing (EV-003): the old crate's helpers were chosen by position, so a const parameter before a state parameter shifted them, and their errors named generated items. The question came from the agent's batch of decisions on 2026-11-26 (commit 3ffc7ec), after nikessel handed the open questions of the sessions to the agent; the same day the spike MACRO-E001 checked how a macro-namespace link resolves, the one shape whose resolution was in doubt. nikessel said nothing on this question before it was decided.

- **Refers to:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states; [MACRO-E001](../areas/MACRO.md#macro-e001) Spike: linking an impl to its struct through the macro namespace; [MACRO-D003](../areas/MACRO.md#macro-d003) What holds the rule that the macros read only their input; [TRANS-D003](../areas/TRANS.md#trans-d003) How the body of a transition runs; [TRANS-D006](../areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes

**Question.** How should an impl with the `transitions` attribute find the fields, defaults and state lists of its struct?

- **Option** `build-script`: A build script that reads the source of the crate.
  - **Gains:** It sees every struct and impl of the crate before the macros run, with no constraint on module layout or naming.
  - **Costs:** Every user writes a build script, the source is parsed twice, and the macros then depend on files outside their input.
  - **Shape** (summary):

    ```rust
    // build.rs
    morphstate_build::scan("src/**/*.rs");
    ```

- **Option** `macro-export`: A public macro, exported at the root of the crate, for each struct.
  - **Gains:** A `#[macro_export]` macro is reachable from anywhere by `crate::__morphstate_Order!`, with no reliance on how the impl names the struct.
  - **Costs:** Each struct adds a public name at the root of the user's crate, visible to other crates and in conflict when two modules hold structs of one name.
  - **Shape** (summary):

    ```rust
    #[macro_export] #[doc(hidden)] macro_rules! __morphstate_Order { .. }
    ```

- **Option** `module`: One attribute on an inline module that holds the struct and its impls.
  - **Gains:** One macro call sees the whole machine, so it needs no link at all and could check or draw the machine as a whole.
  - **Costs:** The struct and every impl must sit in one inline module, and any change to it expands the whole module again.
  - **Shape** (summary):

    ```rust
    #[morphstate::machine]
    mod order { pub struct Order<S> {..} impl Order<Cart> {..} }
    ```

- **Option** `namespace`: A hidden macro, bound under the name of the struct in the macro namespace, gives the tokens of the struct to each impl.
  - **Gains:** Each impl sees the whole struct, found by the same path the impl uses for the struct, in any module, with no public macro and no file read.
  - **Costs:** The dependency must be named `morphstate`, the struct's name is taken in the macro namespace, and an impl on a struct without the attribute gets a rustc error that does not name morphstate.
  - **Shape** (summary):

    ```rust
    #[doc(hidden)] pub(crate) use __morphstate_Order as Order;   // then: Order! { impl Order<Cart> {..} }
    ```

- **Option** `positional`: Hidden helpers named by the position of each state parameter, as the old crate had.
  - **Gains:** A known shape with no callback macro: the impl calls helpers that the struct macro generated, and the dependency may have any name.
  - **Costs:** The impl learns no field names or defaults, a const parameter before a state parameter shifts positions, and errors name the generated helpers.
  - **Shape** (summary):

    ```rust
    Order::<_, _>::__morphstate_0(self, new_state)
    ```

- **Option** `trait-helpers`: Helpers as traits with an `on_unimplemented` attribute on each.
  - **Gains:** A missing or wrong helper gives an error worded by morphstate, and traits resolve across modules and crates.
  - **Costs:** Traits carry types, not tokens, so the impl still cannot see the field names, the defaults or the state lists.
  - **Shape** (summary):

    ```rust
    #[diagnostic::on_unimplemented(message = "`Order` has no `#[typestate]`")]
    trait __OrderRebuild<S> { .. }
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> The typestate attribute binds a hidden macro under the name of the struct, and the transitions attribute calls it to read the struct.

- **Chosen:** `namespace`. Because: Each impl then sees the field names, the defaults and the state lists, in any module, with no public macro and no file read.
- **Rejected:** `build-script`. Because: It reads files, which nikessel ruled out in session 1.
- **Rejected:** `macro-export`. Because: It is public, and it fills the root of the crate with a name for each struct.
- **Rejected:** `module`. Because: It forces one module on the author, and each change expands the whole module again.
- **Rejected:** `positional`. Because: The errors name the helpers, and with no field names a body cannot move the old data.
- **Rejected:** `trait-helpers`. Because: The errors are better, but the impl still cannot see the field names or the defaults.
- **Taken on behalf of:** nikessel (medium, review when event `second-user` fires): The mechanism is new to nikessel, it takes a name in the macro namespace, and it needs the dependency to keep its name.

</details>

### <a id="macro-d002"></a>MACRO-D002 Types the macros see only as tokens

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Grounds:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `absolute path`, `code`, `state`, `token`

**Summary.**

How the macros recognise `PhantomData`, `Result`, `Option` and states, which they see only as tokens, never as types. A wrong guess could make the generated code mean something other than what the author wrote.

**Overview.**

A proc macro runs before type checking, so `Result` in a signature is just an identifier: it may be `core::result::Result`, an alias such as `io::Result<T>`, or a user type of the same name. The old crate trusted the last segment of the path (EV-003, point 2 of what went wrong), so any type named `PhantomData` counted as a marker.

The macros must still guess, from tokens, which fields are markers (TYPE-D003), which bodies are fallible (TRANS-D002) and which states are the same (TRANS-D006). The question is what happens when the guess is wrong: whether the generated code then fails to compile, or compiles to something else, and which spellings an author may use.

**Detail.**

Three ways to act on the guess, for `-> Result<_, E>`:

- Recognise `Result` by its last segment, then emit absolute paths:
```rust
match body {
    ::core::result::Result::Ok(data)  => ::core::result::Result::Ok(Order { stage: data, ..moved }),
    ::core::result::Result::Err(e)    => ::core::result::Result::Err(e),
}
```
  A user type named `Result` would then fail to type-check in the generated code, with an error from rustc rather than from morphstate. `io::Result<_>` and `anyhow::Result<_>` are `core::result::Result` underneath and would type-check.
- Trust the last segment and emit the name as written: `Result::Ok(data)` then means whatever `Result` names at the impl, so a user type with `Ok` and `Err` variants could compile to code the author did not mean.
- Accept only the exact paths of core: the macro knows what it has, and refuses `io::Result<_>` with its own message.

Hard cases for every way: a type alias of `PhantomData` cannot be recognised from its tokens, so its field mentions a state parameter in a way TYPE-D003 rejects. A default of a state parameter resolves in the module of the impl, which may name another type; where generated code spells a default out, a line such as `let _: ::core::marker::PhantomData<Self> = ::core::marker::PhantomData::<Order<Cart, Unpaid>>;` would make a wrong spelling fail to compile.

**Record.**

Points 2 and 3 of what went wrong in the session-2 briefing (EV-003). The question came from the agent's batch of decisions on 2026-11-26 (commit 3ffc7ec); nikessel said nothing on it before it was decided.

- **Refers to:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states; [TYPE-D003](../areas/TYPE.md#type-d003) Which fields may name a state parameter; [TRANS-D006](../areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes

**Question.** How should the macros treat `PhantomData`, `Result`, `Option` and states, which they see only as tokens?

- **Option** `absolute-paths`: Recognise by the last segment of the path, then name the real item of core by an absolute path.
  - **Gains:** Any spelling that is the real type underneath works, aliases included, and a wrong guess fails to compile instead of meaning something else.
  - **Costs:** A wrong guess surfaces as a type error in generated code, which is less clear than a message from the macro, and an alias of `PhantomData` is not recognised.
  - **Shape** (summary):

    ```rust
    ::core::result::Result::Ok(data) => ..
    ```

- **Option** `last-segment`: Trust the last segment of the path, as the old crate did.
  - **Gains:** The simplest rule, and generated code may use the names as the author wrote them, so every alias works.
  - **Costs:** A user type named `Result` or `PhantomData` is taken for core's, and the code may compile to behaviour the author did not mean.
  - **Shape** (summary):

    ```rust
    Result::Ok(data) => ..   // whatever `Result` names here
    ```

- **Option** `refuse-aliases`: Accept only the exact paths of core.
  - **Gains:** No guess at all: the macro knows exactly what each type is, and the error for anything else is its own.
  - **Costs:** Authors must write `core::result::Result<_, E>` or the bare name, and common aliases such as `io::Result<_>` are refused.
  - **Shape** (summary):

    ```text
    error: write `Result<_, E>`, not the alias `io::Result<_>`
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> The macros recognise `PhantomData`, `Result`, `Option` and states by their tokens, and the generated code names each by an absolute path.

- **Chosen:** `absolute-paths`. Because: A wrong guess then fails to compile and never compiles to other behaviour, and aliases such as `io::Result` still work.
- **Rejected:** `last-segment`. Because: A type of the same name from another crate compiles to code that means something else.
- **Rejected:** `refuse-aliases`. Because: Common aliases such as `io::Result` would be refused for no gain.
- **Taken on behalf of:** nikessel (high/likely, review when event `second-user` fires): It keeps the convenience nikessel had and closes the gap the session-2 briefing listed.

</details>

### <a id="macro-d003"></a>MACRO-D003 What holds the rule that the macros read only their input

> The macros read nothing but their input, which Clippy holds through its `disallowed_methods` lint, with a `dylint` lint only where Clippy cannot.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-05 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Grounds:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)
- **Terms:** `Clippy`, `lint`

**Summary.**

What enforces the rule that the macros read nothing but the tokens they are given: stock Clippy, or a lint of morphstate's own. The rule keeps expansion repeatable and free of hidden inputs.

**Overview.**

A proc macro runs as ordinary code inside the compiler and can read files, the environment, the network or a clock, or keep state in a static between calls. Any of these makes an expansion depend on more than its input.

Clippy's `disallowed_methods`, `disallowed_types` and `disallowed_macros` lints, set up in `clippy.toml`, refuse named paths in the crate's own code. `dylint` runs lints a project writes itself, which can express rules Clippy's lists cannot, at the cost of a lint crate to keep. Neither sees inside dependencies; `proc-macro2`, `quote` and `syn` read nothing during expansion.

**Detail.**

```toml
# clippy.toml
disallowed-methods = [{ path = "std::fs::read", reason = "a macro reads only its input" }]
disallowed-types   = [{ path = "std::sync::Mutex", reason = "a macro keeps no state" }]
disallowed-macros  = [{ path = "std::thread_local", reason = "a macro keeps no state" }]
```

A list names paths, so a call it misses is allowed; the lists cover `std::fs`, `std::env`, `std::process`, `std::net`, the clocks, `std::sync`, `std::cell` and the `include_*` macros.

**Record.**

In session 1 (EV-002, Review of the needs, last point) nikessel ruled that the rule is enforced by stock Clippy if Clippy can, and by a `dylint` lint only if it cannot. Session 1 also gives that the macros read no clock and keep no state (Core dimensions). The decision transcribes that ruling.

- **Refers to:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)
- **Quotes** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23): "The rule that the macros read only the code they are given is enforced by stock Clippy if Clippy can (its `disallowed_methods` lint, set up in `clippy.toml`), and by a dylint lint only if it can not."

**Question.** What should hold the rule that the macros read only their input?

- **Option** `clippy`: Clippy alone, with `disallowed_methods` and `disallowed_types` set up in `clippy.toml`.
  - **Gains:** No extra tool or crate: the lists sit in `clippy.toml`, run with the usual Clippy pass, and any contributor can read them.
  - **Costs:** A list catches only the paths it names, so a new way to read a file or keep state passes until someone adds it.
  - **Shape** (summary):

    ```toml
    disallowed-methods = [{ path = "std::fs::read", reason = "a macro reads only its input" }]
    ```

- **Option** `dylint`: A `dylint` lint of its own as the first means.
  - **Gains:** A lint written for the rule can refuse whole modules or any call with a side effect, not just named paths.
  - **Costs:** A lint crate to write and keep in step with the compiler's internals, and a tool every contributor must install.

- **Chosen:** `clippy`. Because: nikessel ruled it so in session 1.
- **Rejected:** `dylint`. Because: nikessel ruled that `dylint` is used only where Clippy cannot hold the rule.

## Reports

### <a id="macro-e001"></a>MACRO-E001 Spike: linking an impl to its struct through the macro namespace

[namespace-link-spike.md](../../areas/MACRO/reports/namespace-link-spike.md)

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Grade:** high/very_likely, review when event `second-user` fires
- **Content reviewed at:** `e3ef7df23220`

**Summary.**

A spike that tested whether the `typestate` macro can hand the struct's tokens to every impl through a hidden macro bound under the struct's name in the macro namespace.

**Overview.**

Run on 2026-11-26 in a scratch workspace, with the full macro source in the report so it can be rebuilt. It tried the link through `use`, full paths, globs, `super::`, re-exports and a struct in a function body. MACRO-D001 and MACRO-R001 rest on it.

- **Refers to:** [MACRO-D001](../areas/MACRO.md#macro-d001) How an impl reads its struct

## Retired

- <a id="macro-s001"></a>MACRO-S001 Link an impl to its struct through the macro namespace: retired 2026-11-26 (finished)
