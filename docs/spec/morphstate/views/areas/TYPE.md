# TYPE: The typestate type

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

What the typestate attribute accepts on a struct and generates for it: state parameters, fields, state lists and the shapes of the struct; not the transitions.

- **Risk:** medium
- **May depend on:** [CRATE](../areas/CRATE.md) The crate, [MACRO](../areas/MACRO.md) How the macros read code and meet
- **Autonomy:** default autonomous, ceiling autonomous
- **Deferred:** build until when event `code-pr` fires: The code comes in its own pull request on top of this spec, so that the spec is reviewed first.
- **Deferred:** review until when event `first-release` fires: The deferred build landed with the code pull request, which nikessel went over and merged, so the area is next checked when morphstate is published.

## Requirements

### <a id="type-r001"></a>TYPE-R001 The attribute names the state parameters

> morphstate SHALL treat each type parameter that the typestate attribute names as a state parameter of the struct.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Also refines:** [NEED-004](../needs.md#need-004) Several independent states, because the attribute can name several state parameters
- **Cites:** [TYPE-D001](../areas/TYPE.md#type-d001) State parameters are named in the attribute
- **Terms:** `state parameter`, `struct`, `type parameter`, `typestate attribute`
- **Implemented in:** `src/machine.rs::<Machine>::read_struct`, `src/machine.rs::<Machine>::read`
- **Enforced in:** test: `tests/shared/checks.rs::several_state_parameters_change_from_one_tuple`, test: `tests/ui/fail/no_state_parameter.rs`
- **Code mode:** autonomous

### <a id="type-r002"></a>TYPE-R002 Other generic parameters pass through

> morphstate SHALL pass each generic parameter of a typestate type that is not a state parameter through unchanged.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TYPE-D001](../areas/TYPE.md#type-d001) State parameters are named in the attribute
- **Terms:** `generic parameter`, `state parameter`, `typestate type`
- **Implemented in:** `src/typestate.rs::generate`, `src/transition.rs::<Impl<'a>>::new`, `src/tokens.rs::name_elided_lifetimes`
- **Enforced in:** test: `tests/shared/checks.rs::states_of_any_type`, test: `tests/shared/checks.rs::an_impl_may_elide_its_lifetimes`
- **Code mode:** autonomous

### <a id="type-r003"></a>TYPE-R003 The data field of a state parameter

> morphstate SHALL treat a field whose type is a state parameter as the data field of that state parameter.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-002](../needs.md#need-002) Data held by its state
- **Cites:** [TYPE-D002](../areas/TYPE.md#type-d002) The data of a state lives in the field typed by its state parameter; [TYPE-D003](../areas/TYPE.md#type-d003) Three roles of a field; any other use of a state parameter is rejected
- **Terms:** `data field`, `state parameter`
- **Implemented in:** `src/machine.rs::field_role`
- **Enforced in:** test: `tests/shared/checks.rs::the_new_data_goes_into_the_data_field`
- **Code mode:** autonomous

### <a id="type-r004"></a>TYPE-R004 Two data fields for one state parameter are rejected

> IF two fields of a typestate type have the same state parameter as their type, THEN morphstate SHALL reject the struct.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-002](../needs.md#need-002) Data held by its state
- **Also refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong, because the mistake is reported as a compile error
- **Cites:** [TYPE-D002](../areas/TYPE.md#type-d002) The data of a state lives in the field typed by its state parameter
- **Terms:** `state parameter`, `struct`, `typestate type`
- **Implemented in:** `src/machine.rs::<Machine>::read_struct`
- **Enforced in:** test: `tests/ui/fail/two_data_fields.rs`
- **Code mode:** autonomous

### <a id="type-r005"></a>TYPE-R005 Other uses of a state parameter in a field are rejected

> IF the type of a field names a state parameter and is neither that state parameter nor a PhantomData, THEN morphstate SHALL reject the field.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Also refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong, because the mistake is reported as a compile error
- **Cites:** [MACRO-D002](../areas/MACRO.md#macro-d002) Guesses from tokens are confirmed by the compiler; [TYPE-D003](../areas/TYPE.md#type-d003) Three roles of a field; any other use of a state parameter is rejected
- **Terms:** `PhantomData`, `state parameter`
- **Implemented in:** `src/machine.rs::rejected_mention`, `src/tokens.rs::mentions`
- **Enforced in:** test: `tests/ui/fail/state_inside_another_type.rs`
- **Code mode:** autonomous

### <a id="type-r006"></a>TYPE-R006 A state list generates a trait

> WHERE a state parameter has a state list, morphstate SHALL generate a trait that each listed state implements.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TYPE-D004](../areas/TYPE.md#type-d004) Sealed state lists, with the bound added by the macro
- **Terms:** `state`, `state list`, `state parameter`, `trait`
- **Implemented in:** `src/typestate.rs::state_lists`
- **Enforced in:** test: `tests/ui/fail/unlisted_state.rs`
- **Code mode:** autonomous

### <a id="type-r007"></a>TYPE-R007 The trait of a state list is sealed

> WHERE a state parameter has a state list, morphstate SHALL keep other crates from implementing the trait of the list.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Cites:** [TYPE-D004](../areas/TYPE.md#type-d004) Sealed state lists, with the bound added by the macro
- **Terms:** `state list`, `state parameter`, `trait`
- **Implemented in:** `src/typestate.rs::state_lists`
- **Enforced in:** test: `tests/ui/fail/sealed.rs`
- **Code mode:** autonomous

### <a id="type-r008"></a>TYPE-R008 The struct is bounded by the trait of its state list

> WHERE a state parameter has a state list, morphstate SHALL bound the state parameter in the struct by the trait of the list.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Cites:** [TYPE-D004](../areas/TYPE.md#type-d004) Sealed state lists, with the bound added by the macro
- **Terms:** `bound`, `state list`, `state parameter`, `struct`, `trait`
- **Implemented in:** `src/typestate.rs::generate`
- **Enforced in:** test: `tests/ui/fail/unlisted_state.rs`
- **Code mode:** autonomous

### <a id="type-r009"></a>TYPE-R009 The trait of a state list has the visibility of the struct

> morphstate SHALL give the trait of a state list the visibility of its typestate type.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TYPE-D004](../areas/TYPE.md#type-d004) Sealed state lists, with the bound added by the macro
- **Terms:** `state list`, `trait`, `typestate type`, `visibility`
- **Implemented in:** `src/typestate.rs::state_lists`
- **Enforced in:** test: `tests/ui/fail/private_trait.rs`
- **Code mode:** autonomous

### <a id="type-r010"></a>TYPE-R010 Tuple structs

> morphstate SHALL accept a tuple struct as a typestate type.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TYPE-D007](../areas/TYPE.md#type-d007) Structs with named fields and tuple structs
- **Terms:** `tuple struct`, `typestate type`
- **Implemented in:** `src/machine.rs::<Machine>::read_struct`, `src/transition.rs::literal`
- **Enforced in:** test: `tests/shared/checks.rs::tuple_structs`
- **Code mode:** autonomous

### <a id="type-r011"></a>TYPE-R011 Other items are rejected

> IF the typestate attribute is on an item other than a struct with fields, THEN morphstate SHALL reject the item.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [WONT-006](../needs.md#wont-006) No enum as a typestate type
- **Also refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong, because the mistake is reported as a compile error
- **Cites:** [TYPE-D007](../areas/TYPE.md#type-d007) Structs with named fields and tuple structs
- **Terms:** `struct`, `typestate attribute`
- **Implemented in:** `src/machine.rs::<Machine>::read`
- **Enforced in:** test: `tests/ui/fail/not_a_struct.rs`
- **Code mode:** autonomous

### <a id="type-r012"></a>TYPE-R012 Any type is a state

> morphstate SHALL accept any type as a state.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-002](../needs.md#need-002) Data held by its state
- **Also refines:** [WONT-006](../needs.md#wont-006) No enum as a typestate type, because it accepts an enum as a state
- **Cites:** [TYPE-D006](../areas/TYPE.md#type-d006) A state may be any type
- **Terms:** `state`
- **Implemented in:** `src/typestate.rs::impl_generics`, `src/tokens.rs::lifetimes`
- **Enforced in:** test: `tests/shared/checks.rs::states_of_any_type`, test: `tests/shared/checks.rs::a_state_may_bind_lifetimes_of_its_own`
- **Code mode:** autonomous

A state may be a unit struct, a struct with data, a tuple struct, an enum, a generic type or a type with lifetimes. WONT-006 rules out only an enum as the typestate type itself.


### <a id="type-r013"></a>TYPE-R013 A name that is not a type parameter is rejected

> IF the typestate attribute names something other than a type parameter of the struct, THEN morphstate SHALL reject the name.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TYPE-D001](../areas/TYPE.md#type-d001) State parameters are named in the attribute
- **Terms:** `struct`, `type parameter`, `typestate attribute`
- **Implemented in:** `src/machine.rs::<Machine>::read_struct`
- **Enforced in:** test: `tests/ui/fail/not_a_type_parameter.rs`
- **Code mode:** autonomous

### <a id="type-r014"></a>TYPE-R014 Several typestate types in one module

> morphstate SHALL accept several typestate types in one module.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [MACRO-D001](../areas/MACRO.md#macro-d001) Link an impl to its struct through the macro namespace; [TYPE-D004](../areas/TYPE.md#type-d004) Sealed state lists, with the bound added by the macro
- **Terms:** `module`, `typestate type`
- **Implemented in:** `src/typestate.rs::hidden_macro`
- **Enforced in:** test: `tests/shared/checks.rs::several_typestate_types_in_one_module`
- **Code mode:** autonomous

## Decisions

### <a id="type-d001"></a>TYPE-D001 State parameters are named in the attribute

> The typestate attribute names the state parameters, as in `typestate(S, P)`, and every other generic parameter passes through unchanged.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `named-in-attribute`: The attribute lists the state parameters by name. Because: It is what the old crate did, it reads at the top of the struct, and the other generic parameters stay plain Rust.
- **Rejected:** `every-type-parameter`: Every type parameter of the struct is a state parameter. Because: The struct could then have no type parameter of its own, such as the type of an id.
- **Rejected:** `one-parameter`: One state parameter only, as `statum` has. Because: NEED-004 asks for several independent states at once.
- **Rejected:** `state-on-parameter`: An attribute on each state parameter, as in `struct Order<#[state] S>`. Because: Attributes on generic parameters are rare and harder to read.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `generic parameter`, `state parameter`, `typestate attribute`
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): It keeps nikessel's own design from the old crate, which the session-2 briefing found no fault with.

Session-2 question 1. The old crate wrote `#[typestate(S, P)] struct Order<'a, T, S, P, const N: usize> {..}`: each name must be a type parameter, and lifetimes, const parameters and other type parameters pass through every change unchanged (EV-003, Dimensions). statum takes the first parameter only; state-shift generates the parameters; typestate allows one. The old crate's word 'dimension' is 'state parameter' in this spec. Lock-in costly: the attribute's syntax is public.


### <a id="type-d002"></a>TYPE-D002 The data of a state lives in the field typed by its state parameter

> The data of a state lives in the one field whose type is exactly its state parameter, and code reads it through that field.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `exact-field`: The field whose whole type is the state parameter holds the data, as `stage: S`, read as `order.stage.address`. Because: The author names the field and its visibility, nothing is generated in the struct, and it is what the old crate did.
- **Rejected:** `accessors`: Accessor methods generated for the data of each state. Because: They add names to the API for what a field already gives.
- **Rejected:** `field-attribute`: An attribute that marks the data field. Because: The type already says which field it is, so the mark adds nothing.
- **Rejected:** `generated-field`: A data field that the macro adds to the struct, as `statum` does. Because: The author would no longer see the full struct, and the name of the field would be the macro's.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `code`, `state`, `state parameter`
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): It keeps nikessel's old design, and session 1 stressed that states hold their data.

Session-2 question 2. Shape: `#[typestate(S)] pub struct Order<S> { pub id: u64, pub stage: S }` with `pub struct Placed { pub address: String }`; in state `Placed`, code reads `order.stage.address`. A state parameter has at most one data field; two are an error at the second field (TYPE-D003). A state parameter used only through `PhantomData` holds no data in any state. Lock-in costly: the field is part of the author's API.


### <a id="type-d003"></a>TYPE-D003 Three roles of a field; any other use of a state parameter is rejected

> Each field is a data field, a marker field or a plain field, and any other field that names a state parameter is rejected.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `three-roles`: A data field gets the new data, a marker field is made anew, a plain field is moved unchanged, and anything else is an error. Because: Only these three have a meaning when a state changes, so any other field would need a rule the author cannot see.
- **Rejected:** `accept-wrapped`: Accept a field such as `Option<S>` or `Vec<S>` and rebuild it. Because: A change of state cannot make an `Option` of the old state into one of the new state.
- **Rejected:** `default-unknown`: Rebuild any other field with `Default`. Because: It would drop data with nothing in the code to show it.
- **Lock-in:** cheap
- **Grounds:** [MACRO-D002](../areas/MACRO.md#macro-d002) Guesses from tokens are confirmed by the compiler; [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `data field`, `marker field`, `state parameter`
- **Taken on behalf of:** nikessel (medium, review when event `first-release` fires): It keeps the old rule, but point 1 of what went wrong may show that nikessel wanted wrapped fields.

Session-2 question 3. Roles: (1) data field, whose whole type is a state parameter (`stage: S`); (2) marker field, a `PhantomData<..>` whose argument names one or more state parameters anywhere (`_m: PhantomData<fn() -> (S, P)>`), rebuilt as `::core::marker::PhantomData` whenever a state parameter it names changes; (3) plain field, which names no state parameter, moved unchanged. Rejected at the field, with a message that says why and what to write: `Option<S>`, `Vec<S>`, `Box<S>`, `&S`, `(S, u8)`, a second data field for the same parameter. A state that holds optional data writes `Option` inside the state type, not around the parameter. A state parameter with neither a data nor a marker field is left to rustc (E0392, parameter never used). This is the old crate's rule (EV-003, How a field relates to a dimension) with MACRO-D002's absolute paths, which closes point 2 of what went wrong. Point 1 (wrapped fields rejected) is kept on purpose. Lock-in cheap: allowing more later is additive.


### <a id="type-d004"></a>TYPE-D004 Sealed state lists, with the bound added by the macro

> A state list generates a sealed trait that each listed state implements, and the macro adds the bound of that trait to the state parameter.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `seal-and-bound`: `S: Stage in [A, B]` generates the trait `Stage`, sealed against other crates, and bounds `S` by it. Because: It keeps the old syntax, and the list then does what it says with no bound to forget.
- **Rejected:** `author-bound`: Leave the bound to the author, as the old crate did. Because: A list without the bound restricts nothing, and nothing warns the author.
- **Rejected:** `crate-sealing`: Claim sealing inside the crate as well. Because: Stable Rust cannot hide an item from the child modules of a crate, so the claim would be false.
- **Rejected:** `no-sealing`: No state lists; every state parameter is open. Because: An author could not close the set of states, which other crates could then grow.
- **Lock-in:** costly
- **Grounds:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `bound`, `state`, `state list`, `state parameter`, `trait`
- **Taken on behalf of:** nikessel (medium, review when event `first-release` fires): Adding the bound changes how a list behaves from the old crate, and nikessel may have left it out on purpose.

Session-2 question 4. Shape: `#[typestate(S: Stage in [Cart, Placed, Shipped])]` generates `pub trait Stage: __morphstate_sealed::Stage {}` with the struct's visibility, the supertrait in a `#[doc(hidden)]` module named for the struct (`__morphstate_sealed_Order`, so several typestate types may share a module), `impl Stage for Cart {}` for each listed state, and `#[diagnostic::on_unimplemented(message = "`{Self}` is not a state of `Order`", note = "the states of `S` are: Cart, Placed, Shipped; a generic impl needs the bound `S: Stage`")]`. The note covers `impl<S> Order<S>`, which the added bound makes an error. The struct then reads `struct Order<S: Stage>`. Fixes point 5 of what went wrong (EV-003): the bound was the author's to write. Point 3 (states compared as token strings) goes: a state listed twice is two impls of one trait, which rustc rejects as E0119, so `Idle` and `crate::Idle` are found to be the same. Point 4 stays: inside the defining crate a child module can implement the hidden supertrait; doing so names an item in a `__morphstate` module, which is a clear sign of intent. A trait named like the struct, or two state parameters sharing a trait name, give rustc's E0428, which DIAG-D001 leaves to it. The list is optional; an open state parameter accepts any type. Lock-in costly: the syntax and the generated trait are public.


### <a id="type-d005"></a>TYPE-D005 No start state and no generated constructor

> morphstate generates no constructor and has no start state, so the author builds the first value and controls who may build it.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `author-builds`: The first value is a struct literal or a constructor that the author writes. Because: Field visibility already says who may build a value in a state, and it is what the old crate did.
- **Rejected:** `builder`: A builder for the first value, as `statum` has. Because: WONT-001 rules out builders that check fields.
- **Rejected:** `generated-new`: A constructor generated from the defaults of the state parameters. Because: It needs data for each start state, which a default does not give.
- **Rejected:** `start-marker`: A start state named in the attribute, with a constructor only for it. Because: Code that can see the fields can still build any state, so the marker would promise what it cannot hold.
- **Lock-in:** cheap
- **Grounds:** [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `author`, `state`
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): It keeps nikessel's old design, and WONT-001 already says no builders.

Session-2 question 5. Point 7 of what went wrong (EV-003): anyone who can see the fields can build a value in any combination of states. That is plain Rust and holds for every typestate library without hidden fields; the answer is field visibility: private fields plus `impl Order<Cart> { pub fn new(..) -> Self }` written by the author means other modules can only start in `Cart`. A default on a state parameter (`S = Cart`) is plain Rust and stays allowed; TRANS-D006 reads it. Lock-in cheap: a constructor can be added later.


### <a id="type-d006"></a>TYPE-D006 A state may be any type

> A state may be any type the author writes, and morphstate generates no state types.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `any-type`: Unit structs, structs, tuple structs, enums, generic types and types with lifetimes may all be states. Because: States that hold data are what nikessel found missing elsewhere, and the author knows the types best.
- **Rejected:** `generated-markers`: Unit marker types generated from a list of names, as `state-shift` does. Because: Markers hold no data, which is the gap that morphstate exists to fill.
- **Lock-in:** costly
- **Grounds:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23); [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `author`, `state`
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): Session 1 said states hold their data, and the old crate already took any type.

Session-2 question 6. WONT-006 already allows an enum as a state. A generic state (`Tagged<u8>`) and a state with a lifetime (`Borrowed<'a>`) work, since the macro treats a state as a type token tree; the lifetime must be a lifetime parameter of the struct or the impl, which is plain Rust. Lifetimes and const parameters of the struct pass through (TYPE-D001). Lock-in costly: narrowing it later breaks users.


### <a id="type-d007"></a>TYPE-D007 Structs with named fields and tuple structs

> The typestate attribute accepts structs with named fields and tuple structs, and it rejects other items.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `named-and-tuple`: Both struct shapes with fields, and the data field of a tuple struct is found by its type. Because: Session 1 ruled that tuple structs are supported and that an enum is not a typestate type.
- **Rejected:** `named-only`: Only structs with named fields, as the old crate had. Because: It goes against the ruling of session 1 on tuple structs.
- **Rejected:** `unit`: Unit structs as well. Because: A unit struct has no field to hold a state, so its states could hold no data.
- **Lock-in:** costly
- **Grounds:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)
- **Terms:** `struct`, `tuple struct`, `typestate attribute`
- **Taken on behalf of:** nikessel (high/very_likely, review when event `first-release` fires): nikessel ruled it in session 1, and only the way to find the field is the agent's.

Session-2 question 7. Shape: `#[typestate(S)] struct Order<S>(u64, S);` with `self.1.address` to read the data. A transition rebuilds the struct by index (`Order(self.0, new_data)`). Unions are rejected because moving out of a union field is unsafe, which would break NEED-010. A unit struct cannot name its parameter in any field, so rustc would reject it anyway.


### <a id="type-d008"></a>TYPE-D008 No erased enum in the first release

> The first release of morphstate generates no enum that holds a value in any of its states.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `none-yet`: No erased enum until a need asks for it. Because: No need asks for it, and a value whose state is data at run time is close to what WONT-008 rules out.
- **Rejected:** `erased-enum`: An enum with one variant for each combination of listed states, as the old crate generated. Because: It is a large feature with no need behind it, and it can come later without a break.
- **Lock-in:** cheap
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code
- **Terms:** `enum`, `state`
- **Taken on behalf of:** nikessel (low, review when event `first-release` fires): nikessel built the erased enum in the old crate, so leaving it out may not be what they want.

The old crate (EV-001) could generate an 'erased' enum over every combination of listed states, so a value could be stored in a collection or a field whose state is unknown at compile time, and matched later. It needs a closed state list for each state parameter. None of NEED-001 to NEED-010 asks for it, and WONT-008 (no state machine at run time) says morphstate keeps no state of a value as data at run time; an erased enum holds the state as its variant, so it sits close to that line. Adding it later is additive (a new option in the attribute). Lowest confidence of all decisions: nikessel built this in the old crate, so they may want it back.


### <a id="type-d009"></a>TYPE-D009 No methods per combination of states in the first release

> The first release of morphstate generates no methods that dispatch on the combination of states.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `plain-impls`: Plain impls with the same method name on each concrete state give the same calls. Because: No need asks for it, and plain Rust already gives a method of the same name in each state.
- **Rejected:** `per-combination`: The old `state_trait`, `state_case` and `uses` attributes, which give one trait method a body for each combination of states. Because: It is a large feature with no need behind it.
- **Lock-in:** cheap
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code
- **Terms:** `state`
- **Taken on behalf of:** nikessel (low, review when event `first-release` fires): nikessel built this in the old crate, so leaving it out may not be what they want.

The old crate (EV-001) had attributes to declare a trait method once and give a body per combination of states, so generic code over `S: Stage` could call it. Plain Rust covers the concrete case: `impl Order<Cart> { fn label(&self) -> &str {..} }` and `impl Order<Placed> { fn label(&self) -> &str {..} }`. The generic case (calling `label` on `Order<S>` for any listed `S`) needs a trait the author writes, which WONT-005 (no traits generic over moves) touches but does not forbid. Adding it later is additive.
