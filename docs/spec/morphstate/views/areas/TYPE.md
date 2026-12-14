# TYPE: The typestate type

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

What the typestate attribute accepts on a struct and generates for it: state parameters, fields, state lists and the shapes of the struct; not the transitions.

- **Risk:** medium
- **May depend on:** [CRATE](../areas/CRATE.md) The crate, [MACRO](../areas/MACRO.md) How the macros read code and meet
- **Autonomy:** ceiling autonomous
- **Deferred:** review until when event `second-user` fires: Every item of the area was reviewed when 0.1.0 was published, with no change, so the area is next looked at as a whole when a second user brings new information.

## Requirements

### <a id="type-r001"></a>TYPE-R001 The attribute names the state parameters

> morphstate SHALL treat each type parameter that the typestate attribute names as a state parameter of the struct.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Also refines:** [NEED-004](../needs.md#need-004) Several independent states, because the attribute can name several state parameters
- **Cites:** [TYPE-D001](../areas/TYPE.md#type-d001) How the state parameters are declared
- **Terms:** `state parameter`, `struct`, `type parameter`, `typestate attribute`
- **Implemented in:** `src/machine.rs::<Machine>::read_struct` (autonomous), `src/machine.rs::<Machine>::read` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::several_state_parameters_change_from_one_tuple` (autonomous), test: `tests/ui/fail/no_state_parameter.rs` (autonomous)

**Summary.**

The macros must know which type parameters are states before they can generate a transition; the author says so in the attribute (TYPE-D001).

**Overview.**

It covers each name in `#[typestate(S, P: Stage in [..])]`, any number of them (NEED-004). A name that is no type parameter of the struct is TYPE-R013. A sample with two state parameters checks both change from one transition.

**Record.**

Drafted with the requirements of every area on 2026-11-26 (commit 935cd3e), from TYPE-D001.

### <a id="type-r002"></a>TYPE-R002 Other generic parameters pass through

> morphstate SHALL pass each generic parameter of a typestate type that is not a state parameter through unchanged.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TYPE-D001](../areas/TYPE.md#type-d001) How the state parameters are declared
- **Terms:** `generic parameter`, `state parameter`, `typestate type`
- **Implemented in:** `src/typestate.rs::generate` (autonomous), `src/transition.rs::<Impl<'a>>::new` (autonomous), `src/tokens.rs::name_elided_lifetimes` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::states_of_any_type` (autonomous), test: `tests/shared/checks.rs::an_impl_may_elide_its_lifetimes` (autonomous)

**Summary.**

A typestate type may need generic parameters of its own, and they must survive every change of state as written (TYPE-D001).

**Overview.**

It covers type parameters not named in the attribute, lifetimes and const parameters, with their bounds, defaults and positions. An impl may also elide the struct's lifetimes. The shared test machines carry a lifetime, a const parameter and an ordinary type parameter through transitions.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TYPE-D001; point 8 of the session-2 briefing (EV-003) found the old crate's helpers broke when a const parameter came first.

### <a id="type-r003"></a>TYPE-R003 The data field of a state parameter

> morphstate SHALL treat a field whose type is a state parameter as the data field of that state parameter.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-002](../needs.md#need-002) Data held by its state
- **Cites:** [TYPE-D002](../areas/TYPE.md#type-d002) Where the data of a state lives; [TYPE-D003](../areas/TYPE.md#type-d003) Which fields may name a state parameter
- **Terms:** `data field`, `state parameter`
- **Implemented in:** `src/machine.rs::field_role` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::the_new_data_goes_into_the_data_field` (autonomous)

**Summary.**

The data of the current state has to live somewhere the author can read; TYPE-D002 puts it in the field whose type is the state parameter (NEED-002).

**Overview.**

It covers a field whose whole type is a state parameter, as `stage: S` or `.1` of a tuple struct. A state parameter with only a marker field has no data field. What a change of state puts there is TRANS-R003.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TYPE-D002 and TYPE-D003.

### <a id="type-r004"></a>TYPE-R004 Two data fields for one state parameter are rejected

> IF two fields of a typestate type have the same state parameter as their type, THEN morphstate SHALL reject the struct.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-002](../needs.md#need-002) Data held by its state
- **Also refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong, because the mistake is reported as a compile error
- **Cites:** [TYPE-D002](../areas/TYPE.md#type-d002) Where the data of a state lives
- **Terms:** `state parameter`, `struct`, `typestate type`
- **Implemented in:** `src/machine.rs::<Machine>::read_struct` (autonomous)
- **Enforced in:** test: `tests/ui/fail/two_data_fields.rs` (autonomous)

**Summary.**

With two fields typed `S`, a change of state would have no rule for which gets the new data, so the struct is refused with a message (TYPE-D002).

**Overview.**

It covers two fields of the same state parameter; fields of two different state parameters are fine. The error is at the second field.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TYPE-D002; the old crate had the same rule (EV-003).

### <a id="type-r005"></a>TYPE-R005 Other uses of a state parameter in a field are rejected

> IF the type of a field names a state parameter and is neither that state parameter nor a PhantomData, THEN morphstate SHALL reject the field.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Also refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong, because the mistake is reported as a compile error
- **Cites:** [MACRO-D002](../areas/MACRO.md#macro-d002) Types the macros see only as tokens; [TYPE-D003](../areas/TYPE.md#type-d003) Which fields may name a state parameter
- **Terms:** `PhantomData`, `state parameter`
- **Implemented in:** `src/machine.rs::rejected_mention` (autonomous), `src/tokens.rs::mentions` (autonomous)
- **Enforced in:** test: `tests/ui/fail/state_inside_another_type.rs` (autonomous)

**Summary.**

A field such as `Option<S>` cannot be rebuilt for a new state, so the macro rejects it at the field with the fix, before generated code fails (TYPE-D003).

**Overview.**

It covers any field type that names a state parameter other than the parameter itself or a `PhantomData`, such as `Vec<S>`, `Box<S>`, `&S` or `(S, u8)`. The message says to put the wrapper inside the state type. A type alias of `PhantomData` is not recognised from its tokens (MACRO-D002), so a field of that type that names a state parameter gets the same error.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TYPE-D003 and MACRO-D002.

### <a id="type-r006"></a>TYPE-R006 A state list generates a trait

> WHERE a state parameter has a state list, morphstate SHALL generate a trait that each listed state implements.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TYPE-D004](../areas/TYPE.md#type-d004) Whether the set of states can be closed
- **Terms:** `state`, `state list`, `state parameter`, `trait`
- **Implemented in:** `src/typestate.rs::state_lists` (autonomous)
- **Enforced in:** test: `tests/ui/fail/unlisted_state.rs` (autonomous)

**Summary.**

A state list needs a type-level form for the compiler to check it; a trait implemented by exactly the listed states is that form (TYPE-D004).

**Overview.**

It covers `S: Stage in [Cart, Placed]`: a trait `Stage` with an impl for each listed state, including generic states such as `Tagged<u8>`. A state parameter without a list gets no trait. Sealing, the bound and visibility are TYPE-R007 to TYPE-R009.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TYPE-D004.

### <a id="type-r007"></a>TYPE-R007 The trait of a state list is sealed

> WHERE a state parameter has a state list, morphstate SHALL keep other crates from implementing the trait of the list.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Cites:** [TYPE-D004](../areas/TYPE.md#type-d004) Whether the set of states can be closed
- **Terms:** `state list`, `state parameter`, `trait`
- **Implemented in:** `src/typestate.rs::state_lists` (autonomous)
- **Enforced in:** test: `tests/ui/fail/sealed.rs` (autonomous)

**Summary.**

A list another crate can extend no longer closes the set, so wrong-state code could compile in a downstream crate (NEED-009, TYPE-D004).

**Overview.**

It covers other crates: the trait's supertrait lives in a hidden module named for the struct, which they cannot name. Inside the defining crate a child module can still implement it, as TYPE-D004 says; this requirement does not claim otherwise. A sample in another crate checks the impl fails.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TYPE-D004.

### <a id="type-r008"></a>TYPE-R008 The struct is bounded by the trait of its state list

> WHERE a state parameter has a state list, morphstate SHALL bound the state parameter in the struct by the trait of the list.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Cites:** [TYPE-D004](../areas/TYPE.md#type-d004) Whether the set of states can be closed
- **Terms:** `bound`, `state list`, `state parameter`, `struct`, `trait`
- **Implemented in:** `src/typestate.rs::generate` (autonomous)
- **Enforced in:** test: `tests/ui/fail/unlisted_state.rs` (autonomous)

**Summary.**

A list without the bound on the parameter restricts nothing, which the old crate left to the author to remember (TYPE-D004, NEED-009).

**Overview.**

It covers the struct's declaration: `struct Order<S>` becomes `struct Order<S: Stage>`, so `Order<Lost>` is an error naming the list (DIAG-R005). A generic impl must then repeat the bound, which the error's note says.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TYPE-D004; point 5 of what went wrong in the session-2 briefing (EV-003).

### <a id="type-r009"></a>TYPE-R009 The trait of a state list has the visibility of the struct

> morphstate SHALL give the trait of a state list the visibility of its typestate type.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TYPE-D004](../areas/TYPE.md#type-d004) Whether the set of states can be closed
- **Terms:** `state list`, `trait`, `typestate type`, `visibility`
- **Implemented in:** `src/typestate.rs::state_lists` (autonomous)
- **Enforced in:** test: `tests/ui/fail/private_trait.rs` (autonomous)

**Summary.**

Code that can name the typestate type must also name its list's trait to write a generic impl, and the trait should be no more public than the type (TYPE-D004).

**Overview.**

It covers the trait of each state list: `pub struct` gives `pub trait`, `pub(crate) struct` gives `pub(crate) trait`. A sample checks a private struct's trait is not reachable from outside its module.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TYPE-D004.

### <a id="type-r010"></a>TYPE-R010 Tuple structs

> morphstate SHALL accept a tuple struct as a typestate type.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TYPE-D007](../areas/TYPE.md#type-d007) Which struct shapes are accepted
- **Terms:** `tuple struct`, `typestate type`
- **Implemented in:** `src/machine.rs::<Machine>::read_struct` (autonomous), `src/transition.rs::literal` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::tuple_structs` (autonomous)

**Summary.**

nikessel ruled in session 1 that tuple structs are supported (TYPE-D007).

**Overview.**

It covers tuple structs with at least one field: the data field is found by its type, a transition rebuilds the struct by position, and every other rule is the same as for named fields.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from nikessel's session-1 ruling (EV-002, Not for) and TYPE-D007.

### <a id="type-r011"></a>TYPE-R011 Other items are rejected

> IF the typestate attribute is on an item other than a struct with fields, THEN morphstate SHALL reject the item.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [WONT-006](../needs.md#wont-006) No enum as a typestate type
- **Also refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong, because the mistake is reported as a compile error
- **Cites:** [TYPE-D007](../areas/TYPE.md#type-d007) Which struct shapes are accepted
- **Terms:** `struct`, `typestate attribute`
- **Implemented in:** `src/machine.rs::<Machine>::read` (autonomous)
- **Enforced in:** test: `tests/ui/fail/not_a_struct.rs` (autonomous)

**Summary.**

An enum is not a typestate type (WONT-006), and a unit struct or union cannot hold a state; refusing them with a message beats a confusing failure later.

**Overview.**

It covers enums, unions, unit structs and any other item under the attribute. The error is at the item and says what the attribute accepts.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TYPE-D007 and WONT-006.

### <a id="type-r012"></a>TYPE-R012 Any type is a state

> morphstate SHALL accept any type as a state.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-002](../needs.md#need-002) Data held by its state
- **Also refines:** [WONT-006](../needs.md#wont-006) No enum as a typestate type, because it accepts an enum as a state
- **Cites:** [TYPE-D006](../areas/TYPE.md#type-d006) What a state may be
- **Terms:** `state`
- **Implemented in:** `src/typestate.rs::impl_generics` (autonomous), `src/tokens.rs::lifetimes` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::states_of_any_type` (autonomous), test: `tests/shared/checks.rs::a_state_may_bind_lifetimes_of_its_own` (autonomous)

**Summary.**

States that hold their own data are morphstate's purpose (NEED-002), so the macro must not limit what a state is (TYPE-D006).

**Overview.**

A state may be a unit struct, a struct with data, a tuple struct, an enum, a generic type or a type with lifetimes, including one that binds lifetimes of its own. WONT-006 rules out only an enum as the typestate type itself.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TYPE-D006.

### <a id="type-r013"></a>TYPE-R013 A name that is not a type parameter is rejected

> IF the typestate attribute names something other than a type parameter of the struct, THEN morphstate SHALL reject the name.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TYPE-D001](../areas/TYPE.md#type-d001) How the state parameters are declared
- **Terms:** `struct`, `type parameter`, `typestate attribute`
- **Implemented in:** `src/machine.rs::<Machine>::read_struct` (autonomous)
- **Enforced in:** test: `tests/ui/fail/not_a_type_parameter.rs` (autonomous)

**Summary.**

A misspelled or missing state parameter should be an error at the name in the attribute, not a confusing error in generated code (NEED-008).

**Overview.**

It covers each name in the attribute that is not a type parameter of the struct, such as a lifetime, a const parameter or a typo. The error points at the name.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TYPE-D001; the old crate had the same rule (EV-003).

### <a id="type-r014"></a>TYPE-R014 Several typestate types in one module

> morphstate SHALL accept several typestate types in one module.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [MACRO-D001](../areas/MACRO.md#macro-d001) How an impl reads its struct; [TYPE-D004](../areas/TYPE.md#type-d004) Whether the set of states can be closed
- **Terms:** `module`, `typestate type`
- **Implemented in:** `src/typestate.rs::hidden_macro` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::several_typestate_types_in_one_module` (autonomous)

**Summary.**

Authors group related types in one module, and the hidden items morphstate generates for each must not clash (MACRO-D001, TYPE-D004).

**Overview.**

It covers the hidden macro of MACRO-D001 and the sealed module of TYPE-D004, both named for their struct. Two lists with the same trait name in one module still clash, which rustc reports (E0428). A sample module holds two typestate types with lists.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e). `state-shift` generates its markers in the enclosing module, so two of its machines in one module need different state names (EV-003).

## Decisions

### <a id="type-d001"></a>TYPE-D001 How the state parameters are declared

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** major
- **Lock:** not locked
- **Grounds:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `generic parameter`, `state parameter`, `typestate attribute`

**Summary.**

How an author says which generic parameters of a struct are its states, and whether the struct may have generic parameters that are not. It is the first thing an author writes, so it shapes every typestate type.

**Overview.**

A typestate type is a struct whose type parameters say which state a value is in, so that methods exist only in valid states (NEED-001). A state parameter is a type parameter that stands for a state; changing state means changing that parameter. NEED-004 asks for several independent state parameters on one struct.

A struct may also need type parameters of its own (the type of an id), lifetimes and const parameters, which must pass through every change of state unchanged. The declaration has to tell these apart from state parameters. The attribute's syntax is public, so a change later breaks users.

**Detail.**

The shapes, on one struct:

```rust
#[typestate(S, P)]                       // named in the attribute
struct Order<'a, T, S, P, const N: usize> { .. }

struct Order<#[state] S, #[state] P, T>  // marked on each parameter

#[typestate]                             // every type parameter is a state
struct Order<S, P> { .. }
```

Comparable crates (EV-003): `statum` takes the first generic parameter only; `state-shift` generates the state parameters itself; `typestate` allows one automaton per module. The old crate used the word "dimension" where this spec says state parameter.

**Record.**

Session-2 question 1 of the briefing (EV-003), which was written to put to nikessel before any options were shown. On 2026-11-26 nikessel handed the open questions of the sessions to the agent, and this one was decided in the agent's batch of that day (commit 3ffc7ec).

- **Refers to:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states

**Question.** How does an author say which parameters of the struct are state parameters?

- **Option** `every-type-parameter`: Every type parameter of the struct is a state parameter.
  - **Gains:** Nothing to name: `#[typestate]` alone, and no way for the list and the generics to disagree.
  - **Costs:** The struct can have no type parameter of its own, so a generic id or payload type needs a wrapper.
  - **Shape** (summary):

    ```rust
    #[typestate] struct Order<S, P> { .. }
    ```

- **Option** `named-in-attribute`: The attribute lists the state parameters by name.
  - **Gains:** The states are named at the top of the struct, any number of them, and every other generic parameter stays plain Rust.
  - **Costs:** Each name is written twice, once in the attribute and once in the generics, and a name that is not a parameter needs its own error.
  - **Shape** (summary):

    ```rust
    #[typestate(S, P)] struct Order<T, S, P> { .. }
    ```

- **Option** `one-parameter`: One state parameter only, as `statum` has.
  - **Gains:** The simplest model to explain and generate: one state, one data field, and transitions that change it.
  - **Costs:** Independent states, such as an order's stage and its payment, must be folded into one product state by hand.
  - **Shape** (summary):

    ```rust
    #[typestate] struct Order<S, T> { .. }   // S, the first, is the state
    ```

- **Option** `state-on-parameter`: An attribute on each state parameter, as in `struct Order<#[state] S>`.
  - **Gains:** The mark sits on the parameter itself, so the name is written once and cannot drift from the generics.
  - **Costs:** Attributes on generic parameters are rare in Rust code and crowd the generics list, where readers do not expect them.
  - **Shape** (summary):

    ```rust
    #[typestate] struct Order<#[state] S, #[state] P, T> { .. }
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> The typestate attribute names the state parameters, as in `typestate(S, P)`, and every other generic parameter passes through unchanged.

- **Chosen:** `named-in-attribute`. Because: It is what the old crate did, it reads at the top of the struct, and the other generic parameters stay plain Rust.
- **Rejected:** `every-type-parameter`. Because: The struct could then have no type parameter of its own, such as the type of an id.
- **Rejected:** `one-parameter`. Because: NEED-004 asks for several independent states at once.
- **Rejected:** `state-on-parameter`. Because: Attributes on generic parameters are rare and harder to read.
- **Taken on behalf of:** nikessel (high/likely, review when event `second-user` fires): It keeps nikessel's own design from the old crate, which the session-2 briefing found no fault with.

</details>

### <a id="type-d002"></a>TYPE-D002 Where the data of a state lives

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** major
- **Lock:** not locked
- **Grounds:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `code`, `state`, `state parameter`

**Summary.**

Where the data that exists only in one state is kept in the value, and how code reads it. States that hold their own data are what nikessel found missing in other crates (EV-002), so this is the core of morphstate's API.

**Overview.**

In session 1 nikessel said what they found lacking: states that hold the data existing only in that state, instead of optional fields on a shared struct (NEED-002). So each state type, such as `Placed { address }`, holds data, and the typestate type must hold a value of its current state somewhere.

The place can be a field the author declares, a field the macro adds, or methods the macro generates. The author's code reads that data in every method of that state, and it shows in the public API when the field is public. A state parameter used only through `PhantomData` holds no data in any state (TYPE-D003).

**Detail.**

```rust
pub struct Placed { pub address: String }

#[typestate(S)]
pub struct Order<S> { pub id: u64, pub stage: S }   // a field the author declares

// in state Placed:
let a = &order.stage.address;
```

A generated field (`statum`'s way) or accessors (`order.placed().address`) keep the struct as written free of the state, at the cost of a name the author did not choose. A field attribute (`#[state] stage: S`) marks the field explicitly. The hard case for every shape: two fields that both hold `S`, which no shape can rebuild without a rule for which gets the new data.

**Record.**

Session-2 question 2 of the briefing (EV-003), which was written to put to nikessel before any options were shown. On 2026-11-26 nikessel handed the open questions of the sessions to the agent, and this one was decided in the agent's batch of that day (commit 3ffc7ec).

- **Refers to:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23); [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states; [TYPE-D003](../areas/TYPE.md#type-d003) Which fields may name a state parameter

**Question.** Where does the data of a state live in the value, and how does code read it?

- **Option** `accessors`: Accessor methods generated for the data of each state.
  - **Gains:** The storage stays private, and each state gets a named method, so the API reads by state.
  - **Costs:** A method per state adds names to the API, and the macro must generate and document them.
  - **Shape** (summary):

    ```rust
    impl Order<Placed> { pub fn placed(&self) -> &Placed { .. } }
    ```

- **Option** `exact-field`: The field whose whole type is the state parameter holds the data, as `stage: S`, read as `order.stage.address`.
  - **Gains:** The author names the field and chooses its visibility, nothing is added to the struct, and reading the data is plain field access.
  - **Costs:** The rule hangs on the field's exact type, so `Option<S>` or `Box<S>` cannot be the data field and need an error of their own.
  - **Shape** (summary):

    ```rust
    pub struct Order<S> { pub stage: S }   // order.stage.address
    ```

- **Option** `field-attribute`: An attribute that marks the data field.
  - **Gains:** The data field is explicit in the source, and a reader does not need to know the rule about its type.
  - **Costs:** One more attribute to write, on a field whose type already says the same thing.
  - **Shape** (summary):

    ```rust
    pub struct Order<S> { #[state] pub stage: S }
    ```

- **Option** `generated-field`: A data field that the macro adds to the struct, as `statum` does.
  - **Gains:** The author writes only the fields shared by every state, and the data field is always there and always right.
  - **Costs:** The struct the author reads is not the struct that compiles, and the field's name and visibility are the macro's.
  - **Shape** (summary):

    ```rust
    struct Order<S> { id: u64 }   // + generated `pub state_data: S`
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> The data of a state lives in the one field whose type is exactly its state parameter, and code reads it through that field.

- **Chosen:** `exact-field`. Because: The author names the field and its visibility, nothing is generated in the struct, and it is what the old crate did.
- **Rejected:** `accessors`. Because: They add names to the API for what a field already gives.
- **Rejected:** `field-attribute`. Because: The type already says which field it is, so the mark adds nothing.
- **Rejected:** `generated-field`. Because: The author would no longer see the full struct, and the name of the field would be the macro's.
- **Taken on behalf of:** nikessel (high/likely, review when event `second-user` fires): It keeps nikessel's old design, and session 1 stressed that states hold their data.

</details>

### <a id="type-d003"></a>TYPE-D003 Which fields may name a state parameter

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Grounds:** [MACRO-D002](../areas/MACRO.md#macro-d002) Types the macros see only as tokens; [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `data field`, `marker field`, `state parameter`

**Summary.**

Which fields of a typestate type may name a state parameter, and what happens to each when the state changes. A field the macro cannot rebuild for the new state would lose data or fail to compile in generated code.

**Overview.**

A change of state builds a new value of the struct with another type in place of the state parameter, so every field that names that parameter must be rebuilt. Three kinds of field each have a rule a macro could follow: a data field whose whole type is the parameter (TYPE-D002), which gets the new state's data; a marker field, a `PhantomData<..>` that names the parameter, which can be made anew; and a plain field that names no state parameter, which moves unchanged.

Other fields, such as `Option<S>`, `Vec<S>`, `Box<S>`, `&S` or `(S, u8)`, need a rule of their own if they are accepted: an `Option<S>` could become `None`, a `Vec<S>` could be emptied, or the field could be refused. The old crate refused them (EV-003, How a field relates to a dimension, and point 1 of what went wrong). How `PhantomData` is recognised is MACRO-D002.

**Detail.**

```rust
#[typestate(S, P)]
struct Order<S, P> {
    id: u64,                               // plain: moved
    stage: S,                              // data: gets the new state
    _pay: PhantomData<fn() -> P>,          // marker: made anew when P changes
    history: Vec<S>,                       // ? no rule for Vec<Cart> -> Vec<Placed>
}
```

A state that holds optional data can write `Option` inside the state type (`struct Placed { note: Option<String> }`). A state parameter with neither a data nor a marker field is rejected by rustc as unused (E0392).

**Record.**

Session-2 question 3 of the briefing (EV-003), which was written to put to nikessel before any options were shown. On 2026-11-26 nikessel handed the open questions of the sessions to the agent, and this one was decided in the agent's batch of that day (commit 3ffc7ec).

- **Refers to:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states; [MACRO-D002](../areas/MACRO.md#macro-d002) Types the macros see only as tokens; [TYPE-D002](../areas/TYPE.md#type-d002) Where the data of a state lives

**Question.** Which fields may name a state parameter, and what happens to each on a change of state?

- **Option** `accept-wrapped`: Accept a field such as `Option<S>` or `Vec<S>` and rebuild it.
  - **Gains:** Authors may keep the field shapes they already use, such as an optional state or a list of past states.
  - **Costs:** The macro needs a rule for each wrapper, and `Option<Cart>` has no natural value in state `Placed`, so data is dropped or invented.
  - **Shape** (summary):

    ```rust
    maybe: Option<S>   // rebuilt as None?
    ```

- **Option** `default-unknown`: Rebuild any other field with `Default`.
  - **Gains:** Any field shape compiles, with one simple rule for everything that is not data, marker or plain.
  - **Costs:** A field's value silently resets on every change of state, with nothing in the source to show it.
  - **Shape** (summary):

    ```rust
    history: Default::default(),   // on every change
    ```

- **Option** `three-roles`: A data field gets the new data, a marker field is made anew, a plain field is moved unchanged, and anything else is an error.
  - **Gains:** Every field has a rule an author can predict, and a field without one is an error at that field with a fix.
  - **Costs:** Authors who want `Option<S>` or a history of states must restructure, by moving the wrapper inside the state type.
  - **Shape** (summary):

    ```text
    error: a field may hold `S` only as its whole type or inside `PhantomData`
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> Each field is a data field, a marker field or a plain field, and any other field that names a state parameter is rejected.

- **Chosen:** `three-roles`. Because: Only these three have a meaning when a state changes, so any other field would need a rule the author cannot see.
- **Rejected:** `accept-wrapped`. Because: A change of state cannot make an `Option` of the old state into one of the new state.
- **Rejected:** `default-unknown`. Because: It would drop data with nothing in the code to show it.
- **Taken on behalf of:** nikessel (medium, review when event `second-user` fires): It keeps the old rule, but point 1 of what went wrong may show that nikessel wanted wrapped fields.

</details>

### <a id="type-d004"></a>TYPE-D004 Whether the set of states can be closed

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** major
- **Lock:** not locked
- **Grounds:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `bound`, `state`, `state list`, `state parameter`, `trait`

**Summary.**

Whether an author can close the set of states a state parameter accepts, and against whom: other crates, or also the defining crate. An open set lets anyone add a state the author never planned for.

**Overview.**

A sealed trait is a public trait whose supertrait is private, so code that cannot name the supertrait cannot implement the trait. A state list such as `S: Stage in [Cart, Placed]` could generate such a trait for the listed states.

The old crate (EV-003, Sealing) generated the trait but left the bound `S: Stage` on the struct to the author, so a list without the bound restricted nothing (point 5 of what went wrong). Its seal was weak inside the defining crate, since a child module can name a private module (point 4); stable Rust has no way to hide an item from a crate's own child modules. It compared listed states as token strings, so `Idle` and `crate::Idle` counted as two (point 3).

What the list generates is public: its trait, the trait's visibility and the error for an unlisted state.

**Detail.**

A list could expand to:

```rust
#[doc(hidden)] mod __morphstate_sealed_Order { pub trait Stage {} }
#[diagnostic::on_unimplemented(message = "`{Self}` is not a state of `Order` that `S` lists", ..)]
pub trait Stage: __morphstate_sealed_Order::Stage {}
impl __morphstate_sealed_Order::Stage for Cart {}
impl Stage for Cart {}
// and, if the macro adds the bound:
pub struct Order<S: Stage> { .. }
```

Naming the hidden module after the struct lets several typestate types share a module. A state listed twice becomes two impls of one trait, which rustc rejects (E0119) whatever the spelling. A trait named like the struct, or two lists with one trait name, give rustc's E0428.

The hard case for an added bound: `impl<S> Order<S>` then fails unless it repeats `S: Stage`, so the error should say so. Inside the defining crate, a child module can still implement the hidden supertrait, but only by naming an item in a `__morphstate` module.

**Record.**

Session-2 question 4 of the briefing (EV-003), which was written to put to nikessel before any options were shown. On 2026-11-26 nikessel handed the open questions of the sessions to the agent, and this one was decided in the agent's batch of that day (commit 3ffc7ec).

- **Refers to:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states; [DIAG-D001](../areas/DIAG.md#diag-d001) How the macros report a mistake in their input

**Question.** Can an author close the set of states of a state parameter, and how?

- **Option** `author-bound`: Leave the bound to the author, as the old crate did.
  - **Gains:** The struct compiles exactly as written, and an author may leave a state parameter unbounded on purpose.
  - **Costs:** A list without the bound restricts nothing, and nothing warns the author that it does not.
  - **Shape** (summary):

    ```rust
    #[typestate(S: Stage in [Cart, Placed])] struct Order<S: Stage> { .. }
    ```

- **Option** `crate-sealing`: Claim sealing inside the crate as well.
  - **Gains:** The documentation could promise a closed set without a caveat, which is simpler to state.
  - **Costs:** Stable Rust cannot hide an item from a crate's child modules, so the promise would be false.
- **Option** `no-sealing`: No state lists; every state parameter is open.
  - **Gains:** Less syntax and no generated trait, and any type can be a state where the author wants it.
  - **Costs:** An author cannot close the set of states, so other crates can add states and generic code cannot list them.
- **Option** `seal-and-bound`: `S: Stage in [A, B]` generates the trait `Stage`, sealed against other crates, and bounds `S` by it.
  - **Gains:** The list does what it says with nothing more to write, other crates cannot add a state, and the error for an unlisted state can name the list.
  - **Costs:** Every generic impl must repeat the bound, and the seal holds against other crates only, not the crate's own modules.
  - **Shape** (summary):

    ```rust
    #[typestate(S: Stage in [Cart, Placed])] struct Order<S> { .. }   // becomes Order<S: Stage>
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> A state list generates a sealed trait that each listed state implements, and the macro adds the bound of that trait to the state parameter.

- **Chosen:** `seal-and-bound`. Because: It keeps the old syntax, and the list then does what it says with no bound to forget.
- **Rejected:** `author-bound`. Because: A list without the bound restricts nothing, and nothing warns the author.
- **Rejected:** `crate-sealing`. Because: Stable Rust cannot hide an item from the child modules of a crate, so the claim would be false.
- **Rejected:** `no-sealing`. Because: An author could not close the set of states, which other crates could then grow.
- **Taken on behalf of:** nikessel (medium, review when event `second-user` fires): Adding the bound changes how a list behaves from the old crate, and nikessel may have left it out on purpose.

</details>

### <a id="type-d005"></a>TYPE-D005 How the first value is made

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Grounds:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `author`, `state`

**Summary.**

How the first value of a typestate type is made: whether there is a start state, and whether code may build a value in any state. It decides who controls where a value's life begins.

**Overview.**

Point 7 of what went wrong in the old crate (EV-003): code that can see the fields can build a value in any combination of states, skipping the transitions. That is plain Rust for any struct whose fields the code can see.

A default on a state parameter (`S = Cart`) is plain Rust; TRANS-D006 reads it to find the old state. Comparable crates (EV-003): `statum` generates a builder for a state the caller names; `state-shift` makes the start state the default of each parameter; `typestate` infers a start state from a function that takes no `self`.

**Detail.**

```rust
#[typestate(S)]
pub struct Order<S = Cart> { id: u64, stage: S }   // private fields

impl Order<Cart> {
    pub fn new(id: u64) -> Self { Order { id, stage: Cart } }   // the only way in from outside
}
```

The hard cases: private fields stop other modules from building a value, but not the module itself, and a type with public fields can be built in any state by anyone; a start state with data, such as `Placed { address }`, gives a generated constructor no value to fill in; a start marker in the attribute (`#[typestate(S, start = Cart)]`) is seen by the macros, but not by a struct literal elsewhere in the module.

**Record.**

Session-2 question 5 of the briefing (EV-003), which was written to put to nikessel before any options were shown. On 2026-11-26 nikessel handed the open questions of the sessions to the agent, and this one was decided in the agent's batch of that day (commit 3ffc7ec).

- **Refers to:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states; [TRANS-D006](../areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes

**Question.** How is the first value made: is there a start state, and may code build a value in any state?

- **Option** `author-builds`: The first value is a struct literal or a constructor that the author writes.
  - **Gains:** No new syntax, and the author decides with field visibility who may build a value in which state.
  - **Costs:** Every author writes their own constructor, and a type with public fields can be built in any state.
  - **Shape** (summary):

    ```rust
    impl Order<Cart> { pub fn new(id: u64) -> Self { Order { id, stage: Cart } } }
    ```

- **Option** `builder`: A builder for the first value, as `statum` has.
  - **Gains:** Callers fill fields by name in any order, and the builder can be generated for every state.
  - **Costs:** A second generated API beside the transitions, of the kind that builder crates already cover, and WONT-001 excludes builders that check fields.
  - **Shape** (summary):

    ```rust
    Order::builder().id(7).stage(Cart).build()
    ```

- **Option** `generated-new`: A constructor generated from the defaults of the state parameters.
  - **Gains:** A ready `new` for the common case, with the start state written once as the default.
  - **Costs:** It needs a value of each start state, so it works only for states with no data or with `Default`.
  - **Shape** (summary):

    ```rust
    struct Order<S = Cart>   // generates Order::<Cart>::new(id)
    ```

- **Option** `start-marker`: A start state named in the attribute, with a constructor only for it.
  - **Gains:** The start state is part of the declared machine, so docs and diagrams can show it.
  - **Costs:** Code that sees the fields can still build any state with a literal, so the marker states a rule it cannot enforce.
  - **Shape** (summary):

    ```rust
    #[typestate(S, start = Cart)]
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> morphstate generates no constructor and has no start state, so the author builds the first value and controls who may build it.

- **Chosen:** `author-builds`. Because: Field visibility already says who may build a value in a state, and it is what the old crate did.
- **Rejected:** `builder`. Because: WONT-001 rules out builders that check fields.
- **Rejected:** `generated-new`. Because: It needs data for each start state, which a default does not give.
- **Rejected:** `start-marker`. Because: Code that can see the fields can still build any state, so the marker would promise what it cannot hold.
- **Taken on behalf of:** nikessel (high/likely, review when event `second-user` fires): It keeps nikessel's old design, and WONT-001 already says no builders.

</details>

### <a id="type-d006"></a>TYPE-D006 What a state may be

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** major
- **Lock:** not locked
- **Grounds:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23); [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `author`, `state`

**Summary.**

What kinds of type may be a state: unit structs, structs with data, enums, generic types, types with lifetimes, or only markers the macro generates. It decides how much data a state can hold and how states are written.

**Overview.**

A state is the type a state parameter takes in a given value, such as `Cart` in `Order<Cart>`. Session 1 (EV-002) made states that hold their own data the point of morphstate, and WONT-006 excludes an enum only as the typestate type itself, not as a state.

The macro sees a state as tokens, so a generic state (`Tagged<u8>`) or one with a lifetime (`Borrowed<'a>`) is a token tree like any other; a lifetime in a state must be a lifetime parameter of the struct or the impl, which is plain Rust. Lifetimes and const parameters of the struct pass through (TYPE-D001). Comparable crates (EV-003): `state-shift` generates unit markers from a list of names, so its states hold no data; `statum` turns enum variants into structs. Narrowing what a state may be later breaks users.

**Detail.**

```rust
struct Cart;                         // unit
struct Placed { address: String }    // data
struct Paid(u64);                    // tuple
enum Outcome { Won, Lost }           // enum
struct Tagged<T>(T);                 // generic
struct Borrowed<'a>(&'a str);        // lifetime

#[typestate(S)] struct Order<'a, S> { stage: S, note: &'a str }
impl<'a> Order<'a, Borrowed<'a>> { .. }
```

**Record.**

Session-2 question 6 of the briefing (EV-003), which was written to put to nikessel before any options were shown. On 2026-11-26 nikessel handed the open questions of the sessions to the agent, and this one was decided in the agent's batch of that day (commit 3ffc7ec).

- **Refers to:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23); [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states; [TYPE-D001](../areas/TYPE.md#type-d001) How the state parameters are declared

**Question.** What may a state be?

- **Option** `any-type`: Unit structs, structs, tuple structs, enums, generic types and types with lifetimes may all be states.
  - **Gains:** A state holds whatever data it needs in the shape the author chooses, and existing types can serve as states.
  - **Costs:** States are compared by spelling, so two paths to one generic type may count as two states, and the macro must handle every type shape.
  - **Shape** (summary):

    ```rust
    struct Placed { address: String }   enum Outcome { Won, Lost }   struct Tagged<T>(T);
    ```

- **Option** `generated-markers`: Unit marker types generated from a list of names, as `state-shift` does.
  - **Gains:** Less to write: the states come from one list, and their spelling is fixed, so comparing them is exact.
  - **Costs:** Markers hold no data, so the data of a state goes back to optional fields on the struct.
  - **Shape** (summary):

    ```rust
    #[typestate(states = [Cart, Placed, Shipped])]
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> A state may be any type the author writes, and morphstate generates no state types.

- **Chosen:** `any-type`. Because: States that hold data are what nikessel found missing elsewhere, and the author knows the types best.
- **Rejected:** `generated-markers`. Because: Markers hold no data, which is the gap that morphstate exists to fill.
- **Taken on behalf of:** nikessel (high/likely, review when event `second-user` fires): Session 1 said states hold their data, and the old crate already took any type.

</details>

### <a id="type-d007"></a>TYPE-D007 Which struct shapes are accepted

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** major
- **Lock:** not locked
- **Grounds:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)
- **Terms:** `struct`, `tuple struct`, `typestate attribute`

**Summary.**

Which items the typestate attribute accepts as a typestate type: structs with named fields, tuple structs, unit structs, or others. Session 1 settled part of it; the rest decides how the data field is found.

**Overview.**

In session 1 (EV-002, Not for) nikessel ruled that tuple structs are to be supported and that an enum is not a typestate type (WONT-006). The old crate accepted structs with named fields only (EV-003, Shapes).

In a tuple struct the data field has no name, so it must be found by its type, and a transition rebuilds the struct by position. A unit struct has no field to name a state parameter, which rustc rejects as an unused parameter anyway. A union is a struct-like item whose fields can only be moved out with `unsafe`, which NEED-010 and CRATE-R003 rule out of generated code.

**Detail.**

```rust
#[typestate(S)]
struct Order<S>(u64, S);          // the data field is .1, found by its type

// in state Placed:
let a = &order.1.address;
// a transition rebuilds by index:
Order(self.0, new_data)
```

**Record.**

Session-2 question 7 of the briefing (EV-003), which was written to put to nikessel before any options were shown. On 2026-11-26 nikessel handed the open questions of the sessions to the agent, and this one was decided in the agent's batch of that day (commit 3ffc7ec).

- **Refers to:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23); [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states

**Question.** Which struct shapes does the typestate attribute accept?

- **Option** `named-and-tuple`: Both struct shapes with fields, and the data field of a tuple struct is found by its type.
  - **Gains:** Authors who use newtype-like tuple structs can make them typestate types, with the same rules as named fields.
  - **Costs:** Two code paths for rebuilding the struct, and a tuple struct's data is read as `order.1`, which says less than a name.
  - **Shape** (summary):

    ```rust
    #[typestate(S)] struct Order<S>(u64, S);
    ```

- **Option** `named-only`: Only structs with named fields, as the old crate had.
  - **Gains:** One code path, and every data field has a name that documents it.
  - **Costs:** A tuple struct must be rewritten with named fields before it can be a typestate type.
- **Option** `unit`: Unit structs as well.
  - **Gains:** Every struct shape is accepted, so the attribute never refuses a struct.
  - **Costs:** A unit struct has no field, so its state parameter is unused, which rustc rejects, and it could hold no data.

<details><summary>The choice, which the owner has not seen yet</summary>

> The typestate attribute accepts structs with named fields and tuple structs, and it rejects other items.

- **Chosen:** `named-and-tuple`. Because: Session 1 ruled that tuple structs are supported and that an enum is not a typestate type.
- **Rejected:** `named-only`. Because: It goes against the ruling of session 1 on tuple structs.
- **Rejected:** `unit`. Because: A unit struct has no field to hold a state, so its states could hold no data.
- **Taken on behalf of:** nikessel (high/very_likely, review when event `second-user` fires): nikessel ruled it in session 1, and only the way to find the field is the agent's.

</details>

### <a id="type-d008"></a>TYPE-D008 An enum over all states of a value

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code
- **Terms:** `enum`, `state`

**Summary.**

Whether morphstate generates an "erased" enum that can hold a value in any combination of its states. It lets a value whose state is known only at run time be stored and matched, which typestate types otherwise cannot.

**Overview.**

A typestate value's state is part of its type, so `Order<Cart>` and `Order<Placed>` cannot share a `Vec` or a struct field. An erased enum has one variant per combination of listed states and converts to and from each, so code can store mixed values and match on them later.

The old crate generated one, capped at 64 variants (EV-001). It needs a closed state list for every state parameter (TYPE-D004). An erased enum holds a value's state as its variant, at run time; WONT-008 rules out a state machine at run time. Its variants could need a trait at run time, which would touch CRATE-D001.

**Detail.**

```rust
#[typestate(S: Stage in [Cart, Placed], erased)]
struct Order<S> { .. }
// generates:
enum OrderAny { Cart(Order<Cart>), Placed(Order<Placed>) }
impl From<Order<Cart>> for OrderAny { .. }
impl TryFrom<OrderAny> for Order<Cart> { .. }
```

The number of variants is the product of the list lengths, so two parameters of eight states each give 64.

**Record.**

Not one of the session-2 questions: the briefing (EV-003) left the erased enum to a later session. It was decided in the agent's batch of 2026-11-26 (commit 3ffc7ec), after nikessel handed the open questions to the agent. nikessel built the feature in the old crate and said nothing on it in this spec before it was decided.

- **Refers to:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states; [TYPE-D004](../areas/TYPE.md#type-d004) Whether the set of states can be closed; [CRATE-D001](../areas/CRATE.md#crate-d001) How the crate is split

**Question.** Should morphstate generate an enum that holds a value in any of its states?

- **Option** `erased-enum`: An enum with one variant for each combination of listed states, as the old crate generated.
  - **Gains:** Values in different states can share a collection or a field and be matched later, which the old crate's users had.
  - **Costs:** A large generated API with a cap on variants, which needs closed lists, may need a trait at run time, and comes close to the run-time state that WONT-008 rules out; no need names it.
  - **Shape** (summary):

    ```rust
    #[typestate(S: Stage in [Cart, Placed], erased)]   // enum OrderAny { Cart(..), Placed(..) }
    ```

- **Option** `none-yet`: No such enum in the first release; an author who needs one writes it.
  - **Gains:** A smaller first release, with nothing generated that no need asks for, and the option stays open for later.
  - **Costs:** An author who stores values of mixed states writes the enum and its conversions by hand.
  - **Shape** (summary):

    ```rust
    enum AnyOrder { Cart(Order<Cart>), Placed(Order<Placed>) }   // by hand
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> The first release of morphstate generates no enum that holds a value in any of its states.

- **Chosen:** `none-yet`. Because: No need asks for it, and a value whose state is data at run time is close to what WONT-008 rules out.
- **Rejected:** `erased-enum`. Because: It is a large feature with no need behind it, and it can come later without a break.
- **Taken on behalf of:** nikessel (low, review when event `second-user` fires): nikessel built the erased enum in the old crate, so leaving it out may not be what they want.

</details>

### <a id="type-d009"></a>TYPE-D009 Methods per combination of states

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code
- **Terms:** `state`

**Summary.**

Whether morphstate generates methods whose body depends on the combination of states, callable from code generic over the states. It is how generic code would call one method on a value in any state.

**Overview.**

For concrete states plain Rust already gives a method of one name in each state: `impl Order<Cart> { fn label(&self) .. }` and `impl Order<Placed> { fn label(&self) .. }`. What it does not give is calling `label` on `Order<S>` for any listed `S`; that needs a trait implemented once per combination of states.

The old crate generated that trait and its impls from three attributes (EV-001). WONT-005 (no traits generic over transitions) touches it but does not forbid it.

**Detail.**

```rust
// the old crate's shape
#[state_trait] trait Label { fn label(&self) -> &str; }
#[state_case(Cart)]   fn label(&self) -> &str { "cart" }
#[state_case(Placed)] fn label(&self) -> &str { "placed" }

// by hand
trait Label { fn label(&self) -> &str; }
impl Label for Order<Cart>   { fn label(&self) -> &str { "cart" } }
impl Label for Order<Placed> { fn label(&self) -> &str { "placed" } }
```

The old crate reported a missing combination where the trait was used, not where the cases were declared (EV-001, Weak points).

**Record.**

Not one of the session-2 questions: the briefing (EV-003) left per-combination behaviour to a later session. It was decided in the agent's batch of 2026-11-26 (commit 3ffc7ec), after nikessel handed the open questions to the agent. nikessel said nothing on it before it was decided.

- **Refers to:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states

**Question.** Should morphstate generate methods whose body depends on the combination of states?

- **Option** `per-combination`: The old `state_trait`, `state_case` and `uses` attributes, which give one trait method a body for each combination of states.
  - **Gains:** Generic code over `S: Stage` can call one method, and the macro writes the trait and checks every combination has a body.
  - **Costs:** Three more attributes to document and test, with a hard error case for a missing combination; no need names it.
  - **Shape** (summary):

    ```rust
    #[state_case(Cart)] fn label(&self) -> &str { "cart" }
    ```

- **Option** `plain-impls`: Plain impls with the same method name on each concrete state give the same calls.
  - **Gains:** Nothing new to learn or generate; concrete calls work as plain Rust, and an author who needs generic calls writes the trait.
  - **Costs:** Generic code cannot call the method without a trait the author writes and implements per state.
  - **Shape** (summary):

    ```rust
    impl Order<Cart> { fn label(&self) -> &str { "cart" } }
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> The first release of morphstate generates no methods that dispatch on the combination of states.

- **Chosen:** `plain-impls`. Because: No need asks for it, and plain Rust already gives a method of the same name in each state.
- **Rejected:** `per-combination`. Because: It is a large feature with no need behind it.
- **Taken on behalf of:** nikessel (low, review when event `second-user` fires): nikessel built this in the old crate, so leaving it out may not be what they want.

</details>
