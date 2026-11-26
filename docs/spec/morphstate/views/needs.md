# morphstate: needs, groups, non-goals and dimensions

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

## User groups

### <a id="group-001"></a>GROUP-001 The author (nikessel)

> The author of morphstate, who writes Rust crates of their own with typestate APIs in them; they know Rust generics, traits and the typestate pattern.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Needs:** [NEED-001](needs.md#need-001) Methods only in valid states; [NEED-002](needs.md#need-002) Data held by its state; [NEED-003](needs.md#need-003) No code to move fields; [NEED-004](needs.md#need-004) Several independent states; [NEED-005](needs.md#need-005) State diagram in the documentation; [NEED-006](needs.md#need-006) No standard library needed; [NEED-007](needs.md#need-007) No unsafe code in the library; [NEED-008](needs.md#need-008) Errors that say what is wrong; [NEED-009](needs.md#need-009) Wrong code does not compile; [NEED-010](needs.md#need-010) No unsafe code generated

### <a id="group-002"></a>GROUP-002 Rust developers who want a typestate API

> Rust developers who write a typestate API in a library or an application, and know traits and generics but may not know how macros work.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Needs:** [NEED-001](needs.md#need-001) Methods only in valid states; [NEED-002](needs.md#need-002) Data held by its state; [NEED-003](needs.md#need-003) No code to move fields; [NEED-004](needs.md#need-004) Several independent states; [NEED-005](needs.md#need-005) State diagram in the documentation; [NEED-006](needs.md#need-006) No standard library needed; [NEED-007](needs.md#need-007) No unsafe code in the library; [NEED-008](needs.md#need-008) Errors that say what is wrong; [NEED-009](needs.md#need-009) Wrong code does not compile; [NEED-010](needs.md#need-010) No unsafe code generated

## Needs

### <a id="need-001"></a>NEED-001 Methods only in valid states

> morphstate SHALL let an author write a typestate type whose methods exist only in the states where calling them is valid.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-002"></a>NEED-002 Data held by its state

> morphstate SHALL let an author keep the data of one state inside that state.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-003"></a>NEED-003 No code to move fields

> morphstate SHALL let an author change the state of a value without writing the code that moves its other fields to the new value.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-004"></a>NEED-004 Several independent states

> morphstate SHALL let an author give a typestate type several independent states at once.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)

It rests on the report EV-001 (old-morphstate-overview.md).

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-005"></a>NEED-005 State diagram in the documentation

> morphstate SHALL let a reader of the documentation see the state machine of a typestate type as a diagram.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-006"></a>NEED-006 No standard library needed

> morphstate SHALL let an author use it in a crate without the standard library.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-007"></a>NEED-007 No unsafe code in the library

> morphstate SHALL let an author depend on it with no unsafe code in morphstate.

- **Status:** active since 2026-11-24
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-008"></a>NEED-008 Errors that say what is wrong

> morphstate SHALL let an author read, in each compile error from the macros, what is wrong at the place it is wrong.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-009"></a>NEED-009 Wrong code does not compile

> morphstate SHALL let an author rely on each call in a wrong state failing to compile.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-010"></a>NEED-010 No unsafe code generated

> morphstate SHALL let an author use its macros with unsafe code in the generated code only where the author wrote unsafe code.

- **Status:** active since 2026-11-24
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)

It rests on the report EV-002 (session-1-needs.md).


## Non-goals

### <a id="wont-001"></a>WONT-001 No builders that check fields

> morphstate generates no builder that checks at compile time that each field is set once.

- **Status:** active since 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months, as toulmin 0.6.0 recorded.
- **Last write:** 2026-11-23 created at options:human_first by nikessel

Crates such as bon and typed-builder do that well, and a builder of theirs can be the data inside a state.


### <a id="wont-003"></a>WONT-003 No graph at run time

> morphstate gives no view of the states and their moves at run time.

- **Status:** active since 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months, as toulmin 0.6.0 recorded.
- **Last write:** 2026-11-23 created at options:human_first by nikessel

The diagram serves a reader of the documentation, and no need asks a program to read the graph.


### <a id="wont-004"></a>WONT-004 No values from stored rows

> morphstate does not rebuild a typed value from stored data and checks no stored data.

- **Status:** active since 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months, as toulmin 0.6.0 recorded.
- **Last write:** 2026-11-23 created at options:human_first by nikessel

Storage belongs to the crate of the author, and statum covers it for those who need it.


### <a id="wont-005"></a>WONT-005 No traits generic over moves

> morphstate generates no trait for code that is generic over the moves of a type.

- **Status:** active since 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months, as toulmin 0.6.0 recorded.
- **Last write:** 2026-11-23 created at options:human_first by nikessel

No need asks for code generic over moves, and an author can write such a trait by hand.


### <a id="wont-006"></a>WONT-006 No enum as a typestate type

> morphstate does not accept an enum as a typestate type, and it accepts an enum as a state.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated

The variants of an enum are already a state at run time, and no need asks for both kinds of state on one type.


### <a id="wont-007"></a>WONT-007 No check of the whole graph

> morphstate does not check that the start leads to each state, or that each state leads to an end.

- **Status:** active since 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months, as toulmin 0.6.0 recorded.
- **Last write:** 2026-11-23 created at options:human_first by nikessel

The library checks each move on its own, and a check of the whole graph costs more than any need asks for.


### <a id="wont-008"></a>WONT-008 No state machine at run time

> morphstate keeps no state of a value as data at run time and handles no events.

- **Status:** active since 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months, as toulmin 0.6.0 recorded.
- **Last write:** 2026-11-23 created at options:human_first by nikessel

Crates such as rust-fsm and sm do that, and a typestate type is for a state the compiler knows.


## Dimensions

### <a id="dim-001"></a>DIM-001 Input the macros are given

> The code an author gives to a macro is code it accepts, or code it does not accept.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-23 created at options:human_first by nikessel
- **Kind:** fault
- **Degrees, mildest first:** accepted input; rejected input

## Reports

### <a id="ev-001"></a>EV-001 The previous morphstate, as read from its code

[old-morphstate-overview.md](../reports/old-morphstate-overview.md)

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-23 created at options:human_first by nikessel
- **Grade:** high, review 2027-01-26
- **Content reviewed at:** `9e0c037d6d94`

### <a id="ev-002"></a>EV-002 Session 1: needs and non-goals, as nikessel put them (2026-11-23)

[session-1-needs.md](../reports/session-1-needs.md)

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-23 created at options:human_first by nikessel
- **Grade:** high, review 2027-01-26
- **Content reviewed at:** `493356882cc3`

### <a id="ev-003"></a>EV-003 Session 2 briefing: modelling states

[session-2-states.md](../reports/session-2-states.md)

- **Status:** active since 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Grade:** medium, review 2027-01-26
- **Content reviewed at:** `095042153ef7`

### <a id="ev-004"></a>EV-004 Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features

[facts-2026-11-26.md](../reports/facts-2026-11-26.md)

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Grade:** high/likely, review when event `first-release` fires
- **Content reviewed at:** `230f26665a4f`

### <a id="ev-005"></a>EV-005 Spike: closures, async bodies and unsafe code through a real proc macro

[macro-spans-spike.md](../reports/macro-spans-spike.md)

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Grade:** high/very_likely, review when event `first-release` fires
- **Content reviewed at:** `2e6d82578e76`
