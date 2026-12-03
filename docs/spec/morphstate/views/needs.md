# morphstate: needs, groups, non-goals and dimensions

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

## User groups

### <a id="group-001"></a>GROUP-001 The author (nikessel)

> The author of morphstate, who writes Rust crates of their own with typestate APIs in them; they know Rust generics, traits and the typestate pattern.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Needs:** [NEED-001](needs.md#need-001) Methods only in valid states; [NEED-002](needs.md#need-002) Data held by its state; [NEED-003](needs.md#need-003) No code to move fields; [NEED-004](needs.md#need-004) Several independent states; [NEED-005](needs.md#need-005) State diagram in the documentation; [NEED-006](needs.md#need-006) No standard library needed; [NEED-007](needs.md#need-007) No unsafe code in the library; [NEED-008](needs.md#need-008) Errors that say what is wrong; [NEED-009](needs.md#need-009) Wrong code does not compile; [NEED-010](needs.md#need-010) No unsafe code generated

### <a id="group-002"></a>GROUP-002 Rust developers who want a typestate API

> Rust developers who write a typestate API in a library or an application, and know traits and generics but may not know how macros work.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Needs:** [NEED-001](needs.md#need-001) Methods only in valid states; [NEED-002](needs.md#need-002) Data held by its state; [NEED-003](needs.md#need-003) No code to move fields; [NEED-004](needs.md#need-004) Several independent states; [NEED-005](needs.md#need-005) State diagram in the documentation; [NEED-006](needs.md#need-006) No standard library needed; [NEED-007](needs.md#need-007) No unsafe code in the library; [NEED-008](needs.md#need-008) Errors that say what is wrong; [NEED-009](needs.md#need-009) Wrong code does not compile; [NEED-010](needs.md#need-010) No unsafe code generated

## Needs

### <a id="need-001"></a>NEED-001 Methods only in valid states

> morphstate SHALL let an author write a typestate type whose methods exist only in the states where calling them is valid.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [MACRO-R001](areas/MACRO.md#macro-r001) An impl may be in any module; [TRANS-R001](areas/TRANS.md#trans-r001) A transition returns the value in the new state; [TRANS-R010](areas/TRANS.md#trans-r010) An async body runs as an async closure; [TRANS-R012](areas/TRANS.md#trans-r012) A failed Result transition returns the error alone; [TRANS-R015](areas/TRANS.md#trans-r015) A failed Option transition returns None alone; [TRANS-R016](areas/TRANS.md#trans-r016) Async transitions; [TRANS-R020](areas/TRANS.md#trans-r020) Transitions from any state; [TRANS-R021](areas/TRANS.md#trans-r021) Transitions are must_use; [TRANS-R023](areas/TRANS.md#trans-r023) Other methods stay unchanged; [TYPE-R001](areas/TYPE.md#type-r001) The attribute names the state parameters; [TYPE-R002](areas/TYPE.md#type-r002) Other generic parameters pass through; [TYPE-R006](areas/TYPE.md#type-r006) A state list generates a trait; [TYPE-R009](areas/TYPE.md#type-r009) The trait of a state list has the visibility of the struct; [TYPE-R010](areas/TYPE.md#type-r010) Tuple structs; [TYPE-R014](areas/TYPE.md#type-r014) Several typestate types in one module

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-002"></a>NEED-002 Data held by its state

> morphstate SHALL let an author keep the data of one state inside that state.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [CRATE-R004](areas/CRATE.md#crate-r004) Editions 2021 and 2024; [TRANS-R003](areas/TRANS.md#trans-r003) The new data goes into the data field; [TRANS-R011](areas/TRANS.md#trans-r011) The body may move the old data; [TYPE-R003](areas/TYPE.md#type-r003) The data field of a state parameter; [TYPE-R004](areas/TYPE.md#type-r004) Two data fields for one state parameter are rejected; [TYPE-R012](areas/TYPE.md#type-r012) Any type is a state

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-003"></a>NEED-003 No code to move fields

> morphstate SHALL let an author change the state of a value without writing the code that moves its other fields to the new value.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [TRANS-R002](areas/TRANS.md#trans-r002) Plain fields move unchanged; [TRANS-R004](areas/TRANS.md#trans-r004) Marker fields are made anew; [TRANS-R006](areas/TRANS.md#trans-r006) The body runs as a closure; [TRANS-R007](areas/TRANS.md#trans-r007) The return type of the body closure; [TRANS-R008](areas/TRANS.md#trans-r008) The body of a recoverable transition returns the error alone; [TRANS-R009](areas/TRANS.md#trans-r009) The body of a transition with an error state returns its data; [TRANS-R013](areas/TRANS.md#trans-r013) A failed transition can hand back the old value; [TRANS-R014](areas/TRANS.md#trans-r014) A failed transition can go to its error state; [TYPE-R005](areas/TYPE.md#type-r005) Other uses of a state parameter in a field are rejected

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-004"></a>NEED-004 Several independent states

> morphstate SHALL let an author give a typestate type several independent states at once.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [TRANS-R005](areas/TRANS.md#trans-r005) Unnamed state parameters keep their state; [TRANS-R017](areas/TRANS.md#trans-r017) Several state parameters change from one tuple; [TRANS-R019](areas/TRANS.md#trans-r019) Transitions from a default state; [TRANS-R025](areas/TRANS.md#trans-r025) A transition may name its state parameter; [TRANS-R026](areas/TRANS.md#trans-r026) An old state that matches several arguments is rejected; [TYPE-R001](areas/TYPE.md#type-r001) The attribute names the state parameters

It rests on the report EV-001 (old-morphstate-overview.md).

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-005"></a>NEED-005 State diagram in the documentation

> morphstate SHALL let a reader of the documentation see the state machine of a typestate type as a diagram.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [DOC-R001](areas/DOC.md#doc-r001) A diagram for each transitions impl; [DOC-R002](areas/DOC.md#doc-r002) A script joins the diagrams; [DOC-R003](areas/DOC.md#doc-r003) Edges carry the name of the transition; [DOC-R004](areas/DOC.md#doc-r004) Diagrams can be turned off; [DOC-R005](areas/DOC.md#doc-r005) Each state has its own node; [DOC-R006](areas/DOC.md#doc-r006) Edges to an error state are marked; [DOC-R007](areas/DOC.md#doc-r007) A transition from any listed state; [DOC-R008](areas/DOC.md#doc-r008) A transition from any state; [DOC-R009](areas/DOC.md#doc-r009) No diagrams without the feature; [DOC-R010](areas/DOC.md#doc-r010) The feature is off by default; [DOC-R011](areas/DOC.md#doc-r011) The documentation draws its first example; [DOC-R012](areas/DOC.md#doc-r012) The diagram option needs the feature; [DOC-R013](areas/DOC.md#doc-r013) The README draws the first example

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-006"></a>NEED-006 No standard library needed

> morphstate SHALL let an author use it in a crate without the standard library.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [CRATE-R001](areas/CRATE.md#crate-r001) Generated code needs only core

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-007"></a>NEED-007 No unsafe code in the library

> morphstate SHALL let an author depend on it with no unsafe code in morphstate.

- **Status:** active since 2026-11-24
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [CRATE-R002](areas/CRATE.md#crate-r002) No unsafe code in the crate

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-008"></a>NEED-008 Errors that say what is wrong

> morphstate SHALL let an author read, in each compile error from the macros, what is wrong at the place it is wrong.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [DIAG-R001](areas/DIAG.md#diag-r001) Errors point at the wrong tokens; [DIAG-R002](areas/DIAG.md#diag-r002) Every mistake in one build; [DIAG-R003](areas/DIAG.md#diag-r003) No panic; [DIAG-R005](areas/DIAG.md#diag-r005) The error for an unlisted state names the list; [DIAG-R006](areas/DIAG.md#diag-r006) The error for an unlisted state names the trait; [MACRO-R005](areas/MACRO.md#macro-r005) The documentation names the dependency; [TRANS-R018](areas/TRANS.md#trans-r018) A transition takes self by value; [TRANS-R022](areas/TRANS.md#trans-r022) A transition attribute outside a transitions impl is rejected; [TRANS-R024](areas/TRANS.md#trans-r024) An old state the impl does not have is rejected; [TRANS-R026](areas/TRANS.md#trans-r026) An old state that matches several arguments is rejected; [TRANS-R027](areas/TRANS.md#trans-r027) A return type of no allowed form is rejected; [TRANS-R028](areas/TRANS.md#trans-r028) A named state parameter must have the old state; [TRANS-R029](areas/TRANS.md#trans-r029) One change for each state parameter; [TRANS-R030](areas/TRANS.md#trans-r030) A trait impl is rejected; [TRANS-R032](areas/TRANS.md#trans-r032) An error state goes with one change; [TYPE-R004](areas/TYPE.md#type-r004) Two data fields for one state parameter are rejected; [TYPE-R005](areas/TYPE.md#type-r005) Other uses of a state parameter in a field are rejected; [TYPE-R011](areas/TYPE.md#type-r011) Other items are rejected; [TYPE-R013](areas/TYPE.md#type-r013) A name that is not a type parameter is rejected

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-009"></a>NEED-009 Wrong code does not compile

> morphstate SHALL let an author rely on each call in a wrong state failing to compile.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [DIAG-R004](areas/DIAG.md#diag-r004) Calls in a wrong state do not compile; [DIAG-R005](areas/DIAG.md#diag-r005) The error for an unlisted state names the list; [MACRO-R002](areas/MACRO.md#macro-r002) Generated code names items by absolute path; [MACRO-R003](areas/MACRO.md#macro-r003) Macros read only their input; [MACRO-R004](areas/MACRO.md#macro-r004) Macros keep no state; [TRANS-R031](areas/TRANS.md#trans-r031) A spelled default is checked; [TYPE-R007](areas/TYPE.md#type-r007) The trait of a state list is sealed; [TYPE-R008](areas/TYPE.md#type-r008) The struct is bounded by the trait of its state list

It rests on the report EV-002 (session-1-needs.md).


### <a id="need-010"></a>NEED-010 No unsafe code generated

> morphstate SHALL let an author use its macros with unsafe code in the generated code only where the author wrote unsafe code.

- **Status:** active since 2026-11-24
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (nikessel) (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [CRATE-R003](areas/CRATE.md#crate-r003) No unsafe code generated

It rests on the report EV-002 (session-1-needs.md).


## Non-goals

### <a id="wont-001"></a>WONT-001 No builders that check fields

> morphstate generates no builder that checks at compile time that each field is set once.

- **Status:** active since 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months.
- **Last write:** 2026-12-03 deferred at autonomous by claude (claude-opus-5-5) for nikessel, delegated

Crates such as bon and typed-builder do that well, and a builder of theirs can be the data inside a state.


### <a id="wont-003"></a>WONT-003 No graph at run time

> morphstate gives no view of the states and their moves at run time.

- **Status:** active since 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months.
- **Last write:** 2026-12-03 deferred at autonomous by claude (claude-opus-5-5) for nikessel, delegated

The diagram serves a reader of the documentation, and no need asks a program to read the graph.


### <a id="wont-004"></a>WONT-004 No values from stored rows

> morphstate does not rebuild a typed value from stored data and checks no stored data.

- **Status:** active since 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months.
- **Last write:** 2026-12-03 deferred at autonomous by claude (claude-opus-5-5) for nikessel, delegated

Storage belongs to the crate of the author, and statum covers it for those who need it.


### <a id="wont-005"></a>WONT-005 No traits generic over moves

> morphstate generates no trait for code that is generic over the moves of a type.

- **Status:** active since 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months.
- **Last write:** 2026-12-03 deferred at autonomous by claude (claude-opus-5-5) for nikessel, delegated

No need asks for code generic over moves, and an author can write such a trait by hand.


### <a id="wont-006"></a>WONT-006 No enum as a typestate type

> morphstate does not accept an enum as a typestate type, and it accepts an enum as a state.

- **Status:** active since 2026-11-23
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Refined by:** [TYPE-R011](areas/TYPE.md#type-r011) Other items are rejected; [TYPE-R012](areas/TYPE.md#type-r012) Any type is a state

The variants of an enum are already a state at run time, and no need asks for both kinds of state on one type.


### <a id="wont-007"></a>WONT-007 No check of the whole graph

> morphstate does not check that the start leads to each state, or that each state leads to an end.

- **Status:** active since 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months.
- **Last write:** 2026-12-03 deferred at autonomous by claude (claude-opus-5-5) for nikessel, delegated

The library checks each move on its own, and a check of the whole graph costs more than any need asks for.


### <a id="wont-008"></a>WONT-008 No state machine at run time

> morphstate keeps no state of a value as data at run time and handles no events.

- **Status:** active since 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months.
- **Last write:** 2026-12-03 deferred at autonomous by claude (claude-opus-5-5) for nikessel, delegated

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
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Grade:** high, review 2027-01-26
- **Content reviewed at:** `03379cdb8173`

### <a id="ev-003"></a>EV-003 Session 2 briefing: modelling states

[session-2-states.md](../reports/session-2-states.md)

- **Status:** active since 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Grade:** medium, review 2027-01-26
- **Content reviewed at:** `095042153ef7`

### <a id="ev-004"></a>EV-004 Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features

[facts-2026-11-26.md](../reports/facts-2026-11-26.md)

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Grade:** high/likely, review when event `first-release` fires
- **Content reviewed at:** `230f26665a4f`

### <a id="ev-005"></a>EV-005 Spike: closures, async bodies and unsafe code through a real proc macro

[macro-spans-spike.md](../reports/macro-spans-spike.md)

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Grade:** high/very_likely, review when event `first-release` fires
- **Content reviewed at:** `2e6d82578e76`
