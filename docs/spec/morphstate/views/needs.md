# morphstate: needs, groups, non-goals and dimensions

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

## User groups

### <a id="group-001"></a>GROUP-001 nikessel

> The author of morphstate, who writes Rust crates of their own with typestate APIs in them; they know Rust generics, traits and the typestate pattern.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Needs:** [NEED-001](needs.md#need-001) Methods only in valid states; [NEED-002](needs.md#need-002) Data held by its state; [NEED-003](needs.md#need-003) No code to move fields; [NEED-004](needs.md#need-004) Several independent states; [NEED-005](needs.md#need-005) State diagram in the documentation (retired); [NEED-006](needs.md#need-006) No standard library needed; [NEED-007](needs.md#need-007) No unsafe code in the library; [NEED-008](needs.md#need-008) Errors that say what is wrong; [NEED-009](needs.md#need-009) Wrong code does not compile; [NEED-010](needs.md#need-010) No unsafe code generated

**Summary.**

The author of morphstate, whose own crates use typestate APIs; every need is theirs first, as they set the needs in session 1.

**Overview.**

nikessel wrote the old morphstate and set the needs and non-goals in session 1 (EV-002). They know Rust generics, traits and the typestate pattern, and review the decisions the agent takes on their behalf. Named by handle because the need pattern names a group, and "the author" is already the word for anyone using the macros.

### <a id="group-002"></a>GROUP-002 Rust developers who want a typestate API

> Rust developers who write a typestate API in a library or an application, and know traits and generics but may not know how macros work.

- **Status:** active since 2026-11-26
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Needs:** [NEED-001](needs.md#need-001) Methods only in valid states; [NEED-002](needs.md#need-002) Data held by its state; [NEED-003](needs.md#need-003) No code to move fields; [NEED-004](needs.md#need-004) Several independent states; [NEED-005](needs.md#need-005) State diagram in the documentation (retired); [NEED-006](needs.md#need-006) No standard library needed; [NEED-007](needs.md#need-007) No unsafe code in the library; [NEED-008](needs.md#need-008) Errors that say what is wrong; [NEED-009](needs.md#need-009) Wrong code does not compile; [NEED-010](needs.md#need-010) No unsafe code generated

**Summary.**

Rust developers who want a typestate API but may not know how macros work; morphstate is published in case someone needs it.

**Overview.**

Session 1 named any author who wants to make invalid states impossible to represent as the audience (EV-002), while expecting little use. They read the docs and the errors, not the macro source, so NEED-008 matters most to them.

### <a id="group-003"></a>GROUP-003 developer

> Whoever changes morphstate's source: nikessel, and the agents that write code for them. They know Rust, proc macros, syn and quote, read the spec, and run lints/run.sh and the tests before every push.

- **Status:** proposed since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Needs:** [NEED-011](needs.md#need-011) Tests that can fail; [NEED-012](needs.md#need-012) Failures stay visible; [NEED-013](needs.md#need-013) Exceptions say why; [NEED-014](needs.md#need-014) Documented where declared

**Summary.**

The people and agents who change morphstate itself, not the authors who use its macros. The lint rules of the DEV area serve them.

**Overview.**

Each rule keeps a kind of mistake out of the code they write or review.

**Record.**

Named "developer" by nikessel's instruction of 2026-12-05, which names the same group in spottor and siglum.

## Needs

### <a id="need-001"></a>NEED-001 Methods only in valid states

> nikessel needs morphstate to let an author write a typestate type whose methods exist only in the states where calling them is valid.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23; an agent changed it alone since
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) nikessel (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [MACRO-R001](areas/MACRO.md#macro-r001) An impl may be in any module; [TRANS-R001](areas/TRANS.md#trans-r001) A transition returns the value in the new state; [TRANS-R010](areas/TRANS.md#trans-r010) An async body runs as an async closure; [TRANS-R012](areas/TRANS.md#trans-r012) A failed Result transition returns the error alone; [TRANS-R015](areas/TRANS.md#trans-r015) A failed Option transition returns None alone; [TRANS-R016](areas/TRANS.md#trans-r016) Async transitions; [TRANS-R020](areas/TRANS.md#trans-r020) Transitions from any state; [TRANS-R021](areas/TRANS.md#trans-r021) Transitions are must_use; [TRANS-R023](areas/TRANS.md#trans-r023) Other methods stay unchanged; [TYPE-R001](areas/TYPE.md#type-r001) The attribute names the state parameters; [TYPE-R002](areas/TYPE.md#type-r002) Other generic parameters pass through; [TYPE-R006](areas/TYPE.md#type-r006) A state list generates a trait; [TYPE-R009](areas/TYPE.md#type-r009) The trait of a state list has the visibility of the struct; [TYPE-R010](areas/TYPE.md#type-r010) Tuple structs; [TYPE-R014](areas/TYPE.md#type-r014) Several typestate types in one module

**Summary.**

The core of a typestate API: a call in the wrong state is a compile error. Without it, misuse shows only at run time, if at all.

**Overview.**

An author models a value that moves through states, as an order from cart to shipped, and wants the compiler to refuse a method the current state does not allow. Session 1 named this the reason to use morphstate: make invalid states impossible to represent and lean on the compiler, up to complex state transitions.

**Record.**

From nikessel's session 1 on 2026-11-23 (EV-002), answered before any options were shown. Reworded on 2026-12-05 to spottor 0.1.0's need pattern, with the response unchanged.

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="need-002"></a>NEED-002 Data held by its state

> nikessel needs morphstate to let an author keep the data of one state inside that state.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23; an agent changed it alone since
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) nikessel (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [CRATE-R004](areas/CRATE.md#crate-r004) Editions 2021 and 2024; [TRANS-R003](areas/TRANS.md#trans-r003) The new data goes into the data field; [TRANS-R011](areas/TRANS.md#trans-r011) The body may move the old data; [TYPE-R003](areas/TYPE.md#type-r003) The data field of a state parameter; [TYPE-R004](areas/TYPE.md#type-r004) Two data fields for one state parameter are rejected; [TYPE-R012](areas/TYPE.md#type-r012) Any type is a state

**Summary.**

What nikessel found missing elsewhere: data that exists only in one state lives in that state. Without it, a shared struct carries optional fields nobody can tell are set.

**Overview.**

Most typestate examples use marker types only, so data that belongs to one state (a tracking number once shipped) becomes an `Option` on the shared struct. Session 1 held that with the data in the state, the author knows in each state what data they have and the compiler enforces it. A state may still hold an `Option` of its own.

**Record.**

From nikessel's session 1 on 2026-11-23 (EV-002), answered before any options were shown. Reworded on 2026-12-05 to spottor 0.1.0's need pattern, with the response unchanged.

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="need-003"></a>NEED-003 No code to move fields

> nikessel needs morphstate to let an author change the state of a value without writing code that moves its other fields to the new value.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23; an agent changed it alone since
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) nikessel (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [TRANS-R002](areas/TRANS.md#trans-r002) Plain fields move unchanged; [TRANS-R004](areas/TRANS.md#trans-r004) Marker fields are made anew; [TRANS-R006](areas/TRANS.md#trans-r006) The body runs as a closure; [TRANS-R007](areas/TRANS.md#trans-r007) The return type of the body closure; [TRANS-R008](areas/TRANS.md#trans-r008) The body of a recoverable transition returns the error alone; [TRANS-R009](areas/TRANS.md#trans-r009) The body of a transition with an error state returns its data; [TRANS-R013](areas/TRANS.md#trans-r013) A failed transition can hand back the old value; [TRANS-R014](areas/TRANS.md#trans-r014) A failed transition can go to its error state; [TYPE-R005](areas/TYPE.md#type-r005) Other uses of a state parameter in a field are rejected

**Summary.**

Rust has no type-changing `..self`, so by hand every change of state rebuilds the whole struct. Without help, each transition repeats every field.

**Overview.**

The old crate's README counted 59 hand-written lines against 31 for a three-transition, five-field example (EV-001). Session 1 ruled that a change of state moves the other fields into the new value, in Rust's sense of move: nothing is copied or cloned, and an author who needs the old value clones it first.

**Record.**

From nikessel's session 1 on 2026-11-23 (EV-002), answered before any options were shown. Reworded on 2026-12-05 to spottor 0.1.0's need pattern, with the response unchanged.

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23); [EV-001](needs.md#ev-001) The previous morphstate, as read from its code

### <a id="need-004"></a>NEED-004 Several independent states

> nikessel needs morphstate to let an author give a typestate type several independent states at once.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23; an agent changed it alone since
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) nikessel (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [TRANS-R005](areas/TRANS.md#trans-r005) Unnamed state parameters keep their state; [TRANS-R017](areas/TRANS.md#trans-r017) Several state parameters change from one tuple; [TRANS-R019](areas/TRANS.md#trans-r019) Transitions from a default state; [TRANS-R025](areas/TRANS.md#trans-r025) A transition may name its state parameter; [TRANS-R026](areas/TRANS.md#trans-r026) An old state that matches several arguments is rejected; [TYPE-R001](areas/TYPE.md#type-r001) The attribute names the state parameters

**Summary.**

A value often has more than one thing that changes on its own, as an order's stage and its payment. Without it, the states must be multiplied into one.

**Overview.**

The old crate supported several state dimensions on one struct (EV-001), and session 1 kept that. Each state parameter changes by its own transitions while the others keep their state, and one transition may change several at once.

**Record.**

From the old crate (EV-001) and nikessel's session 1 on 2026-11-23 (EV-002). Reworded on 2026-12-05 to spottor 0.1.0's need pattern, with the response unchanged.

- **Refers to:** [EV-001](needs.md#ev-001) The previous morphstate, as read from its code; [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="need-005"></a>NEED-005 State diagram in the documentation

> nikessel needs morphstate to let a reader of the documentation see the state machine of a typestate type as a diagram.

- **Status:** retired 2026-12-14 (deleted)
- **Last seen by the owner:** 2026-12-14
- **Last write:** 2026-12-14 status at facts_only by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) nikessel (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [DOC-R001](areas/DOC.md#doc-r001) A diagram for each transitions impl (retired); [DOC-R002](areas/DOC.md#doc-r002) A script joins the diagrams (retired); [DOC-R003](areas/DOC.md#doc-r003) Edges carry the name of the transition (retired); [DOC-R004](areas/DOC.md#doc-r004) Diagrams can be turned off (retired); [DOC-R005](areas/DOC.md#doc-r005) Each state has its own node (retired); [DOC-R006](areas/DOC.md#doc-r006) Edges to an error state are marked (retired); [DOC-R007](areas/DOC.md#doc-r007) A transition from any listed state (retired); [DOC-R008](areas/DOC.md#doc-r008) A transition from any state (retired); [DOC-R009](areas/DOC.md#doc-r009) No diagrams without the feature (retired); [DOC-R010](areas/DOC.md#doc-r010) The feature is off by default (retired); [DOC-R011](areas/DOC.md#doc-r011) The documentation draws its first example (retired); [DOC-R012](areas/DOC.md#doc-r012) The diagram option needs the feature (retired); [DOC-R013](areas/DOC.md#doc-r013) The README draws the first example (retired)

**Summary.**

Generated state diagrams help people understand the code, which matters more now that more code is written by AI. Without them, a reader reconstructs the machine from impls.

**Overview.**

Session 1 named the diagrams as a reason to use morphstate. The reader is someone reading the generated documentation, on docs.rs or locally, not a program; a graph at run time is WONT-003. How diagrams are drawn and shown is the DOC area.

**Record.**

From nikessel's session 1 on 2026-11-23 (EV-002), answered before any options were shown. Reworded on 2026-12-05 to spottor 0.1.0's need pattern, with the response unchanged. Retired on 2026-12-14 by nikessel before morphstate went public: nobody had asked for the diagrams, they were not useful enough to keep, and the README's diagram drew as a blank canvas until the page was reloaded. The `diagrams` feature and every DOC item went with it.

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="need-006"></a>NEED-006 No standard library needed

> nikessel needs morphstate to let an author use it in a crate without the standard library.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23; an agent changed it alone since
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) nikessel (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [CRATE-R001](areas/CRATE.md#crate-r001) Generated code needs only core

**Summary.**

All of morphstate's work is at compile time, so it should suit an IoT device as well as a server. Without it, `no_std` crates cannot use it.

**Overview.**

Session 1 asked that morphstate run on bare metal. The review of the needs narrowed it: what the generated code costs at run time is the compiler's work, so the need is only that a crate without the standard library can use it. The generated code uses `::core` only.

**Record.**

From nikessel's session 1 on 2026-11-23 (EV-002), answered before any options were shown. Reworded on 2026-12-05 to spottor 0.1.0's need pattern, with the response unchanged.

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="need-007"></a>NEED-007 No unsafe code in the library

> nikessel needs morphstate to let an author depend on it with no unsafe code in morphstate.

- **Status:** active since 2026-11-24
- **Last seen by the owner:** 2026-11-23; an agent changed it alone since
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) nikessel (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [CRATE-R002](areas/CRATE.md#crate-r002) No unsafe code in the crate

**Summary.**

An author depending on morphstate should not have to audit unsafe code in it. Without it, the dependency widens what the author must trust.

**Overview.**

Session 1 split the need for no unsafe code in two: none in the library (this need) and none added by the macros (NEED-010). It limits morphstate, not its users: the library accepts all code an author gives it, unsafe code included.

**Record.**

From nikessel's session 1 on 2026-11-23 (EV-002), answered before any options were shown. Reworded on 2026-12-05 to spottor 0.1.0's need pattern, with the response unchanged.

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="need-008"></a>NEED-008 Errors that say what is wrong

> nikessel needs morphstate to let an author read, in each compile error from the macros, what is wrong at the place it is wrong.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23; an agent changed it alone since
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) nikessel (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [DIAG-R001](areas/DIAG.md#diag-r001) Errors point at the wrong tokens; [DIAG-R002](areas/DIAG.md#diag-r002) Every mistake in one build; [DIAG-R003](areas/DIAG.md#diag-r003) No panic; [DIAG-R005](areas/DIAG.md#diag-r005) The error for an unlisted state names the list; [DIAG-R006](areas/DIAG.md#diag-r006) The error for an unlisted state names the trait; [DIAG-R007](areas/DIAG.md#diag-r007) The macros print nothing; [MACRO-R005](areas/MACRO.md#macro-r005) The documentation names the dependency; [TRANS-R018](areas/TRANS.md#trans-r018) A transition takes self by value; [TRANS-R022](areas/TRANS.md#trans-r022) A transition attribute outside a transitions impl is rejected; [TRANS-R024](areas/TRANS.md#trans-r024) An old state the impl does not have is rejected; [TRANS-R026](areas/TRANS.md#trans-r026) An old state that matches several arguments is rejected; [TRANS-R027](areas/TRANS.md#trans-r027) A return type of no allowed form is rejected; [TRANS-R028](areas/TRANS.md#trans-r028) A named state parameter must have the old state; [TRANS-R029](areas/TRANS.md#trans-r029) One change for each state parameter; [TRANS-R030](areas/TRANS.md#trans-r030) A trait impl is rejected; [TRANS-R032](areas/TRANS.md#trans-r032) An error state goes with one change; [TYPE-R004](areas/TYPE.md#type-r004) Two data fields for one state parameter are rejected; [TYPE-R005](areas/TYPE.md#type-r005) Other uses of a state parameter in a field are rejected; [TYPE-R011](areas/TYPE.md#type-r011) Other items are rejected; [TYPE-R013](areas/TYPE.md#type-r013) A name that is not a type parameter is rejected

**Summary.**

A mistake in macro input is fixed fast only if the error says what is wrong where it is. Without it, errors point at generated code the author never wrote.

**Overview.**

Errors from proc macros are often reported at the macro call or in expanded code. Session 1 (EV-002) kept malformed input in scope; this need says what a good answer to it is: an error that names the problem at the author's own tokens. The DIAG area holds the contract; most rejections in TYPE and TRANS refine this need.

**Record.**

From nikessel's session 1 on 2026-11-23 (EV-002), answered before any options were shown. Reworded on 2026-12-05 to spottor 0.1.0's need pattern, with the response unchanged.

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="need-009"></a>NEED-009 Wrong code does not compile

> nikessel needs morphstate to let an author rely on each call in a wrong state failing to compile.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23; an agent changed it alone since
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) nikessel (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [DIAG-R004](areas/DIAG.md#diag-r004) Calls in a wrong state do not compile; [DIAG-R005](areas/DIAG.md#diag-r005) The error for an unlisted state names the list; [MACRO-R002](areas/MACRO.md#macro-r002) Generated code names items by absolute path; [MACRO-R003](areas/MACRO.md#macro-r003) Macros read only their input; [MACRO-R004](areas/MACRO.md#macro-r004) Macros keep no state; [TRANS-R031](areas/TRANS.md#trans-r031) A spelled default is checked; [TYPE-R007](areas/TYPE.md#type-r007) The trait of a state list is sealed; [TYPE-R008](areas/TYPE.md#type-r008) The struct is bounded by the trait of its state list

**Summary.**

The real risk of a typestate macro is code that compiles when it should not, since nobody writes the invalid call. Without it, the type safety is unproven.

**Overview.**

In session 1 nikessel first held that a proc-macro bug is easy to spot at compile time, then agreed the risk is the reverse: a wrong call that compiles. Compile-fail tests hold this need, and the spec says so.

**Record.**

From nikessel's session 1 on 2026-11-23 (EV-002), answered before any options were shown. Reworded on 2026-12-05 to spottor 0.1.0's need pattern, with the response unchanged.

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="need-010"></a>NEED-010 No unsafe code generated

> nikessel needs morphstate to let an author use its macros with unsafe code in the generated code only where the author wrote unsafe code.

- **Status:** active since 2026-11-24
- **Last seen by the owner:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-08 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) nikessel (high/very_likely, review when event `first-release` fires)
- **Serves:** [GROUP-002](needs.md#group-002) Rust developers who want a typestate API (low, review when event `first-release` fires)
- **Refined by:** [CRATE-R003](areas/CRATE.md#crate-r003) No unsafe code generated

**Summary.**

An author who writes no unsafe code should get none from the macros. Without it, `#![forbid(unsafe_code)]` in their crate would not show what the macros add.

**Overview.**

The second half of session 1's need for no unsafe code (NEED-007 is the library): the macros' output holds unsafe code only where the author wrote unsafe code in the input. EV-005 showed that rustc does not lint unsafe code that comes from another crate's macro, so only the tokens the macros produce can show it.

**Record.**

From nikessel's session 1 on 2026-11-23 (EV-002), answered before any options were shown. Reworded on 2026-12-05 to spottor 0.1.0's need pattern, with the response unchanged.

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23); [EV-005](needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro

### <a id="need-011"></a>NEED-011 Tests that can fail

> The developer needs morphstate to have only tests that fail when the behaviour they check breaks.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 status at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-003](needs.md#group-003) developer (high/very_likely, review when event `first-release` fires)
- **Refined by:** [DEV-R009](areas/DEV.md#dev-r009) Each test asserts; [DEV-R010](areas/DEV.md#dev-r010) A test takes one path; [DEV-R023](areas/DEV.md#dev-r023) Tests neither sleep nor read the clock

**Summary.**

Many requirements are enforced by a test. A test that asserts nothing passes whatever the code does, and so holds no requirement while it looks like it does.

### <a id="need-012"></a>NEED-012 Failures stay visible

> The developer needs morphstate to keep each failure in its code visible to the code that handles it.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-003](needs.md#group-003) developer (high/very_likely, review when event `first-release` fires)
- **Refined by:** [DEV-R005](areas/DEV.md#dev-r005) No error turned into a fallback; [DEV-R006](areas/DEV.md#dev-r006) No must_use value dropped; [DEV-R007](areas/DEV.md#dev-r007) No error that is only text; [DEV-R008](areas/DEV.md#dev-r008) No cast that can lose part of a number; [DEV-R019](areas/DEV.md#dev-r019) No public field in a newtype; [DEV-R020](areas/DEV.md#dev-r020) Deserializing goes through the constructor; [DEV-R021](areas/DEV.md#dev-r021) No empty input refused at run time; [DEV-R022](areas/DEV.md#dev-r022) No branch on an error message

**Summary.**

A failure that the code turns into a value goes on as if nothing happened, and the developer meets the bug far from its cause, or never.

**Overview.**

The shapes: an error swapped for a default, a number cut short by a cast, a must-use result dropped, an error that is only text and so cannot be matched, code that branches on an error message, or a value built without the check its type stands for. morphstate's errors become compile errors for an author (DIAG-D001), so an error dropped inside the macros is a mistake in the author's input that no one is told about. The lints under DEV-D002, DEV-D003, DEV-D004 and DEV-D008 hold this need.

**Record.**

Written with the DEV area on 2026-12-05, from nikessel's instruction that the three repos share one set of lints, each holding a rule of the DEV spec.

### <a id="need-013"></a>NEED-013 Exceptions say why

> The developer needs morphstate to give a reason at each place where its code turns a lint off.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-003](needs.md#group-003) developer (high/very_likely, review when event `first-release` fires)
- **Refined by:** [DEV-R001](areas/DEV.md#dev-r001) Lints are turned off only with expect; [DEV-R002](areas/DEV.md#dev-r002) Each exception has a reason; [DEV-R003](areas/DEV.md#dev-r003) A reason says something; [DEV-R004](areas/DEV.md#dev-r004) An ignored test says why

**Summary.**

Every lint of morphstate is deny. Where a rule is wrong for one place, the code says so with an `#[expect]` and a reason a reviewer can judge.

**Overview.**

An exception without a reason, or with one that says nothing, passes review unseen and stays after the reason for it is gone. `#[expect]` also fails when the lint stops firing, so a stale exception shows itself. DEV-D001 holds this need.

**Record.**

Written with the DEV area on 2026-12-05, from nikessel's instruction that every lint is deny, every hit is fixed, and an expect carries a reason.

### <a id="need-014"></a>NEED-014 Documented where declared

> The developer needs morphstate to document each public item where it is declared.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-003](needs.md#group-003) developer (high/likely, review when event `first-release` fires)
- **Refined by:** [DEV-R016](areas/DEV.md#dev-r016) Each public item has a doc comment; [DEV-R017](areas/DEV.md#dev-r017) A public function says when it fails; [DEV-R018](areas/DEV.md#dev-r018) A public function says when it panics

**Summary.**

The developer reads what a public item promises where it is declared, not in a separate file that drifts from it.

**Overview.**

A public function that returns an error or can panic says when, in its doc. morphstate's public items are its three macros and their documentation; the DOC area says what that documentation holds for an author. This need is the developer's: that no public item lacks a doc, held by the lints under DEV-D009.

**Record.**

Written with the DEV area on 2026-12-05, from the stock Clippy baseline the three repos share.

## Non-goals

### <a id="wont-001"></a>WONT-001 No builders that check fields

> morphstate generates no builder that checks at compile time that each field is set once.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months.
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Guards:**
  - **WONT-001/g1:** A builder who sees a typestate builder adds a generated builder for the fields of the struct.

**Summary.**

Excludes builders that check at compile time that each field is set once: bon and typed-builder do that well, and morphstate is for state flow.

**Overview.**

A typestate builder looks like morphstate's job, since builders are a common use of typestate. Adding one would duplicate mature crates and widen the surface; a builder of theirs can already be the data inside a state, so nothing blocks a later change of mind.

**Record.**

Agreed by nikessel in session 1 on 2026-11-23 (EV-002).

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="wont-003"></a>WONT-003 No graph at run time

> morphstate gives no view of the states and their moves at run time.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-12-14
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months.
- **Last write:** 2026-12-14 context at facts_only by claude (claude-opus-5-5) for nikessel
- **Guards:**
  - **WONT-003/g1:** A builder who generates a diagram adds the same graph as data a program can read at run time.

**Summary.**

Excludes any view of the states and moves at run time: no need asks a program to read the graph of a typestate type.

**Overview.**

The transitions name every move, so the same graph as data is one step away. It would add generated items to every typestate type and a format to keep stable; adding it later breaks nothing.

**Record.**

Agreed by nikessel in session 1 on 2026-11-23 (EV-002). On 2026-12-14 its context stopped leaning on the state diagrams, which nikessel removed before morphstate went public; the non-goal holds without them.

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="wont-004"></a>WONT-004 No values from stored rows

> morphstate does not rebuild a typed value from stored data and checks no stored data.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months.
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Guards:**
  - **WONT-004/g1:** A builder who stores values in any state adds a way to load them and check that the stored state is valid.

**Summary.**

Excludes rebuilding typed values from stored data or checking stored state: storage belongs to the author's crate, and statum covers it for those who need it.

**Overview.**

A value that is stored in some state must be loaded again, which invites a generated loader that checks the stored state. That ties morphstate to formats and storage; it could be added later as a separate feature.

**Record.**

Agreed by nikessel in session 1 on 2026-11-23 (EV-002).

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="wont-005"></a>WONT-005 No traits generic over moves

> morphstate generates no trait for code that is generic over the moves of a type.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months.
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Guards:**
  - **WONT-005/g1:** A builder adds a trait for each move, so that code can be written over any type with that move.

**Summary.**

Excludes generated traits for code generic over the moves of a type: no need asks for it, and an author can write such a trait by hand.

**Overview.**

Each transition could get a trait, so code could be written over any type with that move. That adds a trait per move to every type and public names to keep stable; adding it later breaks nothing.

**Record.**

Agreed by nikessel in session 1 on 2026-11-23 (EV-002).

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="wont-006"></a>WONT-006 No enum as a typestate type

> morphstate does not accept an enum as a typestate type, and it accepts an enum as a state.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-26
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Guards:**
  - **WONT-006/g1:** A builder who supports structs and tuple structs adds enums as typestate types for symmetry.
- **Refined by:** [TYPE-R011](areas/TYPE.md#type-r011) Other items are rejected; [TYPE-R012](areas/TYPE.md#type-r012) Any type is a state

**Summary.**

Excludes an enum as the typestate type, while an enum may be a state: an enum's variants are already a state at run time.

**Overview.**

Supporting structs and tuple structs invites enums for symmetry. Two kinds of state on one type would need their own rules for transitions and data; no need asks for it, and it can be added later.

**Record.**

Agreed by nikessel in session 1 on 2026-11-23 (EV-002).

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="wont-007"></a>WONT-007 No check of the whole graph

> morphstate does not check that the start leads to each state, or that each state leads to an end.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months.
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Guards:**
  - **WONT-007/g1:** A builder who sees the states and their moves adds a check of the whole state machine at compile time.

**Summary.**

Excludes checking that the start reaches each state and each state an end: each move is checked on its own, and a whole-graph check costs more than any need asks.

**Overview.**

With the states and moves known, a reachability check at compile time is tempting. It needs the whole machine in one place, which the per-impl design does not have (MACRO-D001); it can be added later.

**Record.**

Agreed by nikessel in session 1 on 2026-11-23 (EV-002).

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

### <a id="wont-008"></a>WONT-008 No state machine at run time

> morphstate keeps no state of a value as data at run time and handles no events.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23
- **Deferred:** review until 2027-11-23: The non-goal is checked again every twelve months.
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Guards:**
  - **WONT-008/g1:** A builder who reads the words state machine adds a value that holds the current state and a function that moves it on each event.

**Summary.**

Excludes a run-time state machine that holds the current state and handles events: rust-fsm and sm do that, and a typestate type is for a state the compiler knows.

**Overview.**

The words "state machine" invite a value with a current state and an event handler. That is a different design with different users; mixing it in would blur what morphstate is for.

**Record.**

Agreed by nikessel in session 1 on 2026-11-23 (EV-002).

- **Refers to:** [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23)

## Dimensions

### <a id="dim-001"></a>DIM-001 Input the macros are given

> The code an author gives to a macro is code it accepts, or code it does not accept.

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Kind:** fault
- **Degrees, mildest first:** accepted input; rejected input

**Summary.**

The one fault dimension that applies to a compile-time macro: the code it is given is accepted or rejected.

**Overview.**

Session 1 went through the core dimensions (EV-002). Malformed input was kept; process crash, CPU load and memory pressure were left out as not a priority; clock jump, full disk, power loss and contention were left out since the macros read no clock and no files and keep no state (MACRO-R003, MACRO-R004).

## Reports

### <a id="ev-001"></a>EV-001 The previous morphstate, as read from its code

[old-morphstate-overview.md](../reports/old-morphstate-overview.md)

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Grade:** high, review 2027-01-26
- **Content reviewed at:** `9e0c037d6d94`

**Summary.**

What the previous, unpublished morphstate did, read from its code at commit `26fdbba`: its macros, its transition kinds, its footprint and its weak points.

**Overview.**

Prior art, not a contract: nothing in it is a requirement. It covers the 22 commits of 2026-11-18 to 2026-11-20. Decisions that keep or change the old behaviour rest on it, among them CRATE-D001, DOC-D001, TRANS-D001 to TRANS-D005 and TYPE-D008.

### <a id="ev-002"></a>EV-002 Session 1: needs and non-goals, as nikessel put them (2026-11-23)

[session-1-needs.md](../reports/session-1-needs.md)

- **Status:** active since 2026-11-23
- **Last seen by the owner:** 2026-11-23
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Grade:** high, review 2027-01-26
- **Content reviewed at:** `03379cdb8173`

**Summary.**

nikessel's answers in session 1 (2026-11-23) on who morphstate is for, what it gives, its risk, footprint, non-goals and dimensions, and their review of the needs.

**Overview.**

A summary of what nikessel said, written at `options:human_first`, before any options were shown; not a transcript. Every need, non-goal and the dimension rest on it, as do CRATE-D004, DIAG-D001, MACRO-D003, TYPE-D006, TYPE-D007 and MACRO-R003's use of stock Clippy before a dylint lint.

### <a id="ev-003"></a>EV-003 Session 2 briefing: modelling states

[session-2-states.md](../reports/session-2-states.md)

- **Status:** active since 2026-11-24
- **Last seen by the owner:** 2026-11-24
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Grade:** medium, review 2027-01-26
- **Content reviewed at:** `095042153ef7`

**Summary.**

A neutral briefing for session 2 on modelling states: how the old crate did it, what went wrong there, what four other crates do, and the questions to settle.

**Overview.**

Written to put to nikessel before any options were shown; it ranks nothing. nikessel then handed the open questions to the agent (2026-11-26), so TYPE-D001 to TYPE-D006, MACRO-D001, MACRO-D002 and TRANS-D006 rest on it with the agent's choices.

### <a id="ev-004"></a>EV-004 Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features

[facts-2026-11-26.md](../reports/facts-2026-11-26.md)

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Grade:** high/likely, review when event `first-release` fires
- **Content reviewed at:** `230f26665a4f`

**Summary.**

Facts checked on 2026-11-26 for the dependency and diagram decisions: syn 3's release and features, what docs.rs allows in inline scripts, and the Rust features the design uses.

**Overview.**

Each fact names its source: the crates.io API, docs.rs's responses, the Rust release notes. CRATE-D002, CRATE-D003, DOC-D001 and DOC-R002 rest on it; a fact here that changes, such as a new syn major, brings them back.

### <a id="ev-005"></a>EV-005 Spike: closures, async bodies and unsafe code through a real proc macro

[macro-spans-spike.md](../reports/macro-spans-spike.md)

- **Status:** active since 2026-11-26
- **Last seen by the owner:** never
- **Last write:** 2026-12-08 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Grade:** high/very_likely, review when event `first-release` fires
- **Content reviewed at:** `5d9797d7af40`

**Summary.**

A spike that ran closures, async bodies and unsafe code through a real proc macro on editions 2018, 2021 and 2024, to check what TRANS-E001 had only shown by hand.

**Overview.**

Run on 2026-11-26 after an independent review questioned three facts. It found that a closure's captures follow the edition of its span, that async bodies need edition 2021, and that rustc does not lint unsafe code from another crate's macro. TRANS-D003, CRATE-D003, CRATE-D004 and TRANS-R010 rest on it.
