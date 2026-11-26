# morphstate: trace table

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

Each requirement with its enforcers and anchors. A stale link is one whose target changed since the link was reviewed.

| requirement | status | enforced by | implemented in | enforced in | code mode | stale links |
|---|---|---|---|---|---|---|
| [CRATE-R001](areas/CRATE.md#crate-r001) Generated code needs only core | active | test | none | none | unknown:not built yet | none |
| [CRATE-R002](areas/CRATE.md#crate-r002) No unsafe code in the crate | active | construction | none | none | unknown:not built yet | none |
| [CRATE-R003](areas/CRATE.md#crate-r003) No unsafe code generated | active | test | none | none | unknown:not built yet | none |
| [CRATE-R004](areas/CRATE.md#crate-r004) Editions 2021 and 2024 | active | test | none | none | unknown:not built yet | none |
| [DIAG-R001](areas/DIAG.md#diag-r001) Errors point at the wrong tokens | active | test | none | none | unknown:not built yet | none |
| [DIAG-R002](areas/DIAG.md#diag-r002) Every mistake in one build | active | test | none | none | unknown:not built yet | none |
| [DIAG-R003](areas/DIAG.md#diag-r003) No panic | active | test | none | none | unknown:not built yet | none |
| [DIAG-R004](areas/DIAG.md#diag-r004) Calls in a wrong state do not compile | active | test | none | none | unknown:not built yet | none |
| [DIAG-R005](areas/DIAG.md#diag-r005) The error for an unlisted state names the list | active | test | none | none | unknown:not built yet | none |
| [DIAG-R006](areas/DIAG.md#diag-r006) The error for an unlisted state names the trait | active | test | none | none | unknown:not built yet | none |
| [DOC-R001](areas/DOC.md#doc-r001) A diagram for each transitions impl | active | test | none | none | unknown:not built yet | none |
| [DOC-R002](areas/DOC.md#doc-r002) A script joins the diagrams | active | inspection | none | none | unknown:not built yet | none |
| [DOC-R003](areas/DOC.md#doc-r003) Edges carry the name of the transition | active | test | none | none | unknown:not built yet | none |
| [DOC-R004](areas/DOC.md#doc-r004) Diagrams can be turned off | active | test | none | none | unknown:not built yet | none |
| [DOC-R005](areas/DOC.md#doc-r005) Each state has its own node | active | test | none | none | unknown:not built yet | none |
| [DOC-R006](areas/DOC.md#doc-r006) Edges to an error state are marked | active | test | none | none | unknown:not built yet | none |
| [DOC-R007](areas/DOC.md#doc-r007) A transition from any listed state | active | test | none | none | unknown:not built yet | none |
| [DOC-R008](areas/DOC.md#doc-r008) A transition from any state | active | test | none | none | unknown:not built yet | none |
| [MACRO-R001](areas/MACRO.md#macro-r001) An impl may be in any module | active | test | none | none | unknown:not built yet | none |
| [MACRO-R002](areas/MACRO.md#macro-r002) Generated code names items by absolute path | active | test | none | none | unknown:not built yet | none |
| [MACRO-R003](areas/MACRO.md#macro-r003) Macros read only their input | active | analysis | none | none | unknown:not built yet | none |
| [MACRO-R004](areas/MACRO.md#macro-r004) Macros keep no state | active | analysis | none | none | unknown:not built yet | none |
| [MACRO-R005](areas/MACRO.md#macro-r005) The documentation names the dependency | active | inspection | none | none | unknown:not built yet | none |
| [TRANS-R001](areas/TRANS.md#trans-r001) A transition returns the value in the new state | active | test | none | none | unknown:not built yet | none |
| [TRANS-R002](areas/TRANS.md#trans-r002) Plain fields move unchanged | active | test | none | none | unknown:not built yet | none |
| [TRANS-R003](areas/TRANS.md#trans-r003) The new data goes into the data field | active | test | none | none | unknown:not built yet | none |
| [TRANS-R004](areas/TRANS.md#trans-r004) Marker fields are made anew | active | test | none | none | unknown:not built yet | none |
| [TRANS-R005](areas/TRANS.md#trans-r005) Unnamed state parameters keep their state | active | test | none | none | unknown:not built yet | none |
| [TRANS-R006](areas/TRANS.md#trans-r006) The body runs as a closure | active | test | none | none | unknown:not built yet | none |
| [TRANS-R007](areas/TRANS.md#trans-r007) The return type of the body closure | active | test | none | none | unknown:not built yet | none |
| [TRANS-R008](areas/TRANS.md#trans-r008) The body of a recoverable transition returns the error alone | active | test | none | none | unknown:not built yet | none |
| [TRANS-R009](areas/TRANS.md#trans-r009) The body of a transition with an error state returns its data | active | test | none | none | unknown:not built yet | none |
| [TRANS-R010](areas/TRANS.md#trans-r010) An async body runs as an async closure | active | test | none | none | unknown:not built yet | none |
| [TRANS-R011](areas/TRANS.md#trans-r011) The body may move the old data | active | test | none | none | unknown:not built yet | none |
| [TRANS-R012](areas/TRANS.md#trans-r012) A failed Result transition returns the error alone | active | test | none | none | unknown:not built yet | none |
| [TRANS-R013](areas/TRANS.md#trans-r013) A failed transition can hand back the old value | active | test | none | none | unknown:not built yet | none |
| [TRANS-R014](areas/TRANS.md#trans-r014) A failed transition can go to its error state | active | test | none | none | unknown:not built yet | none |
| [TRANS-R015](areas/TRANS.md#trans-r015) A failed Option transition returns None alone | active | test | none | none | unknown:not built yet | none |
| [TRANS-R016](areas/TRANS.md#trans-r016) Async transitions | active | test | none | none | unknown:not built yet | none |
| [TRANS-R017](areas/TRANS.md#trans-r017) Several state parameters change from one tuple | active | test | none | none | unknown:not built yet | none |
| [TRANS-R018](areas/TRANS.md#trans-r018) A transition takes self by value | active | test | none | none | unknown:not built yet | none |
| [TRANS-R019](areas/TRANS.md#trans-r019) Transitions from a default state | active | test | none | none | unknown:not built yet | none |
| [TRANS-R020](areas/TRANS.md#trans-r020) Transitions from any state | active | test | none | none | unknown:not built yet | none |
| [TRANS-R021](areas/TRANS.md#trans-r021) Transitions are must_use | active | test | none | none | unknown:not built yet | none |
| [TRANS-R022](areas/TRANS.md#trans-r022) A transition attribute outside a transitions impl is rejected | active | test | none | none | unknown:not built yet | none |
| [TRANS-R023](areas/TRANS.md#trans-r023) Other methods stay unchanged | active | test | none | none | unknown:not built yet | none |
| [TRANS-R024](areas/TRANS.md#trans-r024) An old state the impl does not have is rejected | active | test | none | none | unknown:not built yet | none |
| [TRANS-R025](areas/TRANS.md#trans-r025) A transition may name its state parameter | active | test | none | none | unknown:not built yet | none |
| [TRANS-R026](areas/TRANS.md#trans-r026) An old state that matches several arguments is rejected | active | test | none | none | unknown:not built yet | none |
| [TRANS-R027](areas/TRANS.md#trans-r027) A return type of no allowed form is rejected | active | test | none | none | unknown:not built yet | none |
| [TRANS-R028](areas/TRANS.md#trans-r028) A named state parameter must have the old state | active | test | none | none | unknown:not built yet | none |
| [TRANS-R029](areas/TRANS.md#trans-r029) One change for each state parameter | active | test | none | none | unknown:not built yet | none |
| [TRANS-R030](areas/TRANS.md#trans-r030) A trait impl is rejected | active | test | none | none | unknown:not built yet | none |
| [TRANS-R031](areas/TRANS.md#trans-r031) A spelled default is checked | active | test | none | none | unknown:not built yet | none |
| [TYPE-R001](areas/TYPE.md#type-r001) The attribute names the state parameters | active | test | none | none | unknown:not built yet | none |
| [TYPE-R002](areas/TYPE.md#type-r002) Other generic parameters pass through | active | test | none | none | unknown:not built yet | none |
| [TYPE-R003](areas/TYPE.md#type-r003) The data field of a state parameter | active | test | none | none | unknown:not built yet | none |
| [TYPE-R004](areas/TYPE.md#type-r004) Two data fields for one state parameter are rejected | active | test | none | none | unknown:not built yet | none |
| [TYPE-R005](areas/TYPE.md#type-r005) Other uses of a state parameter in a field are rejected | active | test | none | none | unknown:not built yet | none |
| [TYPE-R006](areas/TYPE.md#type-r006) A state list generates a trait | active | test | none | none | unknown:not built yet | none |
| [TYPE-R007](areas/TYPE.md#type-r007) The trait of a state list is sealed | active | test | none | none | unknown:not built yet | none |
| [TYPE-R008](areas/TYPE.md#type-r008) The struct is bounded by the trait of its state list | active | test | none | none | unknown:not built yet | none |
| [TYPE-R009](areas/TYPE.md#type-r009) The trait of a state list has the visibility of the struct | active | test | none | none | unknown:not built yet | none |
| [TYPE-R010](areas/TYPE.md#type-r010) Tuple structs | active | test | none | none | unknown:not built yet | none |
| [TYPE-R011](areas/TYPE.md#type-r011) Other items are rejected | active | test | none | none | unknown:not built yet | none |
| [TYPE-R012](areas/TYPE.md#type-r012) Any type is a state | active | test | none | none | unknown:not built yet | none |
| [TYPE-R013](areas/TYPE.md#type-r013) A name that is not a type parameter is rejected | active | test | none | none | unknown:not built yet | none |
| [TYPE-R014](areas/TYPE.md#type-r014) Several typestate types in one module | active | test | none | none | unknown:not built yet | none |
