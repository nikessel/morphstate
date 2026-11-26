# DOC: Documentation output

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

What the macros add to the documentation of an author's crate: the state diagrams and the script that joins them.

- **Risk:** low
- **May depend on:** [CRATE](../areas/CRATE.md) The crate, [MACRO](../areas/MACRO.md) How the macros read code and meet, [TRANS](../areas/TRANS.md) Transitions, [TYPE](../areas/TYPE.md) The typestate type
- **Autonomy:** default autonomous, ceiling autonomous
- **Deferred:** build until when event `code-pr` fires: The code comes in its own pull request on top of this spec, so that the spec is reviewed first.

## Requirements

### <a id="doc-r001"></a>DOC-R001 A diagram for each transitions impl

> morphstate SHALL add to the documentation of each transitions impl a Mermaid state diagram of its transitions.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `Mermaid`, `impl`, `state`, `transition`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="doc-r002"></a>DOC-R002 A script joins the diagrams

> morphstate SHALL give the documentation of each typestate type a script that joins its diagrams into one diagram for each state parameter.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** high; **lock-in:** costly
- **Enforced by:** inspection (only a browser runs the script, and the tests run none)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct; [DOC-A001](../areas/DOC.md#doc-a001) docs.rs runs the diagram script, and Mermaid draws there; [EV-004](../needs.md#ev-004) Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features
- **Terms:** `script`, `state parameter`, `typestate type`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="doc-r003"></a>DOC-R003 Edges carry the name of the transition

> morphstate SHALL label each edge of a diagram with the name of its transition.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `transition`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="doc-r004"></a>DOC-R004 Diagrams can be turned off

> WHERE the typestate attribute sets `diagram = false`, morphstate SHALL add no diagram for that typestate type.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `typestate attribute`, `typestate type`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="doc-r005"></a>DOC-R005 Each state has its own node

> morphstate SHALL give each state of a diagram a node id that no other state of that diagram shares.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** medium; **lock-in:** costly
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `state`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="doc-r006"></a>DOC-R006 Edges to an error state are marked

> morphstate SHALL mark each edge to an error state as a failure.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `error state`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="doc-r007"></a>DOC-R007 A transition from any listed state

> WHERE the old state of a transition is a type parameter with a state list, morphstate SHALL draw its edge from each listed state.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `state`, `state list`, `transition`, `type parameter`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

### <a id="doc-r008"></a>DOC-R008 A transition from any state

> WHERE the old state of a transition is a type parameter with no list, morphstate SHALL draw its edge from one node for any state.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (only the generated documentation shows the diagram)
- **Refines:** [NEED-005](../needs.md#need-005) State diagram in the documentation
- **Cites:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
- **Terms:** `state`, `transition`, `type parameter`
- **Implemented in:** none
- **Enforced in:** none
- **Code mode:** unknown:not built yet

## Decisions

### <a id="doc-d001"></a>DOC-D001 Diagrams: a Mermaid block per impl, joined by a script on the struct

> Each impl adds a Mermaid diagram of its transitions to its docs, and a script on the struct joins them for each state parameter.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Chosen:** `blocks-and-join`: A marked Mermaid block for each impl, a script on the struct that joins and draws them, and text where the script does not run. Because: Each impl knows only its own transitions, so the whole machine can only be drawn on the page of the struct, where all impls meet.
- **Rejected:** `edges-on-struct`: The author lists the transitions on the struct as well. Because: It repeats each transition and can disagree with the methods.
- **Rejected:** `header-script`: The old script in the header of the page, which read the page of `rustdoc` and which the author had to wire into `Cargo.toml`. Because: It broke when `rustdoc` changed its pages, and each author had to set it up.
- **Rejected:** `module-attribute`: One attribute on a module that sees the whole machine. Because: MACRO-D001 already rejects one module for the machine.
- **Rejected:** `per-impl-only`: Only the diagram of each impl. Because: The reader would not see the whole machine, which NEED-005 asks for.
- **Rejected:** `svg`: An image drawn at compile time. Because: No macro sees all impls at once, so it could only draw a part.
- **Lock-in:** cheap
- **Grounds:** [DOC-A001](../areas/DOC.md#doc-a001) docs.rs runs the diagram script, and Mermaid draws there; [EV-001](../needs.md#ev-001) The previous morphstate, as read from its code; [EV-004](../needs.md#ev-004) Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features
- **Terms:** `Mermaid`, `impl`, `script`, `state parameter`, `struct`, `transition`
- **Taken on behalf of:** nikessel (medium, review when event `nikessel-review` fires): It replaces nikessel's own design for diagrams, and it rests on a script that docs.rs may change how it treats.

Shape: each `#[transitions]` impl gets a doc block ```` ```mermaid ```` with `stateDiagram-v2` and one line per edge per state parameter, `Placed --> Shipped: ship`, an error-state edge labelled `ship fails`, a generic old state drawn from each listed state, or from one node for any state where the parameter has no list, each state with a node id of its own (a state such as `Tagged<u8>` is no valid id, so ids are made from the tokens and numbered where two would clash, with the state as written as the label), and a comment line `%% morphstate Order S` that marks it. The struct's docs get a small inline `<script>` that finds the marked blocks on the page, joins the blocks of each state parameter into one diagram, and loads Mermaid from a pinned jsdelivr URL with SRI. Without JS, or before the script runs, the blocks show as text, which still lists the edges. `#[typestate(S, diagram = false)]` turns it off. EV-004: docs.rs sends no CSP, so the inline script runs; whether Mermaid then renders there is DOC-A001 (an assumption). Old crate (EV-001): a header script the user wired into `[package.metadata.docs.rs]`, which read rustdoc's HTML structure. Lock-in cheap: docs are not API.


## Assumptions

### <a id="doc-a001"></a>DOC-A001 docs.rs runs the diagram script, and Mermaid draws there

> On `docs.rs`, the script that morphstate puts in the docs of a typestate type runs, and Mermaid draws its diagrams.

- **Status:** active since 2026-11-26
- **Last write:** 2026-11-26 status at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Grade:** medium, review when event `first-release` fires
- **Signpost:** The diagrams of the first release show as text on `docs.rs`.
- **Verdict:** open
- **Cited by:** [DOC-R002](../areas/DOC.md#doc-r002) A script joins the diagrams; [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
