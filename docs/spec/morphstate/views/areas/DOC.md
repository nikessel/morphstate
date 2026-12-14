# DOC: Documentation output

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

What the macros add to the documentation of an author's crate. It holds no active item since the state diagrams were removed on 2026-12-14.

- **Risk:** low
- **May depend on:** [CRATE](../areas/CRATE.md) The crate, [MACRO](../areas/MACRO.md) How the macros read code and meet, [TRANS](../areas/TRANS.md) Transitions, [TYPE](../areas/TYPE.md) The typestate type
- **Autonomy:** ceiling autonomous
- **Deferred:** review until when event `first-release` fires: The deferred build landed with the code pull request, which nikessel went over and merged, and the change to the diagrams goes to nikessel in its own pull request, so the area is next checked when morphstate is published.

## Retired

- <a id="doc-r001"></a>DOC-R001 A diagram for each transitions impl: retired 2026-12-14 (deleted)
- <a id="doc-r002"></a>DOC-R002 A script joins the diagrams: retired 2026-12-14 (deleted)
- <a id="doc-r003"></a>DOC-R003 Edges carry the name of the transition: retired 2026-12-14 (deleted)
- <a id="doc-r004"></a>DOC-R004 Diagrams can be turned off: retired 2026-12-14 (deleted)
- <a id="doc-r005"></a>DOC-R005 Each state has its own node: retired 2026-12-14 (deleted)
- <a id="doc-r006"></a>DOC-R006 Edges to an error state are marked: retired 2026-12-14 (deleted)
- <a id="doc-r007"></a>DOC-R007 A transition from any listed state: retired 2026-12-14 (deleted)
- <a id="doc-r008"></a>DOC-R008 A transition from any state: retired 2026-12-14 (deleted)
- <a id="doc-r009"></a>DOC-R009 No diagrams without the feature: retired 2026-12-14 (deleted)
- <a id="doc-r010"></a>DOC-R010 The feature is off by default: retired 2026-12-14 (deleted)
- <a id="doc-r011"></a>DOC-R011 The documentation draws its first example: retired 2026-12-14 (deleted)
- <a id="doc-r012"></a>DOC-R012 The diagram option needs the feature: retired 2026-12-14 (deleted)
- <a id="doc-r013"></a>DOC-R013 The README draws the first example: retired 2026-12-14 (deleted)
- <a id="doc-d001"></a>DOC-D001 How the state diagrams are drawn: retired 2026-12-14 (deleted)
- <a id="doc-d002"></a>DOC-D002 Whether the diagrams come with a feature: retired 2026-12-14 (deleted)
- <a id="doc-d003"></a>DOC-D003 The crate documentation draws its first example: retired 2026-12-03 (superseded by [DOC-D005](../areas/DOC.md#doc-d005) Where the crate's own docs show a diagram (retired))
- <a id="doc-d004"></a>DOC-D004 The diagram option without the feature: retired 2026-12-14 (deleted)
- <a id="doc-d005"></a>DOC-D005 Where the crate's own docs show a diagram: retired 2026-12-14 (deleted)
- <a id="doc-a001"></a>DOC-A001 docs.rs runs the diagram script, and Mermaid draws there: retired 2026-12-14 (deleted)
