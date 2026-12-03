# MACRO: How the macros read code and meet

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

How the macros read the code they are given, and how the macro on an impl learns the struct it belongs to; not what the generated methods do.

- **Risk:** medium
- **May depend on:** [CRATE](../areas/CRATE.md) The crate
- **Autonomy:** default autonomous, ceiling autonomous
- **Deferred:** build until when event `code-pr` fires: The code comes in its own pull request on top of this spec, so that the spec is reviewed first.
- **Deferred:** review until when event `first-release` fires: The deferred build landed with the code pull request, which nikessel went over and merged, so the area is next checked when morphstate is published.

## Requirements

### <a id="macro-r001"></a>MACRO-R001 An impl may be in any module

> morphstate SHALL accept an impl with the transitions attribute in any module of the crate of its typestate type.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [MACRO-D001](../areas/MACRO.md#macro-d001) Link an impl to its struct through the macro namespace; [MACRO-E001](../areas/MACRO.md#macro-e001) Spike: linking an impl to its struct through the macro namespace
- **Terms:** `impl`, `module`, `transitions attribute`, `typestate type`
- **Implemented in:** `src/typestate.rs::hidden_macro`, `src/transitions.rs::expand`
- **Enforced in:** test: `tests/shared/checks.rs::a_state_parameter_not_named_keeps_its_state`
- **Code mode:** autonomous

### <a id="macro-r002"></a>MACRO-R002 Generated code names items by absolute path

> morphstate SHALL give generated code an absolute path for each item that the input does not name.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (a lint cannot tell an absolute path from a relative one in generated tokens, so snapshots of the expansion show it)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Cites:** [MACRO-D002](../areas/MACRO.md#macro-d002) Guesses from tokens are confirmed by the compiler
- **Terms:** `absolute path`, `code`
- **Implemented in:** `src/transition.rs::build`, `src/transition.rs::literal`, `src/typestate.rs::hidden_macro`
- **Enforced in:** test: `tests/ui/pass/names_of_the_user.rs`
- **Code mode:** autonomous

### <a id="macro-r003"></a>MACRO-R003 Macros read only their input

> morphstate SHALL read nothing but the tokens that each macro is given.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** cheap
- **Enforced by:** analysis (Rust cannot forbid a call at the type level, so Clippy refuses the calls that read files and the environment)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Cites:** [MACRO-D003](../areas/MACRO.md#macro-d003) Macros read only their input, held by Clippy; [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)
- **Terms:** `token`
- **Implemented in:** `src/lib.rs:274-332`
- **Enforced in:** analysis: `Cargo.toml::lints::clippy::disallowed_methods`, analysis: `Cargo.toml::lints::clippy::disallowed_macros`
- **Code mode:** autonomous

### <a id="macro-r004"></a>MACRO-R004 Macros keep no state

> morphstate SHALL keep no state from one macro call to the next.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** analysis (Rust cannot forbid a static at the type level, so Clippy refuses the types and macros that keep state)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Cites:** [MACRO-D003](../areas/MACRO.md#macro-d003) Macros read only their input, held by Clippy; [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)
- **Terms:** `state`
- **Implemented in:** `src/lib.rs:274-332`
- **Enforced in:** analysis: `Cargo.toml::lints::clippy::disallowed_types`, analysis: `Cargo.toml::lints::clippy::disallowed_macros`
- **Code mode:** autonomous

### <a id="macro-r005"></a>MACRO-R005 The documentation names the dependency

> morphstate SHALL state in its documentation that its macros work only where a crate depends on it by the name morphstate.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** inspection (only a reader can tell what the documentation says)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [MACRO-D001](../areas/MACRO.md#macro-d001) Link an impl to its struct through the macro namespace
- **Terms:** `state`
- **Implemented in:** `README.md:63-64`, `src/lib.rs:74-84`
- **Enforced in:** inspection: `src/lib.rs:74-84`
- **Code mode:** autonomous

## Decisions

### <a id="macro-d001"></a>MACRO-D001 Link an impl to its struct through the macro namespace

> The typestate attribute binds a hidden macro under the name of the struct, and the transitions attribute calls it to read the struct.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `namespace`: A hidden macro, bound under the name of the struct in the macro namespace, gives the tokens of the struct to each impl. Because: Each impl then sees the field names, the defaults and the state lists, in any module, with no public macro and no file read.
- **Rejected:** `build-script`: A build script that reads the source of the crate. Because: It reads files, which nikessel ruled out in session 1.
- **Rejected:** `macro-export`: A public macro, exported at the root of the crate, for each struct. Because: It is public, and it fills the root of the crate with a name for each struct.
- **Rejected:** `module`: One attribute on an inline module that holds the struct and its impls. Because: It forces one module on the author, and each change expands the whole module again.
- **Rejected:** `positional`: Hidden helpers named by the position of each state parameter, as the old crate had. Because: The errors name the helpers, and with no field names a body cannot move the old data.
- **Rejected:** `trait-helpers`: Helpers as traits with an `on_unimplemented` attribute on each. Because: The errors are better, but the impl still cannot see the field names or the defaults.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states; [MACRO-E001](../areas/MACRO.md#macro-e001) Spike: linking an impl to its struct through the macro namespace
- **Terms:** `struct`, `transitions attribute`, `typestate attribute`
- **Taken on behalf of:** nikessel (medium, review when event `first-release` fires): The mechanism is new to nikessel, it takes a name in the macro namespace, and it needs the dependency to keep its name.

An attribute macro sees only the item it is on, so `#[transitions]` cannot see the struct's fields, defaults or lists. The old crate generated helpers per state parameter, chosen by position (EV-003, the session-2 briefing, point 8 of what went wrong); they made a const parameter before a state parameter shift positions, gave errors that name generated items, and gave no field names, so a body could not move the old state's data (needed by TRANS-D003). Chosen shape, proven by the spike (MACRO-E001): `#[typestate] pub struct Order<S> {..}` also emits `#[doc(hidden)] macro_rules! __morphstate_Order { ($($t:tt)*) => { ::morphstate::__transitions_with! { { <struct tokens> } $($t)* } } }` and `#[doc(hidden)] pub(crate) use __morphstate_Order as Order;`. Then `#[transitions] impl Order<Cart> {..}` emits `Order! { impl Order<Cart> {..} }`, resolved by the same path the impl used for the struct. It works through `use`, full paths, globs, `super::`, a `pub use` re-export, a struct in a function body, and from Rust 1.85. Costs: (1) the dependency must be named `morphstate`, since the macro_rules calls `::morphstate::__transitions_with!`; (2) an impl on a struct without `#[typestate]`, or through a type alias, gets rustc's "cannot find macro `Order` in this scope ... it is a struct, not a macro", which points at the right tokens but does not name morphstate; (3) the name is taken in the struct's module in the macro namespace, and the documentation must say that the dependency keeps its name. `#[transitions]` on a trait impl is rejected, since a trait impl cannot hold a method that its trait does not declare. Option code shapes: the module option is `#[morphstate::machine] mod order { struct Order<S>..; impl Order<Cart>.. }`; the build script parses `src/**/*.rs` with syn. Lock-in costly: the user-facing syntax does not depend on it, but the generated items and the callback's input format do.


### <a id="macro-d002"></a>MACRO-D002 Guesses from tokens are confirmed by the compiler

> The macros recognise `PhantomData`, `Result`, `Option` and states by their tokens, and the generated code names each by an absolute path.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `absolute-paths`: Recognise by the last segment of the path, then name the real item of core by an absolute path. Because: A wrong guess then fails to compile and never compiles to other behaviour, and aliases such as `io::Result` still work.
- **Rejected:** `last-segment`: Trust the last segment of the path, as the old crate did. Because: A type of the same name from another crate compiles to code that means something else.
- **Rejected:** `refuse-aliases`: Accept only the exact paths of core. Because: Common aliases such as `io::Result` would be refused for no gain.
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `absolute path`, `code`, `state`, `token`
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): It keeps the convenience nikessel had and closes the gap the session-2 briefing listed.

A macro sees tokens, not types. The old crate recognised `PhantomData` and `Result` by the last path segment (EV-003, point 2 of what went wrong), so another type named `PhantomData` would be treated as a marker field. The rule here keeps the recognition by tokens but makes every generated use name the real item: a marker field is rebuilt as `::core::marker::PhantomData`, and a fallible body is matched with `::core::result::Result::Ok(..)` / `Err(..)` and `::core::option::Option::Some(..)` / `None`. If the guess was wrong (a user type named `Result`), the match does not type-check and the build fails at that tokens' span. Aliases that are `core::result::Result` underneath (`io::Result<_>`, `anyhow::Result<_>`) type-check and work. A type alias of `PhantomData` is not recognised; its field then names a state parameter in a way TYPE-D003 rejects, with a message that says to write `PhantomData` itself. States are compared by their spelling (TRANS-D006). The default of a state parameter travels through the hidden macro of MACRO-D001 and resolves in the module of the impl, which may name a different type. So a default that a transition leaves unchanged is left out of the generated type, for the compiler to fill in, and where the generated code must spell a default out, it adds `let _: ::core::marker::PhantomData<Self> = ::core::marker::PhantomData::<Order<Cart, Unpaid>>;`, which fails to compile if the spelling names another type.


### <a id="macro-d003"></a>MACRO-D003 Macros read only their input, held by Clippy

> The macros read nothing but their input, which Clippy holds through its `disallowed_methods` lint, with a `dylint` lint only where Clippy cannot.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `clippy`: Clippy alone, with `disallowed_methods` and `disallowed_types` set up in `clippy.toml`. Because: nikessel ruled it so in session 1.
- **Rejected:** `dylint`: A `dylint` lint of its own as the first means. Because: nikessel ruled that `dylint` is used only where Clippy cannot hold the rule.
- **Lock-in:** cheap
- **Grounds:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)
- **Terms:** `Clippy`

Transcribed from nikessel's own ruling in session 1 (EV-002, Review of the needs, last point): the rule that the macros read only the code they are given is enforced by stock Clippy if Clippy can (its `disallowed_methods` lint, set up in `clippy.toml`), and by a dylint lint only if it can not. Written at facts_only, with no on_behalf, because the choice is nikessel's and not the agent's. The plan for the lists: `disallowed_methods` and `disallowed_types` cover `std::fs`, `std::env`, `std::process`, `std::net` and `std::time::SystemTime::now`; `include_str!` and `include_bytes!` are not used in the crate (a proc macro cannot use them on user files anyway). Session 1 (EV-002, Core dimensions) also gives that the macros read no clock and keep no state; the same lists hold it, with `disallowed_types` for `std::sync` and `std::cell` and `disallowed_macros` for `thread_local`. Clippy sees morphstate's own code only; its dependencies `proc-macro2`, `quote` and `syn` read nothing during expansion.


## Reports

### <a id="macro-e001"></a>MACRO-E001 Spike: linking an impl to its struct through the macro namespace

[namespace-link-spike.md](../../areas/MACRO/reports/namespace-link-spike.md)

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Grade:** high/very_likely, review when event `first-release` fires
- **Content reviewed at:** `6d05f47a38a8`

## Retired

- <a id="macro-s001"></a>MACRO-S001 Link an impl to its struct through the macro namespace: retired 2026-11-26 (finished)
