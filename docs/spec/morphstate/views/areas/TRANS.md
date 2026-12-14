# TRANS: Transitions

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

The methods that change the state of a value: how an author declares them, what their bodies mean, and what each kind returns.

- **Risk:** high
- **May depend on:** [CRATE](../areas/CRATE.md) The crate, [MACRO](../areas/MACRO.md) How the macros read code and meet, [TYPE](../areas/TYPE.md) The typestate type
- **Autonomy:** ceiling autonomous
- **Deferred:** review until when event `second-user` fires: Every item of the area was reviewed when 0.1.0 was published, with no change, so the area is next looked at as a whole when a second user brings new information.

## Requirements

### <a id="trans-r001"></a>TRANS-R001 A transition returns the value in the new state

> WHEN an author marks a method with the transition attribute, morphstate SHALL generate a method that returns the value in the new state.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions; [TRANS-D002](../areas/TRANS.md#trans-d002) How the return type names the new value
- **Terms:** `author`, `state`, `transition attribute`
- **Implemented in:** `src/transition.rs::build` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::a_transition_returns_the_value_in_its_new_state` (autonomous)

**Summary.**

The point of a transition is that the value comes out in a type that allows only the new state's methods (NEED-001); the method's return type says so.

**Overview.**

It covers every method with `#[transition]` in a `#[transitions]` impl, of every kind of TRANS-D004; the attribute's syntax is TRANS-D001 and the placeholder TRANS-D002. What happens on failure is TRANS-R012 to TRANS-R015.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D001 and TRANS-D002.

### <a id="trans-r002"></a>TRANS-R002 Plain fields move unchanged

> WHEN a transition changes a state parameter, morphstate SHALL move each field that names no state parameter into the new value unchanged.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TYPE-D003](../areas/TYPE.md#type-d003) Which fields may name a state parameter
- **Terms:** `move`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::literal` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::plain_fields_move_unchanged` (autonomous)

**Summary.**

An author writes no line to carry fields that have nothing to do with the state (NEED-003); writing them by hand was the old cost of typestate.

**Overview.**

It covers each field whose type names no state parameter, as TYPE-D003 classes fields. The data field and marker fields are TRANS-R003 and TRANS-R004; fields under `#[cfg]` keep their attribute in the generated literal.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TYPE-D003.

### <a id="trans-r003"></a>TRANS-R003 The new data goes into the data field

> WHEN a transition changes a state parameter, morphstate SHALL put the data that the body returns into the data field of that state parameter.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-002](../needs.md#need-002) Data held by its state
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) How the body of a transition runs; [TYPE-D002](../areas/TYPE.md#type-d002) Where the data of a state lives
- **Terms:** `body`, `data field`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::literal` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::the_new_data_goes_into_the_data_field` (autonomous)

**Summary.**

The data of a state lives in its data field (TYPE-D002), so a change of state puts the body's result there, or the new data would be lost (NEED-002).

**Overview.**

It covers each state parameter that the transition changes and that has a data field. A state parameter with only marker fields has no data field; its body's value is dropped and TRANS-R004 makes the markers.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D003 and TYPE-D002. Found while building (commit b8a0ef8): a state parameter may have only `PhantomData` markers. Its body still returns a value of the new state, as `-> _ { Open }`, so the closure of TRANS-D003 has one type in every case, and the generated code drops that value.

### <a id="trans-r004"></a>TRANS-R004 Marker fields are made anew

> WHEN a transition changes a state parameter, morphstate SHALL make each marker field that names it anew.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TYPE-D003](../areas/TYPE.md#type-d003) Which fields may name a state parameter
- **Terms:** `marker field`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::literal` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::marker_fields_are_made_anew` (autonomous)

**Summary.**

A `PhantomData` field that names a changed state parameter has a new type after the change, so it cannot be moved; making it anew spares the author (NEED-003).

**Overview.**

It covers marker fields, as TYPE-D003 classes them, that name a state parameter the transition changes. A marker field that names only unchanged state parameters is moved like a plain field.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TYPE-D003.

### <a id="trans-r005"></a>TRANS-R005 Unnamed state parameters keep their state

> morphstate SHALL keep the state of each state parameter that a transition does not change.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-004](../needs.md#need-004) Several independent states
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `state`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::<Impl<'a>>::type_with` (autonomous), `src/transition.rs::literal` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::a_state_parameter_not_named_keeps_its_state` (autonomous)

**Summary.**

With several independent state parameters (NEED-004), a transition of one must leave the others as they were, or changing the stage would silently change the payment.

**Overview.**

It covers each state parameter the transition does not name, whether the impl writes its argument, leaves it to the struct's default, or makes it a type parameter. A default left unchanged stays out of the generated type, for the compiler to fill in, unless a later state parameter changes.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D001.

### <a id="trans-r006"></a>TRANS-R006 The body runs as a closure

> morphstate SHALL run the body of a transition as a closure.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) How the body of a transition runs; [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure
- **Terms:** `body`, `closure`, `transition`
- **Implemented in:** `src/transition.rs::build` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::return_and_question_mark_act_on_the_body` (autonomous)

**Summary.**

A closure gives `return` and `?` one meaning in every kind of transition, so the author writes the body as an ordinary function of its type (TRANS-D003).

**Overview.**

`return` and `?` in the body act on the closure, as in an ordinary function of the return type that TRANS-R007 gives it. An async body is TRANS-R010.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D003 and the spike TRANS-E001.

### <a id="trans-r007"></a>TRANS-R007 The return type of the body closure

> morphstate SHALL give the closure of a transition body the return type of the transition with the new data in place of its first placeholder.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TRANS-D002](../areas/TRANS.md#trans-d002) How the return type names the new value; [TRANS-D003](../areas/TRANS.md#trans-d003) How the body of a transition runs
- **Terms:** `body`, `closure`, `placeholder`, `return type`, `transition`
- **Implemented in:** `src/transition.rs::build` (autonomous), `src/tokens.rs::fill_placeholders` (autonomous)
- **Enforced in:** test: `tests/ui/fail/body_type.rs` (autonomous), test: `src/tests/snapshots.rs::expansions` (autonomous)

**Summary.**

The closure's declared return type is what `return`, `?` and inference in the body work against; it must name the new data where the transition names the new value.

**Overview.**

It covers the kinds whose type has the placeholder in place, `_`, `Result<_, E>` and `Option<_>`, with a tuple of data for several state parameters. The recoverable kind and the error-state kind change the error type too: TRANS-R008, TRANS-R009.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D002 and TRANS-D003.

### <a id="trans-r008"></a>TRANS-R008 The body of a recoverable transition returns the error alone

> WHERE a transition returns `Self` with its error, morphstate SHALL give the closure of its body the error alone as its error type.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) How the body of a transition runs; [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `body`, `closure`, `transition`
- **Implemented in:** `src/transition.rs::build` (autonomous), `src/transition.rs::kind_of` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::a_failed_transition_hands_back_the_old_value` (autonomous)

**Summary.**

In the recoverable kind the macro pairs the error with the old value, so the body must not; it returns the error alone and keeps only borrows of `self`.

**Overview.**

It covers `Result<_, (Self, E)>`: the body's closure returns `Result<D, E>`. That the body may only borrow `self` is enforced by rustc (TRANS-E001), not by the macro.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D003 and TRANS-D004.

### <a id="trans-r009"></a>TRANS-R009 The body of a transition with an error state returns its data

> WHERE a transition has an error state, morphstate SHALL give the closure of its body the data of the error state as its error type.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) How the body of a transition runs; [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `body`, `closure`, `error state`, `transition`
- **Implemented in:** `src/transition.rs::build` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::a_failed_transition_goes_to_its_error_state` (autonomous)

**Summary.**

With an error state, failure moves the value to that state with the error as its data, so the body's error is that data, not an arbitrary error type.

**Overview.**

It covers `#[transition(A => B else F)]` with `Result<_, _>`: the body's closure returns `Result<D, F>`, where `F` is the error state's data type.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D003 and TRANS-D004.

### <a id="trans-r010"></a>TRANS-R010 An async body runs as an async closure

> WHERE a transition is async, morphstate SHALL run its body as an async closure.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) How the body of a transition runs; [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro; [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure
- **Terms:** `async`, `body`, `closure`, `transition`
- **Implemented in:** `src/transition.rs::build` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::async_transitions_of_each_kind` (autonomous)

**Summary.**

An async transition awaits inside its body, so the body must run as something that can await; an async closure keeps `return` and `?` as in the sync kinds.

**Overview.**

It covers every kind of TRANS-D004 on an `async fn`. Async closures need Rust 1.85, and on edition 2018 an async body cannot move old data (EV-005), which is why CRATE-D003 supports editions 2021 and 2024.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D003, the spikes TRANS-E001 and EV-005.

### <a id="trans-r011"></a>TRANS-R011 The body may move the old data

> morphstate SHALL let the body of a transition move the data of the old state into the new data.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-002](../needs.md#need-002) Data held by its state
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) How the body of a transition runs; [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure
- **Terms:** `body`, `move`, `state`, `transition`
- **Implemented in:** `src/transition.rs::build` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::the_body_moves_the_old_data` (autonomous)

**Summary.**

The new state's data is often built from the old state's (an address carried from `Placed` to `Shipped`); without a move it would have to be cloned (NEED-002).

**Overview.**

It covers the kinds where the old value is not handed back; the recoverable kind lets the body only borrow (TRANS-R008). A sync body could do it even on edition 2018, since the macro makes the closure tokens (EV-005); an async body needs edition 2021 (TRANS-R010).

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D003 and the spike TRANS-E001.

### <a id="trans-r012"></a>TRANS-R012 A failed Result transition returns the error alone

> WHERE a transition returns Result with neither `Self` in its error nor an error state, WHEN it fails, morphstate SHALL return the error alone.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `Result`, `error state`, `transition`
- **Implemented in:** `src/transition.rs::build` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::a_failed_result_transition_returns_the_error_alone` (autonomous)

**Summary.**

A plain `Result` transition says only that it can fail; the caller gets the error, and the old value, which the body may have moved from, is dropped.

**Overview.**

It covers `Result<_, E>` where `E` is not a tuple with `Self` first and the transition has no error state. Aliases with `Result` as their last segment, such as `io::Result<_>`, count.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D004.

### <a id="trans-r013"></a>TRANS-R013 A failed transition can hand back the old value

> WHEN a transition that returns Self with its error fails, morphstate SHALL return the old value unchanged with the error.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition; [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure
- **Terms:** `Self`, `transition`
- **Implemented in:** `src/transition.rs::build` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::a_failed_transition_hands_back_the_old_value` (autonomous)

**Summary.**

A caller that must not lose the value on failure, such as a retry, needs it back unchanged with the error, without cloning it first (NEED-003).

**Overview.**

It covers `Result<_, (Self, E)>`, recognised by the token `Self` first in the tuple; `Err(e)` from the body becomes `Err((self, e))`.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D004 and the spike TRANS-E001.

### <a id="trans-r014"></a>TRANS-R014 A failed transition can go to its error state

> WHEN a transition with an error state fails, morphstate SHALL return the value in the error state with the error as its data.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions; [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `error state`, `transition`
- **Implemented in:** `src/transition.rs::build` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::a_failed_transition_goes_to_its_error_state` (autonomous)

**Summary.**

Some failures are themselves a state the value should be in, as a parcel that is lost; the error state holds it without the author moving fields (NEED-003).

**Overview.**

It covers `#[transition(A => B else F)]` with `Result<_, _>`: on `Err(e)` the value is rebuilt in `F` with `e` in the data field. It goes with one change only (TRANS-R032).

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D001 and TRANS-D004.

### <a id="trans-r015"></a>TRANS-R015 A failed Option transition returns None alone

> WHEN a transition that returns Option fails, morphstate SHALL return None alone.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `None`, `Option`, `transition`
- **Implemented in:** `src/transition.rs::build` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::a_failed_option_transition_returns_none` (autonomous)

**Summary.**

An `Option` transition says only that it may not happen; `None` carries nothing, and the old value is dropped.

**Overview.**

It covers `Option<_>`; there is no `Option` kind that hands back the old value or goes to an error state.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D004.

### <a id="trans-r016"></a>TRANS-R016 Async transitions

> morphstate SHALL accept async methods as transitions.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) How the body of a transition runs; [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `async`, `transition`
- **Implemented in:** `src/transition.rs::build` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::async_transitions_of_each_kind` (autonomous)

**Summary.**

States often change around awaited work, such as a payment call; without async transitions the author would write the change by hand (NEED-001).

**Overview.**

It covers `async fn` with each kind of TRANS-D004; how the body runs is TRANS-R010. `const fn` transitions are rejected, since a const fn cannot call a closure.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D003 and TRANS-D004.

### <a id="trans-r017"></a>TRANS-R017 Several state parameters change from one tuple

> WHEN a transition names a change of several state parameters, morphstate SHALL take the new data of each from one tuple that the body returns.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-004](../needs.md#need-004) Several independent states
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions; [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `body`, `state parameter`, `transition`, `tuple`
- **Implemented in:** `src/transition.rs::build` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::several_state_parameters_change_from_one_tuple` (autonomous)

**Summary.**

Two state parameters that change together, as an order placed and paid in one step, need one transition, not two; the body returns both new data in one tuple (NEED-004).

**Overview.**

It covers `#[transition(A => B, X => Y)]`: the body returns `(B, Y)` in the order of the changes, with each part put into its data field. A state parameter changed twice is TRANS-R029.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D001 and TRANS-D004.

### <a id="trans-r018"></a>TRANS-R018 A transition takes self by value

> IF a transition takes its value other than by self, THEN morphstate SHALL reject the method.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D005](../areas/TRANS.md#trans-d005) Which receivers a transition takes
- **Terms:** `self`, `transition`
- **Implemented in:** `src/transition.rs::expand` (autonomous)
- **Enforced in:** test: `tests/ui/fail/receiver.rs` (autonomous), test: `tests/shared/checks.rs::a_receiver_may_be_written_with_its_type` (autonomous)

**Summary.**

A borrowed or boxed receiver cannot change the type of the value, so a transition with one would not do what it says; the error says why (NEED-008).

**Overview.**

It covers `&self`, `&mut self`, `self: Box<Self>` and other typed receivers, and a method with no receiver. `self: Self` is accepted as `self`. Other methods of the impl keep any receiver (TRANS-R023).

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D005.

### <a id="trans-r019"></a>TRANS-R019 Transitions from a default state

> WHERE an impl leaves a state parameter to its default, morphstate SHALL accept a transition from that default state.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-004](../needs.md#need-004) Several independent states
- **Cites:** [TRANS-D006](../areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes
- **Terms:** `default`, `impl`, `state`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::<Impl<'a>>::argument` (autonomous), `src/transition.rs::resolve` (autonomous), `src/tokens.rs::substitute` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::a_transition_from_a_default_state` (autonomous), test: `tests/shared/checks.rs::a_default_names_the_impls_arguments` (autonomous)

**Summary.**

The old crate could not see a struct's defaults and made the author write them out (EV-003); an impl should leave other state parameters to their default (NEED-004).

**Overview.**

It covers an impl whose type gives fewer arguments than the struct has parameters, for a transition whose old state is a default. A default that names an earlier parameter of the struct, as `P = T`, is read with the impl's argument for it. TRANS-R031 checks the default's spelling.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D006. While building (commit b8a0ef8), TRANS-D006's first wording turned out to write the default in the attribute, as `#[typestate(S, P = Unpaid)]`, which was a slip: the attribute takes no defaults, and the macro reads the default from the struct.

### <a id="trans-r020"></a>TRANS-R020 Transitions from any state

> WHERE the old state of a transition is a type parameter of its impl, morphstate SHALL accept the transition from each state.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D006](../areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes
- **Terms:** `impl`, `state`, `transition`, `type parameter`
- **Implemented in:** `src/transition.rs::resolve` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::a_transition_from_any_state` (autonomous)

**Summary.**

Some transitions, as a cancel, start from every state; written once with a type parameter, they need no copy per state (NEED-001).

**Overview.**

It covers an impl like `impl<S: Stage> Order<S>` with `#[transition(S => Cancelled)]`. Which states that means is up to the impl's bounds: a sealed list (TYPE-R006) gives exactly its states.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D006.

### <a id="trans-r021"></a>TRANS-R021 Transitions are must_use

> morphstate SHALL mark each transition that returns the new value alone as must_use.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** test (only the generated code shows the attribute)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `must_use`, `transition`
- **Implemented in:** `src/transition.rs::build` (autonomous)
- **Enforced in:** test: `tests/ui/fail/must_use.rs` (autonomous)

**Summary.**

A transition consumes the value, so ignoring what it returns drops the value in its new state, which is almost always a mistake; `Result` and `Option` are must_use already.

**Overview.**

It covers the kind that returns the new value alone, `-> _`. A method that already has `#[must_use]` keeps its own and gets no second one.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D004.

### <a id="trans-r022"></a>TRANS-R022 A transition attribute outside a transitions impl is rejected

> IF a transition attribute is on a method outside an impl with the transitions attribute, THEN morphstate SHALL reject the method.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 linked at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `impl`, `transition attribute`, `transitions attribute`
- **Implemented in:** `src/transitions.rs::expand_outside` (autonomous), `src/lib.rs:297-314` (facts_only)
- **Enforced in:** test: `tests/ui/fail/transition_outside.rs` (autonomous)

**Summary.**

`#[transition]` does nothing without `#[transitions]` on the impl, so a missing one would leave a method that never changes state; the error says to add it (NEED-008).

**Overview.**

It covers `#[transition]` on a method of an impl without `#[transitions]` and on any other item. Inside a `#[transitions]` impl, `#[transition]` on an item that is not a method is rejected too.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D001.

### <a id="trans-r023"></a>TRANS-R023 Other methods stay unchanged

> morphstate SHALL leave each method of an impl with the transitions attribute that has no transition attribute unchanged.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `impl`, `transition attribute`, `transitions attribute`
- **Implemented in:** `src/transitions.rs::expand_impl` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::other_methods_stay_unchanged` (autonomous)

**Summary.**

An impl of a typestate type holds ordinary methods too; the macro must not change what it was not asked to generate (NEED-001).

**Overview.**

It covers methods, constants and types in a `#[transitions]` impl that have no `#[transition]`; they keep their receiver, signature and body as written.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D001.

### <a id="trans-r024"></a>TRANS-R024 An old state the impl does not have is rejected

> IF the type of an impl has no argument that matches the old state of a transition, THEN morphstate SHALL reject the transition.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D006](../areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes
- **Terms:** `argument`, `impl`, `state`, `transition`
- **Implemented in:** `src/transition.rs::resolve` (autonomous), `src/tokens.rs::spell` (autonomous)
- **Enforced in:** test: `tests/ui/fail/unknown_old_state.rs` (autonomous)

**Summary.**

An old state that matches no argument of the impl's type is a typo or a different spelling; the error says how the impl spells its states (NEED-008).

**Overview.**

It covers old states that match no argument of the impl's type with its defaults filled in, compared by spelling (TRANS-D006): `crate::Cart` does not match `Cart`.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D006.

### <a id="trans-r025"></a>TRANS-R025 A transition may name its state parameter

> WHERE a transition names its state parameter, morphstate SHALL change that state parameter.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-004](../needs.md#need-004) Several independent states
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::resolve` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::a_transition_names_its_state_parameter` (autonomous)

**Summary.**

Two state parameters in the same state leave the old state ambiguous; naming the parameter resolves it (NEED-004).

**Overview.**

It covers `#[transition(P: Cart => Paid)]`. A named parameter may be used where the old state alone would do; TRANS-R028 checks that the named parameter has that old state.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D001.

### <a id="trans-r026"></a>TRANS-R026 An old state that matches several arguments is rejected

> WHERE a transition names no state parameter, IF its old state matches several arguments of its impl type, THEN morphstate SHALL reject the transition.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Also refines:** [NEED-004](../needs.md#need-004) Several independent states, because the clash comes from several state parameters sharing a state
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions; [TRANS-D006](../areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes
- **Terms:** `argument`, `impl`, `state`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::resolve` (autonomous)
- **Enforced in:** test: `tests/ui/fail/ambiguous_old_state.rs` (autonomous)

**Summary.**

Guessing among several matching state parameters would change the wrong one silently; the error asks for the name instead (NEED-008, NEED-004).

**Overview.**

It covers an old state whose spelling matches the arguments of several state parameters, as `Cart` in `impl Order<Cart, Cart>`; the message names them and shows the `P: Cart => ..` form.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D001 and TRANS-D006.

### <a id="trans-r027"></a>TRANS-R027 A return type of no allowed form is rejected

> IF a transition has a return type that its transition attribute does not allow, THEN morphstate SHALL reject the return type.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `return type`, `transition`, `transition attribute`
- **Implemented in:** `src/transition.rs::kind_of` (autonomous)
- **Enforced in:** test: `tests/ui/fail/return_type.rs` (autonomous)

**Summary.**

A return type outside the kinds of TRANS-D004 has no meaning the macro could give it; the error lists the forms it accepts (NEED-008).

**Overview.**

It covers a missing return type, a full type in place of the placeholder, other containers, `Result<_, _>` without an error state, and, with an error state, anything other than `Result<_, _>`.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D004.

### <a id="trans-r028"></a>TRANS-R028 A named state parameter must have the old state

> IF a transition names a state parameter whose argument is not its old state, THEN morphstate SHALL reject the transition.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `argument`, `state`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::resolve` (autonomous)
- **Enforced in:** test: `tests/ui/fail/named_parameter.rs` (autonomous)

**Summary.**

A named state parameter whose argument is another state means the attribute and the impl disagree; the error shows what the impl's type gives (NEED-008).

**Overview.**

It covers a name that is not a state parameter of the struct, a named parameter whose argument differs from the old state, and one for which the impl's type gives no argument.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D001.

### <a id="trans-r029"></a>TRANS-R029 One change for each state parameter

> IF a transition changes one state parameter twice, THEN morphstate SHALL reject the transition.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::resolve` (autonomous)
- **Enforced in:** test: `tests/ui/fail/changed_twice.rs` (autonomous)

**Summary.**

Two changes of one state parameter in one transition contradict each other; the error asks for one change each (NEED-008).

**Overview.**

It covers a list such as `Cart => Placed, Cart => Paid` that resolves twice to one parameter, by name or by old state. Two `#[transition]` attributes on one method are rejected likewise.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D001.

### <a id="trans-r030"></a>TRANS-R030 A trait impl is rejected

> IF the transitions attribute is on a trait impl, THEN morphstate SHALL reject the impl.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [MACRO-D001](../areas/MACRO.md#macro-d001) How an impl reads its struct; [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `impl`, `trait`, `transitions attribute`
- **Implemented in:** `src/transitions.rs::expand` (autonomous)
- **Enforced in:** test: `tests/ui/fail/trait_impl.rs` (autonomous)

**Summary.**

A trait method's signature is fixed by the trait, so it cannot return the value in a new type; the error says to use an inherent impl (NEED-008).

**Overview.**

It covers `#[transitions]` on any trait impl. Other places it cannot go, such as a non-impl item or a type not named by a path, have their own messages.

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D001 and MACRO-D001.

### <a id="trans-r031"></a>TRANS-R031 A spelled default is checked

> WHERE generated code spells out a default of a state parameter, morphstate SHALL make the build fail unless the spelling names that default.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** high; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Cites:** [MACRO-D002](../areas/MACRO.md#macro-d002) Types the macros see only as tokens; [TRANS-D006](../areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes
- **Terms:** `code`, `default`, `state parameter`
- **Implemented in:** `src/transition.rs::build` (autonomous), `src/transition.rs::<Impl<'_>>::spelled_through` (autonomous)
- **Enforced in:** test: `tests/shared/checks.rs::a_spelled_default_is_the_default` (autonomous), test: `tests/ui/fail/spelled_default_elsewhere.rs` (autonomous)

**Summary.**

A default's tokens resolve where the impl is, which may name another type than where the struct is; a wrong spelling must fail the build, not change the type (NEED-009).

**Overview.**

It covers generated types that spell out a default, and old states matched against a default. The check is a `PhantomData<Self>` assignment that type-checks only if the spelling names the impl's own type (MACRO-D002).

**Record.**

Drafted on 2026-11-26 (commit 935cd3e), from TRANS-D006 and MACRO-D002.

### <a id="trans-r032"></a>TRANS-R032 An error state goes with one change

> IF a transition with an error state changes several state parameters, THEN morphstate SHALL reject the transition.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** major
- **Lock:** not locked
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions; [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `error state`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::expand` (autonomous)
- **Enforced in:** test: `tests/ui/fail/error_state_with_several_changes.rs` (autonomous)

**Summary.**

An error state holds one state parameter's data, so with several changes the others would have no state on failure; rejecting it leaves room to define it later (NEED-008).

**Overview.**

It covers `else F` after a list of several changes; the error is at `else` and advises splitting the transition or leaving out `else`.

**Record.**

Added while building on 2026-11-26 (commit b8a0ef8), when the code showed that TRANS-D004 did not say what `else F` means with several changes.

## Decisions

### <a id="trans-d001"></a>TRANS-D001 Syntax of transitions

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** major
- **Lock:** not locked
- **Grounds:** [MACRO-D001](../areas/MACRO.md#macro-d001) How an impl reads its struct; [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code
- **Terms:** `impl`, `state parameter`, `transition`, `transitions attribute`

**Summary.**

How an author marks which methods are transitions and which change of state each makes: one state parameter, several at once, with an error state, or two state parameters in the same state.

**Overview.**

A transition is a method that takes the value in one state and returns it in another. The macro has to learn, for each such method, which state parameter changes, from which state and to which.

The old crate (EV-001) put `#[transitions]` on an inherent impl and `#[transition(A => B)]` on each method, with `A => B, X => Y` for two state parameters at once and `A => B else F` for an error state. It had no way to say which state parameter changes when two of them are in the same state, as in `impl Order<Cart, Cart>`; the session-2 briefing (EV-003, Dimensions) left that case open.

How an impl reaches its struct is MACRO-D001; how the changed parameter is found from the old state is TRANS-D006; what the body returns is TRANS-D003 and TRANS-D004.

**Detail.**

The cases a syntax must cover, written in the old crate's form where it had one:

```rust
#[transitions]
impl<P> Order<Placed, P> {
    #[transition(Placed => Shipped)]
    pub fn ship(self, tracking: String) -> _ { Shipped { address: self.stage.address, tracking } }
}
#[transitions]
impl Order<Cart, Unpaid> {
    #[transition(Cart => Placed, Unpaid => Paid)]            // two state parameters
    pub fn checkout(self) -> _ { (Placed, Paid) }
    #[transition(Cart => Placed else Failed)]                // an error state
    pub fn place(self) -> Result<_, _> { .. }
}
```

The hard case: `impl Order<Cart, Cart>` with `#[transition(Cart => Paid)]` names no parameter, and both are in `Cart`. A syntax either always names the parameter, names it only where needed (`P: Cart => Paid`), or leaves this case unsupported.

Things a syntax must also say: what happens to `#[transition]` outside such an impl, on a trait impl, on a method that changes one parameter twice, and whether an error state can go with several changes, where the error could be the data of one error state only.

**Record.**

Decided in the agent's batch of 2026-11-26 (commit 3ffc7ec), after nikessel handed the open questions of the sessions to the agent; no briefing question had been put to nikessel for transitions.

- **Refers to:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [MACRO-D001](../areas/MACRO.md#macro-d001) How an impl reads its struct; [TRANS-D006](../areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes

**Question.** How does an author mark a method as a transition, and say which state parameter it changes, from which state and to which?

- **Option** `method-attribute`: `transitions` on the impl and `transition(A => B)` on each method, also as `A => B, X => Y`, `A => B else F` and `P: A => B`.
  - **Gains:** The change reads beside the method it describes, existing users of the old crate keep their code, and the parameter name is written only where the old state does not tell.
  - **Costs:** Two attributes to learn, one of which does nothing alone, and the impl must sit apart from the struct, so it reaches the struct through a hidden macro.
  - **Shape** (summary):

    ```rust
    #[transitions] impl Order<Cart> { #[transition(Cart => Placed)] fn place(self) -> _ { Placed } }
    ```

- **Option** `module-attribute`: One attribute on a module that holds the whole machine.
  - **Gains:** The macro sees the struct and every impl at once, so it needs no link between them and can check the whole machine in one place.
  - **Costs:** The struct and all its transitions must live in one inline module, which rules out impls in other files and changes how the author lays out the crate.
  - **Shape** (summary):

    ```rust
    #[morphstate::machine] mod order { pub struct Order<S> { .. } impl Order<Cart> { #[transition(Cart => Placed)] fn place(self) -> _ { .. } } }
    ```

- **Option** `parameter-always`: Name the state parameter in each transition, as in `transition(S: A => B)`.
  - **Gains:** There is never a doubt which parameter changes, and the macro needs no matching of the old state against the impl's type.
  - **Costs:** Every transition grows by a name that the old state already tells in almost every case, and code from the old crate must be rewritten.
  - **Shape** (summary):

    ```rust
    #[transition(S: Cart => Placed)] fn place(self) -> _ { Placed }
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> An impl takes the transitions attribute, and each transition takes `transition(A => B)`, which may also name its state parameter.

- **Chosen:** `method-attribute`. Because: It is the old syntax, it reads beside the method, and the state parameter is named only where two state parameters share the old state.
- **Rejected:** `module-attribute`. Because: MACRO-D001 already rejects one module for the machine.
- **Rejected:** `parameter-always`. Because: The old state tells which state parameter changes in almost every case, so the name would add only length.
- **Taken on behalf of:** nikessel (high/likely, review when event `second-user` fires): It keeps nikessel's old syntax, and the optional name only adds a case the old crate could not express.

</details>

### <a id="trans-d002"></a>TRANS-D002 How the return type names the new value

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** major
- **Lock:** not locked
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code
- **Terms:** `placeholder`, `return type`, `transition`

**Summary.**

How the return type of a transition names the value in its new state: written out in full by the author, or with a placeholder that the macro fills in.

**Overview.**

The type of the new value follows from the impl's type and the transition attribute: in `impl<P> Order<Placed, P>`, `#[transition(Placed => Shipped)]` gives `Order<Shipped, P>`. A return type can repeat that, or leave it to the macro.

The old crate (EV-001) used `_` in place of the new value, inside `Result` and `Option` too. `_` in a return type is not valid Rust on its own (E0121): a macro has to replace it before the compiler sees it.

The kinds of return type are TRANS-D004; the type of the body is TRANS-D003.

**Detail.**

For `impl<P> Order<Placed, P>` and `#[transition(Placed => Shipped)]`:

\| Written \| Generated \|
\|---\|---\|
\| `-> _` \| `-> Order<Shipped, P>` \|
\| `-> Result<_, E>` \| `-> Result<Order<Shipped, P>, E>` \|
\| `-> Option<_>` \| `-> Option<Order<Shipped, P>>` \|
\| `-> Order<Shipped, P>` \| (the same, if written out) \|

The hard cases for a full type: an impl that leaves a state parameter to its default (TRANS-D006) must still write it, and the macro must check that what is written agrees with the attribute, or the two can drift. The hard cases for a placeholder: a reader of the source sees `_` and must look at the attribute or the docs for the type, and a tool that does not expand macros, such as an IDE without it, reports the `_` as an error.

**Record.**

Decided in the agent's batch of 2026-11-26 (commit 3ffc7ec), after nikessel handed the open questions of the sessions to the agent. The placeholder is the old crate's (EV-001).

- **Refers to:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition

**Question.** How does the return type of a transition name the value in its new state?

- **Option** `full-type`: The author writes the full return type, as in `-> Order<Shipped, P>`.
  - **Gains:** The source is plain Rust that any reader or tool understands, and the signature reads the same before and after expansion.
  - **Costs:** Every transition repeats the new state, the macro must check that the type and the attribute agree, and defaults left out of the impl must be spelled.
  - **Shape** (summary):

    ```rust
    #[transition(Placed => Shipped)] fn ship(self) -> Result<Order<Shipped, P>, E> { .. }
    ```

- **Option** `placeholder`: The author writes `-> _`, `-> Result<_, E>` or `-> Option<_>`, and the generated method has the full type.
  - **Gains:** Nothing is written twice, the type cannot disagree with the attribute, and an impl that leaves a default out needs no extra spelling.
  - **Costs:** The source shows `_` where Rust readers expect a type, and an IDE that does not expand macros sees invalid code.
  - **Shape** (summary):

    ```rust
    #[transition(Placed => Shipped)] fn ship(self) -> Result<_, E> { .. }
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> The return type of a transition names the new value with the placeholder, and morphstate writes out the full type.

- **Chosen:** `placeholder`. Because: The full type repeats what the transition attribute says, and the docs still show the full type.
- **Rejected:** `full-type`. Because: It repeats the transition attribute, and the macro would have to check that the two agree.
- **Taken on behalf of:** nikessel (high/likely, review when event `second-user` fires): It keeps nikessel's old syntax.

</details>

### <a id="trans-d003"></a>TRANS-D003 How the body of a transition runs

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** major
- **Lock:** not locked
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro; [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure
- **Terms:** `async`, `body`, `closure`, `return type`, `transition`

**Summary.**

How the body of a transition runs inside the generated method, which settles what `return` and `?` mean in it and whether it may move data out of the old state.

**Overview.**

The author writes a body that produces the data of the new state; the macro moves every other field across. So the body is not the whole method, and whatever wraps it decides what `return` and `?` act on.

The old crate (EV-001) ran the body inline for the infallible kind and in a closure that it wrapped for the fallible kinds, so `return` left the method in one kind and only the closure in another (EV-001, Weak points).

Two spikes give the facts every option has to live with: TRANS-E001 (hand-written code) and EV-005 (through a real proc macro). The body must be able to move a field of the old state while the other fields are still moved afterwards, and the recoverable kind of TRANS-D004 must still have `self` to hand back. The kinds and their return types are TRANS-D004; the edition support that follows is CRATE-D003.

**Detail.**

Facts from the spikes:

- A closure captures fields one by one on edition 2021 and later, and the whole of `self` on 2018. Which edition applies follows the span of the closure's tokens, not the user's crate: tokens a proc macro makes at `Span::call_site()` carry the macro crate's edition (EV-005).
- So a sync closure made by the macro may move `self.stage.address` on any edition, and the other fields move after it. An async closure's body keeps the user's tokens and fails on 2018 with E0382. Async closures are stable from Rust 1.85.
- In a closure with a declared return type, `return` and `?` act as in an ordinary function of that type. A body that moves out of `self` in the recoverable kind fails with E0382 where `self` is handed back, so rustc enforces that such a body only borrows.

A closure form, for `-> Result<_, E>`:

```rust
match (|| -> ::core::result::Result<Shipped, E> { <body> })() {
    Ok(d) => Ok(Order { id: self.id, stage: d, payment: self.payment }),
    Err(e) => Err(e),
}
```

An inline form puts `<body>` in the method itself, where `return` leaves the method with the type of the data. What any wrapper costs: a body cannot `yield`, cannot `break` out of the method, and a `const fn` cannot call a closure.

**Record.**

The question came from the agent's batch of decisions on 2026-11-26 (commit 3ffc7ec), after nikessel handed the open questions of the sessions to the agent; the spike TRANS-E001 was written for it by hand. An independent review of the spec later questioned three facts the spike had not shown through a macro; EV-005 checked them and corrected TRANS-E001's reason for leaving out edition 2018, which holds for async bodies only.

- **Refers to:** [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure; [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro; [CRATE-D003](../areas/CRATE.md#crate-d003) The oldest Rust release and the editions supported

**Question.** How does the body of a transition run inside the generated method, and what do `return` and `?` act on?

- **Option** `closure`: The body returns the data of the new state, as `Ok(Shipped { .. })`, and `return` and `?` act as in a function of that type.
  - **Gains:** `return` and `?` mean the same in every kind, the closure's declared type gives the body a type to infer against, and a sync body may move old data on any edition.
  - **Costs:** `return` returns the data, not the method's value, unlike an ordinary method; no `yield`, no `break` out, no `const fn`; async bodies need Rust 1.85 and edition 2021.
  - **Shape** (summary):

    ```rust
    let data = (|| -> Result<Shipped, E> { <body> })(); // then rebuild Order from data and self
    ```

- **Option** `inline-block`: Always a block inline in the generated method.
  - **Gains:** No closure, so a body may move old data on every edition, the method may be `const fn` or use labelled `break`, and the generated code is the simplest.
  - **Costs:** `return` and `?` leave the method with the type of the data, which does not match the method's return type, so neither can be used in a body.
  - **Shape** (summary):

    ```rust
    let data: Shipped = { <body> }; Order { stage: data, ..moved }
    ```

- **Option** `old-mix`: A block inline for the infallible kind and a closure that wraps in `Ok` for the others, as the old crate did.
  - **Gains:** Code written for the old crate keeps its meaning, and an infallible body has none of a closure's limits.
  - **Costs:** `return` leaves the method in one kind and only the closure in another, so moving a method between kinds changes what its body does.
  - **Shape** (summary):

    ```rust
    // infallible: { <body> } inline; fallible: (|| { <body> })() wrapped in Ok
    ```

- **Option** `wrap-tail`: A bare tail that the macro wraps in `Ok`.
  - **Gains:** A fallible body ends with the new data alone, as `Shipped { .. }`, with no `Ok(..)` to write, and `?` still works.
  - **Costs:** The tail gives the data while `return` must give a `Result`, so two exits of one body have different types.
  - **Shape** (summary):

    ```rust
    fn ship(self) -> Result<_, E> { check()?; Shipped { .. } } // macro adds Ok(..)
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> The body of a transition always runs in a closure with its return type written out, an async closure for an async method.

- **Chosen:** `closure`. Because: `return` and `?` then mean the same in every kind, and the body may still move the old data.
- **Rejected:** `inline-block`. Because: `return` and `?` would leave the method with the type of the data.
- **Rejected:** `old-mix`. Because: `return` means one thing in one kind and another in the next.
- **Rejected:** `wrap-tail`. Because: The tail and `return` would then disagree on what the body returns.
- **Taken on behalf of:** nikessel (medium, review when event `second-user` fires): It changes what a body means from the old crate, and nikessel may prefer bodies that return the whole value.

</details>

### <a id="trans-d004"></a>TRANS-D004 The kinds of transition

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** major
- **Lock:** not locked
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure
- **Terms:** `async`, `transition`

**Summary.**

Which return types a transition may have, and for each what happens to the old value when the transition fails: dropped, handed back, or moved to an error state.

**Overview.**

A transition can fail: a payment is refused, a parcel is lost. The caller then has the old value, nothing, or the value in some other state, and the return type is where Rust code says which. Each kind must also say what the body returns (TRANS-D003) and how several state parameters changing at once fit in.

The old crate (EV-001, Transition kinds) had five kinds, read from the return type, each also `async`, and a tuple of data for `A => B, X => Y`. The macro sees the return type as tokens only (MACRO-D002), so it can recognise `Result` and `Option` by name, but cannot know what an unknown type does with the value it wraps.

The placeholder `_` is TRANS-D002. TRANS-E001 showed which kinds Rust accepts with a closure body.

**Detail.**

The old crate's kinds, for `impl Order<Placed>` and `#[transition(Placed => Shipped)]`:

\| Written \| On failure \|
\|---\|---\|
\| `-> _` \| cannot fail \|
\| `-> Result<_, E>` \| `Err(e)`; the old value is dropped \|
\| `-> Result<_, (Self, E)>` \| `Err((self, e))`; the old value comes back unchanged, so the body may only borrow `self` \|
\| `#[transition(Placed => Shipped else Lost)] -> Result<_, _>` \| `Err(Order<Lost>)`, with the error as `Lost`'s data \|
\| `-> Option<_>` \| `None`; the old value is dropped \|

Hard cases, for any set of kinds read from tokens: `Self` can be recognised only as written, so `(Order<Placed>, E)` would be a plain error type. A `Result` recognised by its last segment would cover aliases such as `io::Result<_>`, but not an alias under another name. With several state parameters, an error state could hold only one parameter's data; what the others become on failure has no name. A kind that cannot fail returns a value that is easy to drop by mistake, unlike `Result` and `Option`, which are `#[must_use]`.

**Record.**

Decided in the agent's batch of 2026-11-26 (commit 3ffc7ec), after nikessel handed the open questions of the sessions to the agent.

- **Refers to:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure; [MACRO-D002](../areas/MACRO.md#macro-d002) Types the macros see only as tokens

**Question.** Which return types may a transition have, and what happens to the old value when it fails?

- **Option** `any-container`: Any return type with a `map` method over the new data.
  - **Gains:** One rule covers `Result`, `Option`, `Poll` and the author's own types, with no list of kinds to learn or keep up to date.
  - **Costs:** The macro cannot know what an unknown type's `map` does with the old value, so it cannot hand the old value back or move it to an error state.
  - **Shape** (summary):

    ```rust
    -> MyOutcome<_>   // generated: (|| <body>)().map(|d| Order { stage: d, .. })
    ```

- **Option** `old-kinds`: Five kinds by return type, each also async, with a tuple of data for several state parameters at once.
  - **Gains:** Each kind answers a different question of what happens to the old value on failure, the macro can check each one, and code from the old crate keeps working.
  - **Costs:** Five forms to learn and document, a return type outside them is refused, and an alias of `Result` under another name is not recognised.
  - **Shape** (summary):

    ```rust
    -> _ | -> Result<_, E> | -> Result<_, (Self, E)> | -> Result<_, _> with `else F` | -> Option<_>
    ```

- **Option** `result-self`: `Result<_, Self>` as a kind that hands back the old value with no error.
  - **Gains:** A caller whose only failure is "not now" gets the old value back without inventing an error type.
  - **Costs:** A sixth form, close to `Option<_>` and to `Result<_, (Self, E)>` with a unit error, so authors must pick among three near-equal shapes.
  - **Shape** (summary):

    ```rust
    #[transition(Placed => Shipped)] fn try_ship(self) -> Result<_, Self> { .. }
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> A transition returns the new value, or `Result` or `Option` of it, in the five kinds of the old crate, each also async.

- **Chosen:** `old-kinds`. Because: They are the kinds of the old crate, and each answers a different question of what happens to the old value on failure.
- **Rejected:** `any-container`. Because: The macro cannot know what a `map` of an unknown type does with the old value.
- **Rejected:** `result-self`. Because: `Option` and the kind with `Self` and an error cover it.
- **Taken on behalf of:** nikessel (high/likely, review when event `second-user` fires): They are nikessel's own kinds from the old crate.

</details>

### <a id="trans-d005"></a>TRANS-D005 Which receivers a transition takes

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code
- **Terms:** `transition`

**Summary.**

Which receivers a transition method may take: the value itself, a borrow, or a smart pointer such as `Box<Self>`.

**Overview.**

A transition changes the type of the value: `Order<Cart>` becomes `Order<Placed>`. The receiver decides what the caller gives up and what it gets back.

Session 1 (EV-002, Review of the needs) ruled that a transition moves the value by default, and that an author who needs the old value clones it before the call. The old crate (EV-001) took `self`.

The rule concerns methods with `#[transition]` only; other methods in a `#[transitions]` impl keep whatever receiver they have.

**Detail.**

What each receiver would mean:

- `self` / `mut self` (also written `self: Self`): the old value is consumed, the new one returned.
- `&mut self`: the borrowed place has type `Order<Cart>` and cannot hold an `Order<Placed>`; the method could only return a new value built from clones.
- `self: Box<Self>`: the method would return `Box<Order<Placed>>`, so the macro must rebuild the box around the new type, and the same for `Rc`, `Arc` and `Pin`.
- No receiver: nothing to change.

**Record.**

Decided in the agent's batch of 2026-11-26 (commit 3ffc7ec), after nikessel handed the open questions of the sessions to the agent; nikessel's session-1 ruling (EV-002) bears on it.

- **Refers to:** [EV-002](../needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

**Question.** Which receivers may a transition method take?

- **Option** `boxed`: `self: Box<Self>` and other smart receivers.
  - **Gains:** A large value kept on the heap changes state without being moved onto the stack, and a boxed value keeps its box.
  - **Costs:** The macro must rebuild each pointer type around the new type, which only `Box` allows simply; `Rc`, `Arc` and `Pin` need their own rules.
  - **Shape** (summary):

    ```rust
    #[transition(Cart => Placed)] fn place(self: Box<Self>) -> _ { Placed }   // -> Box<Order<Placed>>
    ```

- **Option** `by-value`: Only `self` and `mut self`.
  - **Gains:** The method consumes the value and returns it in the new type, which matches session 1's ruling and needs no clone, box or borrow in the generated code.
  - **Costs:** A caller holding only a borrow or a box must move the value out first, and a value behind `Rc` or `Arc` cannot change state in place.
  - **Shape** (summary):

    ```rust
    #[transition(Cart => Placed)] fn place(self) -> _ { Placed }
    ```

- **Option** `mut-ref`: `&mut self`.
  - **Gains:** A caller that holds only a mutable borrow, as inside a larger struct, can call the method without taking the value out.
  - **Costs:** A borrow cannot change the type of the place it borrows, so the method can only return a copy in the new state and leave the old value behind.
  - **Shape** (summary):

    ```rust
    #[transition(Cart => Placed)] fn place(&mut self) -> _ { Placed }
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> A transition takes `self` or `mut self`, and any other receiver is rejected.

- **Chosen:** `by-value`. Because: A transition changes the type of the value, which needs the value itself.
- **Rejected:** `boxed`. Because: The box would have to be rebuilt for the new type, and no need asks for it.
- **Rejected:** `mut-ref`. Because: A borrow cannot change the type of the value it borrows.
- **Taken on behalf of:** nikessel (high/very_likely, review when event `second-user` fires): Session 1 ruled that a transition moves the value.

</details>

### <a id="trans-d006"></a>TRANS-D006 How a transition finds the state parameter it changes

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** major
- **Lock:** not locked
- **Grounds:** [MACRO-D001](../areas/MACRO.md#macro-d001) How an impl reads its struct; [MACRO-D002](../areas/MACRO.md#macro-d002) Types the macros see only as tokens; [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `argument`, `impl`, `state`, `state parameter`, `transition`

**Summary.**

How a transition finds the state parameter it changes when its attribute names only the old state, and whether an impl may leave a state parameter to its default.

**Overview.**

`#[transition(Placed => Shipped)]` names states, not parameters. A struct may have several state parameters, and the impl's type gives each an argument: a concrete state, a type parameter of the impl, or nothing where the struct has a default. Something has to tie `Placed` to one of them.

The macro sees types as tokens only (MACRO-D002), so `Cart` and `crate::Cart` look different to it, while the compiler resolves both to one type. Under MACRO-D001 an impl can read the struct's tokens, defaults included; the old crate could not, and asked the author to write the default state out (EV-003, point 6 of what went wrong).

TRANS-D001 lets a transition name its parameter as `P: Cart => Paid`; this decision is about the transitions that do not.

**Detail.**

Cases to cover, with `#[typestate(S, P)] struct Order<S, P = Unpaid>`:

- `impl Order<Cart>` and `Cart => Placed`: `P` is left to its default, `Unpaid`.
- `impl Order<Cart, Unpaid>` and `Unpaid => Paid`: the default is written out.
- `impl<S: Stage> Order<S> { #[transition(S => Cancelled)] .. }`: the old state is a type parameter of the impl, so the transition starts from every state.
- `impl Order<Cart, Cart>` and `Cart => Paid`: two arguments match.
- `impl Order<crate::Cart>` and `Cart => Placed`: the same type spelled two ways.

The hard case for defaults: the tokens of a default resolve in the module of the impl, not of the struct, so `Unpaid` may name another type there. Generated code that spells a default out could add a check such as `let _: PhantomData<Self> = PhantomData::<Order<Cart, Unpaid>>;`, which fails to compile if the spellings disagree (MACRO-D002); code that never spells a default needs no such check.

**Record.**

The session-2 briefing (EV-003) noted the old crate's blindness to defaults. The question came from the agent's batch of decisions on 2026-11-26 (commit 3ffc7ec), after nikessel handed the open questions of the sessions to the agent.

- **Refers to:** [MACRO-D001](../areas/MACRO.md#macro-d001) How an impl reads its struct; [MACRO-D002](../areas/MACRO.md#macro-d002) Types the macros see only as tokens; [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states

**Question.** How does a transition that names no state parameter find the one it changes?

- **Option** `parameter-always`: Name the state parameter in each transition.
  - **Gains:** No matching at all: the name says which parameter changes, any spelling of the old state works, and no default needs to be read.
  - **Costs:** Every transition repeats a name that the old state tells in almost every case, and code from the old crate must be rewritten.
  - **Shape** (summary):

    ```rust
    #[transition(S: Cart => Placed)] fn place(self) -> _ { Placed }
    ```

- **Option** `spelling-with-defaults`: Match the old state token by token against each argument of the type of the impl, with the defaults of the struct filled in.
  - **Gains:** No name to write in the common case, an impl may leave a state parameter to its default, and a type parameter as old state gives a transition from every state.
  - **Costs:** `Cart` and `crate::Cart` do not match, two arguments in the same state need the name, and a spelled default needs a compile-time check of what it names.
  - **Shape** (summary):

    ```rust
    impl Order<Cart> { #[transition(Cart => Placed)] fn place(self) -> _ { Placed } }   // Order<Cart, Unpaid>
    ```

- **Option** `trait-matching`: Find the state parameter through traits at compile time.
  - **Gains:** The compiler, not the tokens, decides which argument holds the old state, so `Cart` and `crate::Cart` are the same.
  - **Costs:** It needs a trait for each state to dispatch on, which an open state parameter does not have, and errors come from trait resolution rather than from morphstate.
  - **Shape** (summary):

    ```rust
    impl<P> __ChangeOf<Cart> for Order<Cart, P> { type Param = __S; }   // one impl per state
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> morphstate finds the state parameter that a transition changes by matching its old state against the arguments of the type of the impl.

- **Chosen:** `spelling-with-defaults`. Because: The macro now sees the struct, so an impl that leaves a state to its default works, and a wrong match fails to compile.
- **Rejected:** `parameter-always`. Because: TRANS-D001 lets the author name it where the old state does not tell, which is rare.
- **Rejected:** `trait-matching`. Because: It needs a trait for each state, which an open state parameter does not have.
- **Taken on behalf of:** nikessel (medium, review when event `second-user` fires): Reading defaults is new, and spelling as the rule may surprise an author who writes the same state two ways.

</details>

## Reports

### <a id="trans-e001"></a>TRANS-E001 Spike: running a transition body in a closure

[body-closure-spike.md](../../areas/TRANS/reports/body-closure-spike.md)

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Grade:** high/very_likely, review when event `second-user` fires
- **Content reviewed at:** `af520f189943`

**Summary.**

A spike that tested, with hand-written code, whether a transition body can run in a closure: moving old data, `return` and `?`, and handing the old value back.

**Overview.**

Run on 2026-11-26 in a scratch crate outside the repository, `no_std` with `alloc`, with the code in the report. It found that moving out of the old state works on edition 2021 and later, that `return` and `?` act on the closure, and that rustc enforces that a recoverable body only borrows `self`. Its reason for leaving out edition 2018 was later corrected by EV-005, which ran the same cases through a real proc macro: it holds for async bodies only. TRANS-D003 and TRANS-D004 rest on it.

- **Refers to:** [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro; [TRANS-D003](../areas/TRANS.md#trans-d003) How the body of a transition runs

## Retired

- <a id="trans-s001"></a>TRANS-S001 Run a transition body in a closure: retired 2026-11-26 (finished)
