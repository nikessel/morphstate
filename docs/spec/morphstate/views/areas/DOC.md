# DOC: Documentation output

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

What the macros add to the documentation of an author's crate: the state diagrams and the script that joins them.

- **Risk:** low
- **May depend on:** [CRATE](../areas/CRATE.md) The crate, [MACRO](../areas/MACRO.md) How the macros read code and meet, [TRANS](../areas/TRANS.md) Transitions, [TYPE](../areas/TYPE.md) The typestate type
- **Autonomy:** default autonomous, ceiling autonomous

## Decisions

### <a id="doc-d001"></a>DOC-D001 Diagrams: a Mermaid block per impl, joined by a script on the struct

> Each impl adds a Mermaid diagram of its transitions to its docs, and a script on the struct joins them for each state parameter.

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at autonomous by claude (claude-opus-5-5) for nikessel, delegated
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

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Grade:** medium, review when event `first-release` fires
- **Signpost:** The diagrams of the first release show as text on `docs.rs`.
- **Verdict:** open
- **Cited by:** [DOC-D001](../areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct
