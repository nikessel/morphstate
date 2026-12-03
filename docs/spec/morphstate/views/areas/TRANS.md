# TRANS: Transitions

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

The methods that change the state of a value: how an author declares them, what their bodies mean, and what each kind returns.

- **Risk:** high
- **May depend on:** [CRATE](../areas/CRATE.md) The crate, [MACRO](../areas/MACRO.md) How the macros read code and meet, [TYPE](../areas/TYPE.md) The typestate type
- **Autonomy:** default autonomous, ceiling autonomous
- **Deferred:** build until when event `code-pr` fires: The code comes in its own pull request on top of this spec, so that the spec is reviewed first.
- **Deferred:** review until when event `first-release` fires: The deferred build landed with the code pull request, which nikessel went over and merged, so the area is next checked when morphstate is published.

## Requirements

### <a id="trans-r001"></a>TRANS-R001 A transition returns the value in the new state

> WHEN an author marks a method with the transition attribute, morphstate SHALL generate a method that returns the value in the new state.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions; [TRANS-D002](../areas/TRANS.md#trans-d002) The return type uses the placeholder
- **Terms:** `author`, `state`, `transition attribute`
- **Implemented in:** `src/transition.rs::build`
- **Enforced in:** test: `tests/shared/checks.rs::a_transition_returns_the_value_in_its_new_state`
- **Code mode:** autonomous

### <a id="trans-r002"></a>TRANS-R002 Plain fields move unchanged

> WHEN a transition changes a state parameter, morphstate SHALL move each field that names no state parameter into the new value unchanged.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TYPE-D003](../areas/TYPE.md#type-d003) Three roles of a field; any other use of a state parameter is rejected
- **Terms:** `move`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::literal`
- **Enforced in:** test: `tests/shared/checks.rs::plain_fields_move_unchanged`
- **Code mode:** autonomous

### <a id="trans-r003"></a>TRANS-R003 The new data goes into the data field

> WHEN a transition changes a state parameter, morphstate SHALL put the data that the body returns into the data field of that state parameter.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-002](../needs.md#need-002) Data held by its state
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) The body runs in a closure that returns the new data; [TYPE-D002](../areas/TYPE.md#type-d002) The data of a state lives in the field typed by its state parameter
- **Terms:** `body`, `data field`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::literal`
- **Enforced in:** test: `tests/shared/checks.rs::the_new_data_goes_into_the_data_field`
- **Code mode:** autonomous

### <a id="trans-r004"></a>TRANS-R004 Marker fields are made anew

> WHEN a transition changes a state parameter, morphstate SHALL make each marker field that names it anew.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TYPE-D003](../areas/TYPE.md#type-d003) Three roles of a field; any other use of a state parameter is rejected
- **Terms:** `marker field`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::literal`
- **Enforced in:** test: `tests/shared/checks.rs::marker_fields_are_made_anew`
- **Code mode:** autonomous

### <a id="trans-r005"></a>TRANS-R005 Unnamed state parameters keep their state

> morphstate SHALL keep the state of each state parameter that a transition does not change.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-004](../needs.md#need-004) Several independent states
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `state`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::<Impl<'a>>::type_with`, `src/transition.rs::literal`
- **Enforced in:** test: `tests/shared/checks.rs::a_state_parameter_not_named_keeps_its_state`
- **Code mode:** autonomous

### <a id="trans-r006"></a>TRANS-R006 The body runs as a closure

> morphstate SHALL run the body of a transition as a closure.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) The body runs in a closure that returns the new data; [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure
- **Terms:** `body`, `closure`, `transition`
- **Implemented in:** `src/transition.rs::build`
- **Enforced in:** test: `tests/shared/checks.rs::return_and_question_mark_act_on_the_body`
- **Code mode:** autonomous

`return` and `?` in the body act on the closure, as in an ordinary function of the return type that TRANS-R007 gives it.


### <a id="trans-r007"></a>TRANS-R007 The return type of the body closure

> morphstate SHALL give the closure of a transition body the return type of the transition with the new data in place of its first placeholder.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TRANS-D002](../areas/TRANS.md#trans-d002) The return type uses the placeholder; [TRANS-D003](../areas/TRANS.md#trans-d003) The body runs in a closure that returns the new data
- **Terms:** `body`, `closure`, `placeholder`, `return type`, `transition`
- **Implemented in:** `src/transition.rs::build`, `src/tokens.rs::fill_placeholders`
- **Enforced in:** test: `tests/ui/fail/body_type.rs`, test: `src/tests/snapshots.rs::expansions`
- **Code mode:** autonomous

### <a id="trans-r008"></a>TRANS-R008 The body of a recoverable transition returns the error alone

> WHERE a transition returns `Self` with its error, morphstate SHALL give the closure of its body the error alone as its error type.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) The body runs in a closure that returns the new data; [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `body`, `closure`, `transition`
- **Implemented in:** `src/transition.rs::build`, `src/transition.rs::kind_of`
- **Enforced in:** test: `tests/shared/checks.rs::a_failed_transition_hands_back_the_old_value`
- **Code mode:** autonomous

### <a id="trans-r009"></a>TRANS-R009 The body of a transition with an error state returns its data

> WHERE a transition has an error state, morphstate SHALL give the closure of its body the data of the error state as its error type.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) The body runs in a closure that returns the new data; [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `body`, `closure`, `error state`, `transition`
- **Implemented in:** `src/transition.rs::build`
- **Enforced in:** test: `tests/shared/checks.rs::a_failed_transition_goes_to_its_error_state`
- **Code mode:** autonomous

### <a id="trans-r010"></a>TRANS-R010 An async body runs as an async closure

> WHERE a transition is async, morphstate SHALL run its body as an async closure.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) The body runs in a closure that returns the new data; [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro; [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure
- **Terms:** `async`, `body`, `closure`, `transition`
- **Implemented in:** `src/transition.rs::build`
- **Enforced in:** test: `tests/shared/checks.rs::async_transitions_of_each_kind`
- **Code mode:** autonomous

### <a id="trans-r011"></a>TRANS-R011 The body may move the old data

> morphstate SHALL let the body of a transition move the data of the old state into the new data.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-002](../needs.md#need-002) Data held by its state
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) The body runs in a closure that returns the new data; [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure
- **Terms:** `body`, `move`, `state`, `transition`
- **Implemented in:** `src/transition.rs::build`
- **Enforced in:** test: `tests/shared/checks.rs::the_body_moves_the_old_data`
- **Code mode:** autonomous

### <a id="trans-r012"></a>TRANS-R012 A failed Result transition returns the error alone

> WHERE a transition returns Result with neither `Self` in its error nor an error state, WHEN it fails, morphstate SHALL return the error alone.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `Result`, `error state`, `transition`
- **Implemented in:** `src/transition.rs::build`
- **Enforced in:** test: `tests/shared/checks.rs::a_failed_result_transition_returns_the_error_alone`
- **Code mode:** autonomous

### <a id="trans-r013"></a>TRANS-R013 A failed transition can hand back the old value

> WHEN a transition that returns Self with its error fails, morphstate SHALL return the old value unchanged with the error.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition; [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure
- **Terms:** `Self`, `transition`
- **Implemented in:** `src/transition.rs::build`
- **Enforced in:** test: `tests/shared/checks.rs::a_failed_transition_hands_back_the_old_value`
- **Code mode:** autonomous

### <a id="trans-r014"></a>TRANS-R014 A failed transition can go to its error state

> WHEN a transition with an error state fails, morphstate SHALL return the value in the error state with the error as its data.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-003](../needs.md#need-003) No code to move fields
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions; [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `error state`, `transition`
- **Implemented in:** `src/transition.rs::build`
- **Enforced in:** test: `tests/shared/checks.rs::a_failed_transition_goes_to_its_error_state`
- **Code mode:** autonomous

### <a id="trans-r015"></a>TRANS-R015 A failed Option transition returns None alone

> WHEN a transition that returns Option fails, morphstate SHALL return None alone.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `None`, `Option`, `transition`
- **Implemented in:** `src/transition.rs::build`
- **Enforced in:** test: `tests/shared/checks.rs::a_failed_option_transition_returns_none`
- **Code mode:** autonomous

### <a id="trans-r016"></a>TRANS-R016 Async transitions

> morphstate SHALL accept async methods as transitions.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D003](../areas/TRANS.md#trans-d003) The body runs in a closure that returns the new data; [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `async`, `transition`
- **Implemented in:** `src/transition.rs::build`
- **Enforced in:** test: `tests/shared/checks.rs::async_transitions_of_each_kind`
- **Code mode:** autonomous

### <a id="trans-r017"></a>TRANS-R017 Several state parameters change from one tuple

> WHEN a transition names a change of several state parameters, morphstate SHALL take the new data of each from one tuple that the body returns.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-004](../needs.md#need-004) Several independent states
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions; [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `body`, `state parameter`, `transition`, `tuple`
- **Implemented in:** `src/transition.rs::build`
- **Enforced in:** test: `tests/shared/checks.rs::several_state_parameters_change_from_one_tuple`
- **Code mode:** autonomous

### <a id="trans-r018"></a>TRANS-R018 A transition takes self by value

> IF a transition takes its value other than by self, THEN morphstate SHALL reject the method.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D005](../areas/TRANS.md#trans-d005) A transition takes self by value
- **Terms:** `self`, `transition`
- **Implemented in:** `src/transition.rs::expand`
- **Enforced in:** test: `tests/ui/fail/receiver.rs`, test: `tests/shared/checks.rs::a_receiver_may_be_written_with_its_type`
- **Code mode:** autonomous

### <a id="trans-r019"></a>TRANS-R019 Transitions from a default state

> WHERE an impl leaves a state parameter to its default, morphstate SHALL accept a transition from that default state.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-004](../needs.md#need-004) Several independent states
- **Cites:** [TRANS-D006](../areas/TRANS.md#trans-d006) The old state is found by its spelling, through defaults
- **Terms:** `default`, `impl`, `state`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::<Impl<'a>>::argument`, `src/transition.rs::resolve`, `src/tokens.rs::substitute`
- **Enforced in:** test: `tests/shared/checks.rs::a_transition_from_a_default_state`, test: `tests/shared/checks.rs::a_default_names_the_impls_arguments`
- **Code mode:** autonomous

### <a id="trans-r020"></a>TRANS-R020 Transitions from any state

> WHERE the old state of a transition is a type parameter of its impl, morphstate SHALL accept the transition from each state.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D006](../areas/TRANS.md#trans-d006) The old state is found by its spelling, through defaults
- **Terms:** `impl`, `state`, `transition`, `type parameter`
- **Implemented in:** `src/transition.rs::resolve`
- **Enforced in:** test: `tests/shared/checks.rs::a_transition_from_any_state`
- **Code mode:** autonomous

### <a id="trans-r021"></a>TRANS-R021 Transitions are must_use

> morphstate SHALL mark each transition that returns the new value alone as must_use.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (only the generated code shows the attribute)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `must_use`, `transition`
- **Implemented in:** `src/transition.rs::build`
- **Enforced in:** test: `tests/ui/fail/must_use.rs`
- **Code mode:** autonomous

### <a id="trans-r022"></a>TRANS-R022 A transition attribute outside a transitions impl is rejected

> IF a transition attribute is on a method outside an impl with the transitions attribute, THEN morphstate SHALL reject the method.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `impl`, `transition attribute`, `transitions attribute`
- **Implemented in:** `src/transitions.rs::expand_outside`, `src/lib.rs:307-325`
- **Enforced in:** test: `tests/ui/fail/transition_outside.rs`
- **Code mode:** autonomous

### <a id="trans-r023"></a>TRANS-R023 Other methods stay unchanged

> morphstate SHALL leave each method of an impl with the transitions attribute that has no transition attribute unchanged.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-001](../needs.md#need-001) Methods only in valid states
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `impl`, `transition attribute`, `transitions attribute`
- **Implemented in:** `src/transitions.rs::expand_impl`
- **Enforced in:** test: `tests/shared/checks.rs::other_methods_stay_unchanged`
- **Code mode:** autonomous

### <a id="trans-r024"></a>TRANS-R024 An old state the impl does not have is rejected

> IF the type of an impl has no argument that matches the old state of a transition, THEN morphstate SHALL reject the transition.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D006](../areas/TRANS.md#trans-d006) The old state is found by its spelling, through defaults
- **Terms:** `argument`, `impl`, `state`, `transition`
- **Implemented in:** `src/transition.rs::resolve`, `src/tokens.rs::spell`
- **Enforced in:** test: `tests/ui/fail/unknown_old_state.rs`
- **Code mode:** autonomous

### <a id="trans-r025"></a>TRANS-R025 A transition may name its state parameter

> WHERE a transition names its state parameter, morphstate SHALL change that state parameter.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only running the generated code shows what a transition returns)
- **Refines:** [NEED-004](../needs.md#need-004) Several independent states
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::resolve`
- **Enforced in:** test: `tests/shared/checks.rs::a_transition_names_its_state_parameter`
- **Code mode:** autonomous

### <a id="trans-r026"></a>TRANS-R026 An old state that matches several arguments is rejected

> WHERE a transition names no state parameter, IF its old state matches several arguments of its impl type, THEN morphstate SHALL reject the transition.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Also refines:** [NEED-004](../needs.md#need-004) Several independent states, because the clash comes from several state parameters sharing a state
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions; [TRANS-D006](../areas/TRANS.md#trans-d006) The old state is found by its spelling, through defaults
- **Terms:** `argument`, `impl`, `state`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::resolve`
- **Enforced in:** test: `tests/ui/fail/ambiguous_old_state.rs`
- **Code mode:** autonomous

### <a id="trans-r027"></a>TRANS-R027 A return type of no allowed form is rejected

> IF a transition has a return type that its transition attribute does not allow, THEN morphstate SHALL reject the return type.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `return type`, `transition`, `transition attribute`
- **Implemented in:** `src/transition.rs::kind_of`
- **Enforced in:** test: `tests/ui/fail/return_type.rs`
- **Code mode:** autonomous

### <a id="trans-r028"></a>TRANS-R028 A named state parameter must have the old state

> IF a transition names a state parameter whose argument is not its old state, THEN morphstate SHALL reject the transition.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `argument`, `state`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::resolve`
- **Enforced in:** test: `tests/ui/fail/named_parameter.rs`
- **Code mode:** autonomous

### <a id="trans-r029"></a>TRANS-R029 One change for each state parameter

> IF a transition changes one state parameter twice, THEN morphstate SHALL reject the transition.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::resolve`
- **Enforced in:** test: `tests/ui/fail/changed_twice.rs`
- **Code mode:** autonomous

### <a id="trans-r030"></a>TRANS-R030 A trait impl is rejected

> IF the transitions attribute is on a trait impl, THEN morphstate SHALL reject the impl.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [MACRO-D001](../areas/MACRO.md#macro-d001) Link an impl to its struct through the macro namespace; [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions
- **Terms:** `impl`, `trait`, `transitions attribute`
- **Implemented in:** `src/transitions.rs::expand`
- **Enforced in:** test: `tests/ui/fail/trait_impl.rs`
- **Code mode:** autonomous

### <a id="trans-r031"></a>TRANS-R031 A spelled default is checked

> WHERE generated code spells out a default of a state parameter, morphstate SHALL make the build fail unless the spelling names that default.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-009](../needs.md#need-009) Wrong code does not compile
- **Cites:** [MACRO-D002](../areas/MACRO.md#macro-d002) Guesses from tokens are confirmed by the compiler; [TRANS-D006](../areas/TRANS.md#trans-d006) The old state is found by its spelling, through defaults
- **Terms:** `code`, `default`, `state parameter`
- **Implemented in:** `src/transition.rs::build`, `src/transition.rs::<Impl<'_>>::spelled_through`
- **Enforced in:** test: `tests/shared/checks.rs::a_spelled_default_is_the_default`, test: `tests/ui/fail/spelled_default_elsewhere.rs`
- **Code mode:** autonomous

### <a id="trans-r032"></a>TRANS-R032 An error state goes with one change

> IF a transition with an error state changes several state parameters, THEN morphstate SHALL reject the transition.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only a build of sample input shows what the macros accept or reject)
- **Refines:** [NEED-008](../needs.md#need-008) Errors that say what is wrong
- **Cites:** [TRANS-D001](../areas/TRANS.md#trans-d001) Syntax of transitions; [TRANS-D004](../areas/TRANS.md#trans-d004) The kinds of transition
- **Terms:** `error state`, `state parameter`, `transition`
- **Implemented in:** `src/transition.rs::expand`
- **Enforced in:** test: `tests/ui/fail/error_state_with_several_changes.rs`
- **Code mode:** autonomous

## Decisions

### <a id="trans-d001"></a>TRANS-D001 Syntax of transitions

> An impl takes the transitions attribute, and each transition takes `transition(A => B)`, which may also name its state parameter.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `method-attribute`: `transitions` on the impl and `transition(A => B)` on each method, also as `A => B, X => Y`, `A => B else F` and `P: A => B`. Because: It is the old syntax, it reads beside the method, and the state parameter is named only where two state parameters share the old state.
- **Rejected:** `module-attribute`: One attribute on a module that holds the whole machine. Because: MACRO-D001 already rejects one module for the machine.
- **Rejected:** `parameter-always`: Name the state parameter in each transition, as in `transition(S: A => B)`. Because: The old state tells which state parameter changes in almost every case, so the name would add only length.
- **Lock-in:** costly
- **Grounds:** [MACRO-D001](../areas/MACRO.md#macro-d001) Link an impl to its struct through the macro namespace; [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code
- **Terms:** `impl`, `state parameter`, `transition`, `transitions attribute`
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): It keeps nikessel's old syntax, and the optional name only adds a case the old crate could not express.

Shape: `#[transitions] impl<P> Order<Placed, P> { #[transition(Placed => Shipped)] pub fn ship(self, tracking: String) -> _ { Shipped { address: self.stage.address, tracking } } }`. Several state parameters at once: `#[transition(Placed => Shipped, Unpaid => Paid)]`, whose body returns a tuple (TRANS-D004). An error state: `#[transition(Placed => Shipped else Failed)] fn ship(self) -> Result<_, _>`, where failure puts the value in `Failed` with the error as its data. Naming the parameter: `impl Order<Cart, Cart>` with two state parameters in the same state needs `#[transition(P: Cart => Paid)]`; without the name, TRANS-D006 cannot tell which to change and rejects it. The old crate (EV-001) used the same attribute names; the session-2 briefing left this case to session 3. The `#[transitions]` attribute is what MACRO-D001 routes through the struct's hidden macro. Lock-in costly: the syntax is public.


### <a id="trans-d002"></a>TRANS-D002 The return type uses the placeholder

> The return type of a transition names the new value with the placeholder, and morphstate writes out the full type.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `placeholder`: The author writes `-> _`, `-> Result<_, E>` or `-> Option<_>`, and the generated method has the full type. Because: The full type repeats what the transition attribute says, and the docs still show the full type.
- **Rejected:** `full-type`: The author writes the full return type, as in `-> Order<Shipped, P>`. Because: It repeats the transition attribute, and the macro would have to check that the two agree.
- **Lock-in:** costly
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code
- **Terms:** `placeholder`, `return type`, `transition`
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): It keeps nikessel's old syntax.

The old crate used `_` the same way (EV-001). Substitution: the impl's self type `Order<Placed, P>` with `Placed` replaced by `Shipped` gives `Order<Shipped, P>`; the generated signature reads `-> Order<Shipped, P>`, `-> Result<Order<Shipped, P>, E>`, and so on, which rustdoc shows. `_` in return position is not valid Rust, so a method without `#[transition]` cannot use it by accident. Lock-in costly: the syntax is public.


### <a id="trans-d003"></a>TRANS-D003 The body runs in a closure that returns the new data

> The body of a transition always runs in a closure with its return type written out, an async closure for an async method.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `closure`: The body returns the data of the new state, as `Ok(Shipped { .. })`, and `return` and `?` act as in a function of that type. Because: `return` and `?` then mean the same in every kind, and the body may still move the old data.
- **Rejected:** `inline-block`: Always a block inline in the generated method. Because: `return` and `?` would leave the method with the type of the data.
- **Rejected:** `old-mix`: A block inline for the infallible kind and a closure that wraps in `Ok` for the others, as the old crate did. Because: `return` means one thing in one kind and another in the next.
- **Rejected:** `wrap-tail`: A bare tail that the macro wraps in `Ok`. Because: The tail and `return` would then disagree on what the body returns.
- **Lock-in:** costly
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [EV-005](../needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro; [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure
- **Terms:** `async`, `body`, `closure`, `return type`, `transition`
- **Taken on behalf of:** nikessel (medium, review when event `first-release` fires): It changes what a body means from the old crate, and nikessel may prefer bodies that return the whole value.

Shape of the generated code for `#[transition(Placed => Shipped)] fn try_ship(self, t: &str) -> Result<_, E> { if t.is_empty() { return Err(E); } Ok(Shipped { address: self.stage.address, tracking: t.into() }) }`: `match (\|\| -> ::core::result::Result<Shipped, E> { <body> })() { Ok(d) => Ok(Order { id: self.id, stage: d, payment: self.payment }), Err(e) => Err(e) }`. The declared return type of the closure, by kind (TRANS-D004), with D the new data (a tuple for several state parameters): (1) `-> _` gives D; (2) `Result<_, E>` gives `Result<D, E>`; (3) `Result<_, (Self, E)>` gives `Result<D, E>`, and the macro pairs the error with `self`; (4) `else F` with `Result<_, _>` gives `Result<D, F_data>`; (5) `Option<_>` gives `Option<D>`. An async method runs its body as `(async \|\| -> T { <body> })().await`; async closures are stable from Rust 1.85. The spikes (TRANS-E001, then EV-005 through a real macro) showed: `?` and `return` act on the closure; the recoverable kind (3) needs the body to borrow only, which rustc enforces; what a closure captures follows the edition of the closure's span. The macro makes the closure tokens at `Span::call_site()`, which carry morphstate's edition 2024, so a sync body may move `self.stage.address` and the other fields move after it, on any user edition. An async body keeps the user's edition inside the async closure and fails on 2018 with E0382, so CRATE-D003 supports editions 2021 and 2024. Costs: a closure cannot `yield` or `break` out of the method; `return` in a body returns the data, not the value, which differs from an ordinary method and must be documented. The old crate (EV-001) mixed inline and closure, so `return` in the infallible kind left the method while in the fallible kind it was wrapped. Lock-in costly: the meaning of a body is public.


Found while building: a state parameter may have no data field, only `PhantomData` markers. Its body still returns a value of the new state, as `-> _ { Open }`, so that the closure has the same type in every case; the generated code drops that value and makes each marker anew. The context above says the closure returns the data of the new state, which holds for a state parameter with a data field.


### <a id="trans-d004"></a>TRANS-D004 The kinds of transition

> A transition returns the new value, or `Result` or `Option` of it, in the five kinds of the old crate, each also async.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `old-kinds`: Five kinds by return type, each also async, with a tuple of data for several state parameters at once. Because: They are the kinds of the old crate, and each answers a different question of what happens to the old value on failure.
- **Rejected:** `any-container`: Any return type with a `map` method over the new data. Because: The macro cannot know what a `map` of an unknown type does with the old value.
- **Rejected:** `result-self`: `Result<_, Self>` as a kind that hands back the old value with no error. Because: `Option` and the kind with `Self` and an error cover it.
- **Lock-in:** costly
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [TRANS-E001](../areas/TRANS.md#trans-e001) Spike: running a transition body in a closure
- **Terms:** `async`, `transition`
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): They are nikessel's own kinds from the old crate.

Kinds, by the declared return type: (1) `-> _`: the body returns the new data. (2) `-> Result<_, E>`: on `Err(e)` the old value is dropped and `Err(e)` returned. (3) `-> Result<_, (Self, E)>`, recognised by the token `Self` (MACRO-D002): on `Err(e)` the old value comes back unchanged as `Err((self, e))`; the body may only borrow `self` (TRANS-E001). (4) `#[transition(A => B else F)] -> Result<_, _>`: on `Err(e)` the value moves to state `F` with `e` as F's data, so the return type is `Result<Order<B>, Order<F>>`, and the second `_` stands for that value. (5) `-> Option<_>`: on `None` the old value is dropped. Each may be `async fn`; the body then runs in an async closure (TRANS-D003). With several state parameters (`A => B, X => Y`) the body returns `(B_data, Y_data)` in place of the data. Generated methods of kind (1) get `#[must_use]`; `Result` and `Option` are must_use already. Any other return type, a type alias of one of these included, is rejected, as is `else F` with a kind other than `Result<_, _>`. These are the old crate's kinds (EV-001).


Found while building: the context above does not say what `else F` means when a transition changes several state parameters, as in `#[transition(Cart => Placed, Unpaid => Paid else Lost)]`. The error is the data of one error state, so it could stand in for only one of the state parameters, and the others would need a state of their own on failure that nothing names. Such a transition is rejected, at `else`, with the advice to split it or leave out `else`. A later version can give it a meaning without breaking code that compiles now.


### <a id="trans-d005"></a>TRANS-D005 A transition takes self by value

> A transition takes `self` or `mut self`, and any other receiver is rejected.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `by-value`: Only `self` and `mut self`. Because: A transition changes the type of the value, which needs the value itself.
- **Rejected:** `boxed`: `self: Box<Self>` and other smart receivers. Because: The box would have to be rebuilt for the new type, and no need asks for it.
- **Rejected:** `mut-ref`: `&mut self`. Because: A borrow cannot change the type of the value it borrows.
- **Lock-in:** cheap
- **Grounds:** [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code
- **Terms:** `transition`
- **Taken on behalf of:** nikessel (high/very_likely, review when event `first-release` fires): Session 1 ruled that a transition moves the value.

Moving the value is the meaning of a transition in session 1 (EV-002, Review of the needs: a transition moves the value by default; an author who needs the old value clones it first). `self: Box<Self>` could be added later. A method in a `#[transitions]` impl without `#[transition]` keeps any receiver.


### <a id="trans-d006"></a>TRANS-D006 The old state is found by its spelling, through defaults

> morphstate finds the state parameter that a transition changes by matching its old state against the arguments of the type of the impl.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `spelling-with-defaults`: Match the old state token by token against each argument of the type of the impl, with the defaults of the struct filled in. Because: The macro now sees the struct, so an impl that leaves a state to its default works, and a wrong match fails to compile.
- **Rejected:** `parameter-always`: Name the state parameter in each transition. Because: TRANS-D001 lets the author name it where the old state does not tell, which is rare.
- **Rejected:** `trait-matching`: Find the state parameter through traits at compile time. Because: It needs a trait for each state, which an open state parameter does not have.
- **Lock-in:** costly
- **Grounds:** [MACRO-D001](../areas/MACRO.md#macro-d001) Link an impl to its struct through the macro namespace; [MACRO-D002](../areas/MACRO.md#macro-d002) Guesses from tokens are confirmed by the compiler; [EV-003](../needs.md#ev-003) Session 2 briefing: modelling states
- **Terms:** `argument`, `impl`, `state`, `state parameter`, `transition`
- **Taken on behalf of:** nikessel (medium, review when event `first-release` fires): Reading defaults is new, and spelling as the rule may surprise an author who writes the same state two ways.

With `#[typestate(S, P = Unpaid)] struct Order<S, P = Unpaid>`, `#[transitions] impl Order<Cart>` is `Order<Cart, Unpaid>`; the old crate could not see the default and asked the author to write the state out (EV-003, point 6 of what went wrong). Through MACRO-D001 the struct's tokens are at hand, so the default fills the gap. The old state may be a type parameter of the impl: `impl<S: Stage> Order<S> { #[transition(S => Cancelled)] fn cancel(self) -> _ }` is a transition from every state. Spelling means tokens: `Cart` and `crate::Cart` do not match, which gives an error at the transition ("`crate::Cart` is not an argument of `Order<Cart>`"). Two arguments with the same spelling need the parameter name (TRANS-D001). The tokens of a default resolve in the module of the impl, not of the struct, so per MACRO-D002 each default the generated code spells out is checked against the impl's own type, and a wrong match fails to compile.


The context above writes the default in the attribute, as `#[typestate(S, P = Unpaid)]`; that is a slip. The attribute takes no defaults: a default is written on the struct, as `#[typestate(S, P)] struct Order<S, P = Unpaid>`, and the macro reads it from there.


## Reports

### <a id="trans-e001"></a>TRANS-E001 Spike: running a transition body in a closure

[body-closure-spike.md](../../areas/TRANS/reports/body-closure-spike.md)

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Grade:** high/very_likely, review when event `first-release` fires
- **Content reviewed at:** `dd525a8200cf`

## Retired

- <a id="trans-s001"></a>TRANS-S001 Run a transition body in a closure: retired 2026-11-26 (finished)
