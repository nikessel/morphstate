# DOC: Documentation output

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

What the macros add to the documentation of an author's crate: the state diagrams and the script that joins them.

- **Risk:** low
- **May depend on:** [CRATE](../areas/CRATE.md) The crate, [MACRO](../areas/MACRO.md) How the macros read code and meet, [TRANS](../areas/TRANS.md) Transitions, [TYPE](../areas/TYPE.md) The typestate type
- **Autonomy:** default autonomous, ceiling autonomous
- **Deferred:** build until when event `code-pr` fires: The code comes in its own pull request on top of this spec, so that the spec is reviewed first.
- **Deferred:** review until when event `first-release` fires: The deferred build landed with the code pull request, which nikessel went over and merged, and the change to the diagrams goes to nikessel in its own pull request, so the area is next checked when morphstate is published.

## Requirements

### <a id="doc-r001"></a>DOC-R001 A diagram for each transitions impl

> WHERE the `diagrams` feature is on, morphstate SHALL add to the documentation of each transitions impl a Mermaid state diagram of its transitions.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct; [DOC-D002](../areas/DOC.md#doc-d002) Diagrams come with a feature that is off
- **Terms:** `Mermaid`, `feature`, `impl`, `state`, `transition`
- **Implemented in:** `src/diagram.rs::impl_block`, `src/transitions.rs::expand_impl`
- **Enforced in:** test: `src/tests/diagrams.rs::each_transitions_impl_gets_a_diagram_for_each_parameter_it_changes`
- **Code mode:** autonomous

Diagrams come with the `diagrams` feature, which is off by default (DOC-D002).


### <a id="doc-r002"></a>DOC-R002 A script joins the diagrams

> WHERE the `diagrams` feature is on, morphstate SHALL give each typestate type a script in its documentation that joins its diagrams per state parameter.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (The script runs in a browser, which no type, lint or test here can run; a test checks that the struct carries the script, and its drawing was inspected in headless Chromium.); inspection (only a browser runs the script, and the tests run none)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct; [DOC-D002](../areas/DOC.md#doc-d002) Diagrams come with a feature that is off; [DOC-A001](../areas/DOC.md#doc-a001) docs.rs runs the diagram script, and Mermaid draws there; [EV-004](../needs.md#ev-004) Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features
- **Terms:** `feature`, `script`, `state parameter`, `typestate type`
- **Implemented in:** `src/diagram.rs::SCRIPT`, `src/diagram.rs::struct_doc`, `src/typestate.rs::generate`
- **Enforced in:** test: `src/tests/diagrams.rs::the_struct_gets_the_script_that_joins_the_diagrams`, inspection: `src/diagram.rs::SCRIPT`
- **Code mode:** autonomous

The script comes with the `diagrams` feature, which is off by default (DOC-D002). It joins the diagrams into one diagram for each state parameter.


### <a id="doc-r003"></a>DOC-R003 Edges carry the name of the transition

> morphstate SHALL label each edge of a diagram with the name of its transition.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `transition`
- **Implemented in:** `src/transition.rs::edges`, `src/diagram.rs::impl_block`
- **Enforced in:** test: `src/tests/diagrams.rs::edges_carry_the_name_of_their_transition`
- **Code mode:** autonomous

### <a id="doc-r004"></a>DOC-R004 Diagrams can be turned off

> WHERE the typestate attribute sets `diagram = false`, morphstate SHALL add no diagram for that typestate type.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `typestate attribute`, `typestate type`
- **Implemented in:** `src/typestate.rs::generate`, `src/transitions.rs::expand_impl`
- **Enforced in:** test: `src/tests/diagrams.rs::diagram_false_turns_off_the_diagrams_and_the_script`
- **Code mode:** autonomous

### <a id="doc-r005"></a>DOC-R005 Each state has its own node

> morphstate SHALL give each state of a diagram a node id that no other state of that diagram shares.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `state`
- **Implemented in:** `src/diagram.rs::node_id`
- **Enforced in:** test: `src/diagram.rs::tests::different_spellings_never_share_a_node_id`, test: `src/tests/diagrams.rs::states_of_any_spelling_get_node_ids_of_their_own`, test: `src/diagram.rs::tests::a_quote_in_a_state_stays_inside_its_label`
- **Code mode:** autonomous

### <a id="doc-r006"></a>DOC-R006 Edges to an error state are marked

> morphstate SHALL mark each edge to an error state as a failure.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `error state`
- **Implemented in:** `src/transition.rs::edges`, `src/diagram.rs::impl_block`
- **Enforced in:** test: `src/tests/diagrams.rs::edges_to_an_error_state_are_marked_as_failures`
- **Code mode:** autonomous

### <a id="doc-r007"></a>DOC-R007 A transition from any listed state

> WHERE the old state of a transition is a type parameter with a state list, morphstate SHALL draw its edge from each listed state.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `state`, `state list`, `transition`, `type parameter`
- **Implemented in:** `src/transition.rs::edges`
- **Enforced in:** test: `src/tests/diagrams.rs::a_transition_from_a_listed_parameter_starts_at_each_listed_state`
- **Code mode:** autonomous

### <a id="doc-r008"></a>DOC-R008 A transition from any state

> WHERE the old state of a transition is a type parameter with no list, morphstate SHALL draw its edge from one node for any state.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `state`, `transition`, `type parameter`
- **Implemented in:** `src/transition.rs::edges`, `src/diagram.rs::impl_block`
- **Enforced in:** test: `src/tests/diagrams.rs::a_transition_from_a_parameter_without_a_list_starts_at_any_state`
- **Code mode:** autonomous

### <a id="doc-r009"></a>DOC-R009 No diagrams without the feature

> WHERE the `diagrams` feature is off, morphstate SHALL add neither a diagram nor a script to the documentation.

- **Status:** active since 2026-12-03
- **Last write:** 2026-12-03 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D002](../areas/DOC.md#doc-d002) Diagrams come with a feature that is off
- **Terms:** `feature`, `script`
- **Implemented in:** `src/lib.rs::DIAGRAMS`, `src/machine.rs::<Machine>::read_struct`
- **Enforced in:** test: `src/tests/diagrams.rs::without_the_feature_no_case_gets_a_diagram_or_the_script`, test: `src/tests/diagrams.rs::the_macros_take_the_feature_from_cargo`
- **Code mode:** autonomous

### <a id="doc-r010"></a>DOC-R010 The feature is off by default

> morphstate SHALL leave the `diagrams` feature off by default.

- **Status:** active since 2026-12-03
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (the manifest of the crate holds the default and a test reads it)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D002](../areas/DOC.md#doc-d002) Diagrams come with a feature that is off
- **Terms:** `default`, `feature`
- **Implemented in:** `Cargo.toml:18-20`
- **Enforced in:** test: `src/tests/diagrams.rs::the_feature_is_off_by_default`, test: `src/tests/diagrams.rs::the_macros_take_the_feature_from_cargo`
- **Code mode:** autonomous

### <a id="doc-r011"></a>DOC-R011 The documentation draws its first example

> morphstate SHALL show the diagram that the macros give for its first example right after that example in its own documentation.

- **Status:** active since 2026-12-03
- **Last write:** 2026-12-03 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D005](../areas/DOC.md#doc-d005) The diagram is on the front page of the crate
- **Implemented in:** `src/example_diagram.md`, `src/lib.rs:77`
- **Enforced in:** test: `src/tests/diagrams.rs::the_crate_documentation_draws_the_diagram_of_its_first_example`
- **Code mode:** autonomous

docs.rs shows the documentation of the crate as its main page, where a reader who opens it first lands (DOC-D005).


### <a id="doc-r012"></a>DOC-R012 The diagram option needs the feature

> WHERE the `diagrams` feature is off, IF the typestate attribute sets `diagram`, THEN morphstate SHALL report a compile error that names the feature.

- **Status:** active since 2026-12-03
- **Last write:** 2026-12-03 linked at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (a compile-fail test and a unit test of the parser check the error)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D004](../areas/DOC.md#doc-d004) The diagram option exists only with the feature
- **Terms:** `compile error`, `feature`, `typestate attribute`
- **Implemented in:** `src/machine.rs::<Args>::parse`
- **Enforced in:** test: `src/tests/diagrams.rs::without_the_feature_the_diagram_option_is_an_error`, test: `tests/ui/diagrams_off/diagram_option.rs`
- **Code mode:** autonomous

### <a id="doc-r013"></a>DOC-R013 The README draws the first example

> morphstate SHALL show in its README the diagram that the macros give for its first example, below a copy of that example.

- **Status:** active since 2026-12-03
- **Last write:** 2026-12-03 amended at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (a test reads the README and compares it with the documentation)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D005](../areas/DOC.md#doc-d005) The diagram is on the front page of the crate
- **Terms:** `copy`
- **Implemented in:** `README.md`
- **Enforced in:** test: `src/tests/diagrams.rs::the_readme_draws_the_diagram_of_the_same_first_example`
- **Code mode:** autonomous

The README is the page of morphstate on `crates.io`, where a reader first lands, and GitHub and `crates.io` draw its Mermaid block without a script (DOC-D005).


## Decisions

### <a id="doc-d001"></a>DOC-D001 Diagrams: a Mermaid block per impl, joined by a script on the struct

> Each impl adds a Mermaid diagram of its transitions to its docs, and a script on the struct joins them for each state parameter.

- **Status:** active since 2026-11-26
- **Last write:** 2026-12-03 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `blocks-and-join`: A marked Mermaid block for each impl, a script on the struct that joins and draws them, and text where the script does not run. Because: Each impl knows only its own transitions, so the whole machine can only be drawn on the page of the struct, where all impls meet.
- **Rejected:** `edges-on-struct`: The author lists the transitions on the struct as well. Because: It repeats each transition and can disagree with the methods.
- **Rejected:** `header-script`: The old script in the header of the page, which read the page of `rustdoc` and which the author had to wire into `Cargo.toml`. Because: It broke when `rustdoc` changed its pages, and each author had to set it up.
- **Rejected:** `module-attribute`: One attribute on a module that sees the whole machine. Because: MACRO-D001 already rejects one module for the machine.
- **Rejected:** `per-impl-only`: Only the diagram of each impl. Because: The reader would not see the whole machine, which NEED-005 asks for.
- **Rejected:** `svg`: An image drawn at compile time. Because: No macro sees all impls at once, so it could only draw a part.
- **Lock-in:** cheap
- **Grounds:** [DOC-A001](../areas/DOC.md#doc-a001) docs.rs runs the diagram script, and Mermaid draws there; [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [EV-004](../needs.md#ev-004) Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features
- **Terms:** `Mermaid`, `impl`, `script`, `state parameter`, `struct`, `transition`
- **Taken on behalf of:** nikessel (medium, review when event `first-release` fires): It replaces nikessel's own design for diagrams, and it rests on a script that docs.rs may change how it treats.

Shape: each `#[transitions]` impl gets a doc block ```` ```mermaid ```` with `stateDiagram-v2` and one line per edge per state parameter, `Placed --> Shipped: ship`, an error-state edge labelled `ship fails`, a generic old state drawn from each listed state, or from one node for any state where the parameter has no list, each state with a node id of its own (a state such as `Tagged<u8>` is no valid id, so ids are made from the tokens and numbered where two would clash, with the state as written as the label), and a comment line `%% morphstate Order S` that marks it. The struct's docs get a small inline `<script>` that finds the marked blocks on the page, joins the blocks of each state parameter into one diagram, and loads Mermaid from a pinned jsdelivr URL with SRI. Without JS, or before the script runs, the blocks show as text, which still lists the edges. `#[typestate(S, diagram = false)]` turns it off. EV-004: docs.rs sends no CSP, so the inline script runs; whether Mermaid then renders there is DOC-A001 (an assumption). Old crate (EV-001): a header script the user wired into `[package.metadata.docs.rs]`, which read rustdoc's HTML structure. Lock-in cheap: docs are not API.


Built differently from the context above, which says node ids are numbered where two would clash: each id is `s_` followed by the spelling of the state, with every character other than an ASCII letter or digit written as an escape of its code point. Two different spellings then never share an id, in any order of the edges, so no numbering is needed and an id does not depend on which other states the diagram holds.


### <a id="doc-d002"></a>DOC-D002 Diagrams come with a feature that is off

> The state diagrams come only with the feature `diagrams` of morphstate, which is off by default.

- **Status:** active since 2026-12-03
- **Last write:** 2026-12-03 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `feature-off`: A feature `diagrams`, off by default, turns the diagrams and the script on; `diagram = false` still keeps them off for one struct. Because: nikessel asked that a crate get the diagrams only when it asks for them, and that the documentation of morphstate still show them.
- **Rejected:** `feature-on`: A feature that is on by default Because: A crate would get the script without asking for it, which nikessel asked against.
- **Rejected:** `on-by-default`: Diagrams on for every typestate type, with `diagram = false` to keep them off for one struct, as the first code did Because: nikessel asked for the diagrams to be off unless a crate asks for them.
- **Lock-in:** cheap
- **Grounds:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `default`, `feature`, `state`

On 2026-12-03, after the first code merged, nikessel asked to check that the state diagrams are a feature, to leave it off by default, and to show the diagrams in the documentation of morphstate. The first code had no feature: every typestate type got the diagrams, and only `diagram = false` turned them off for one struct. claude recorded this ruling as the one of nikessel; the name of the feature is the one of claude. Cargo turns a feature on for the whole build, so one crate that turns it on gives the diagrams to every typestate type of that build.


### <a id="doc-d004"></a>DOC-D004 The diagram option exists only with the feature

> Without the `diagrams` feature, the typestate attribute takes no option, and `diagram` is a compile error that names the feature.

- **Status:** active since 2026-12-03
- **Last write:** 2026-12-03 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `error-without-feature`: With the feature off, `diagram = false` and `diagram = true` are compile errors that say to turn the feature on or to remove the option. With the feature on, `diagram = false` keeps the diagrams off for one struct, as before. Because: nikessel asked that without the feature the option not exist at all.
- **Rejected:** `ignored`: The option is accepted and does nothing without the feature, as the first code of the feature did Because: nikessel asked that the option not exist without the feature, and an option that does nothing hides that the diagrams are off.
- **Lock-in:** cheap
- **Grounds:** [DOC-D002](../areas/DOC.md#doc-d002) Diagrams come with a feature that is off
- **Terms:** `compile error`, `feature`, `typestate attribute`

On 2026-12-03, reviewing the pull request of the feature, nikessel said that without the `diagrams` feature the `diagram` option should not exist at all.


### <a id="doc-d005"></a>DOC-D005 The diagram is on the front page of the crate

> The README, which `crates.io` shows as the page of morphstate, and the start of the crate documentation both draw the diagram of the first example. Tests check both against what the macros give.

- **Status:** active since 2026-12-03
- **Last write:** 2026-12-03 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `readme-and-start`: The README holds the first example of the crate documentation and its Mermaid block, which `crates.io` and GitHub draw. The crate documentation draws the same diagram right after its first example, with the script. Because: nikessel wants the diagrams where a reader first lands, the page of morphstate on `crates.io`.
- **Rejected:** `image`: An image of the diagram in the README Because: `crates.io` and GitHub draw a Mermaid block themselves, so an image would only go out of step with the code.
- **Rejected:** `section-only`: The diagram only in the section on diagrams of the crate documentation, as DOC-D003 had it Because: nikessel wants the diagram where a reader first lands, and a reader of `crates.io` sees the README only.
- **Lock-in:** cheap
- **Grounds:** [DOC-D002](../areas/DOC.md#doc-d002) Diagrams come with a feature that is off

On 2026-12-03 nikessel said, of the first pull request of the feature, that the diagrams belong on the main page, where a reader lands on `crates.io` for the first time. morphstate is one crate, so its page on docs.rs and its README on `crates.io` are both that page. The source of `crates.io` draws a Mermaid block in a README, as GitHub does.


## Assumptions

### <a id="doc-a001"></a>DOC-A001 docs.rs runs the diagram script, and Mermaid draws there

> On `docs.rs`, the script that morphstate puts in the docs of a typestate type runs, and Mermaid draws its diagrams.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Grade:** medium, review when event `first-release` fires
- **Signpost:** The diagrams of the first release show as text on `docs.rs`.
- **Verdict:** open
- **Cited by:** [DOC-R002](../areas/DOC.md#doc-r002) A script joins the diagrams; [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct

## Retired

- <a id="doc-d003"></a>DOC-D003 The crate documentation draws its first example: retired 2026-12-03 (superseded by [DOC-D005](../areas/DOC.md#doc-d005) The diagram is on the front page of the crate)
