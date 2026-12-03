# morphstate: decisions

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

## [CRATE](areas/CRATE.md) The crate

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [CRATE-D001](areas/CRATE.md#crate-d001) One proc-macro crate, with its logic on proc_macro2 | morphstate is one `proc-macro` crate with no crate for run time, and its logic works on `proc_macro2` tokens so that tests can call it. | `one-crate` | active | nikessel (high/likely) |
| [CRATE-D002](areas/CRATE.md#crate-d002) Parse with syn 3 | morphstate parses its input with `syn` 3. | `syn3` | active | nikessel (high/likely) |
| [CRATE-D003](areas/CRATE.md#crate-d003) Oldest Rust release 1.85, edition 2024; user crates on editions 2021 and 2024 | morphstate builds with Rust 1.85 and later, is written in edition 2024, and supports user crates of the 2021 and 2024 editions. | `msrv-185` | active | nikessel (high/likely) |
| [CRATE-D004](areas/CRATE.md#crate-d004) How the crate is verified | morphstate is verified in layers: compile-fail tests, run-time tests, snapshots, a `no_std` crate, a check for unsafe code, a mutation corpus, Clippy and Rust 1.85. | `layered` | active | nikessel (high/likely) |

## [DIAG](areas/DIAG.md) Compile errors

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [DIAG-D001](areas/DIAG.md#diag-d001) The error contract | Each mistake the macros can see is a compile error at the wrong tokens that says what to write, and the macros never panic. | `contract` | active | nikessel (high/likely) |

## [DOC](areas/DOC.md) Documentation output

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [DOC-D001](areas/DOC.md#doc-d001) Diagrams: a Mermaid block per impl, joined by a script on the struct | Each impl adds a Mermaid diagram of its transitions to its docs, and a script on the struct joins them for each state parameter. | `blocks-and-join` | active | nikessel (medium) |
| [DOC-D002](areas/DOC.md#doc-d002) Diagrams come with a feature that is off | The state diagrams come only with the feature `diagrams` of morphstate, which is off by default. | `feature-off` | active |  |
| [DOC-D003](areas/DOC.md#doc-d003) The crate documentation draws its first example (retired) | The documentation of morphstate shows the drawn diagram of its first example. A test checks that diagram against what the macros give. | `checked-part` | retired | nikessel (medium) |
| [DOC-D004](areas/DOC.md#doc-d004) The diagram option exists only with the feature | Without the `diagrams` feature, the typestate attribute takes no option, and `diagram` is a compile error that names the feature. | `error-without-feature` | active |  |
| [DOC-D005](areas/DOC.md#doc-d005) The diagram is on the front page of the crate | The README, which `crates.io` shows as the page of morphstate, and the start of the crate documentation both draw the diagram of the first example. Tests check both against what the macros give. | `readme-and-start` | active |  |

## [MACRO](areas/MACRO.md) How the macros read code and meet

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [MACRO-D001](areas/MACRO.md#macro-d001) Link an impl to its struct through the macro namespace | The typestate attribute binds a hidden macro under the name of the struct, and the transitions attribute calls it to read the struct. | `namespace` | active | nikessel (medium) |
| [MACRO-D002](areas/MACRO.md#macro-d002) Guesses from tokens are confirmed by the compiler | The macros recognise `PhantomData`, `Result`, `Option` and states by their tokens, and the generated code names each by an absolute path. | `absolute-paths` | active | nikessel (high/likely) |
| [MACRO-D003](areas/MACRO.md#macro-d003) Macros read only their input, held by Clippy | The macros read nothing but their input, which Clippy holds through its `disallowed_methods` lint, with a `dylint` lint only where Clippy cannot. | `clippy` | active |  |

## [TRANS](areas/TRANS.md) Transitions

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [TRANS-D001](areas/TRANS.md#trans-d001) Syntax of transitions | An impl takes the transitions attribute, and each transition takes `transition(A => B)`, which may also name its state parameter. | `method-attribute` | active | nikessel (high/likely) |
| [TRANS-D002](areas/TRANS.md#trans-d002) The return type uses the placeholder | The return type of a transition names the new value with the placeholder, and morphstate writes out the full type. | `placeholder` | active | nikessel (high/likely) |
| [TRANS-D003](areas/TRANS.md#trans-d003) The body runs in a closure that returns the new data | The body of a transition always runs in a closure with its return type written out, an async closure for an async method. | `closure` | active | nikessel (medium) |
| [TRANS-D004](areas/TRANS.md#trans-d004) The kinds of transition | A transition returns the new value, or `Result` or `Option` of it, in the five kinds of the old crate, each also async. | `old-kinds` | active | nikessel (high/likely) |
| [TRANS-D005](areas/TRANS.md#trans-d005) A transition takes self by value | A transition takes `self` or `mut self`, and any other receiver is rejected. | `by-value` | active | nikessel (high/very_likely) |
| [TRANS-D006](areas/TRANS.md#trans-d006) The old state is found by its spelling, through defaults | morphstate finds the state parameter that a transition changes by matching its old state against the arguments of the type of the impl. | `spelling-with-defaults` | active | nikessel (medium) |

## [TYPE](areas/TYPE.md) The typestate type

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [TYPE-D001](areas/TYPE.md#type-d001) State parameters are named in the attribute | The typestate attribute names the state parameters, as in `typestate(S, P)`, and every other generic parameter passes through unchanged. | `named-in-attribute` | active | nikessel (high/likely) |
| [TYPE-D002](areas/TYPE.md#type-d002) The data of a state lives in the field typed by its state parameter | The data of a state lives in the one field whose type is exactly its state parameter, and code reads it through that field. | `exact-field` | active | nikessel (high/likely) |
| [TYPE-D003](areas/TYPE.md#type-d003) Three roles of a field; any other use of a state parameter is rejected | Each field is a data field, a marker field or a plain field, and any other field that names a state parameter is rejected. | `three-roles` | active | nikessel (medium) |
| [TYPE-D004](areas/TYPE.md#type-d004) Sealed state lists, with the bound added by the macro | A state list generates a sealed trait that each listed state implements, and the macro adds the bound of that trait to the state parameter. | `seal-and-bound` | active | nikessel (medium) |
| [TYPE-D005](areas/TYPE.md#type-d005) No start state and no generated constructor | morphstate generates no constructor and has no start state, so the author builds the first value and controls who may build it. | `author-builds` | active | nikessel (high/likely) |
| [TYPE-D006](areas/TYPE.md#type-d006) A state may be any type | A state may be any type the author writes, and morphstate generates no state types. | `any-type` | active | nikessel (high/likely) |
| [TYPE-D007](areas/TYPE.md#type-d007) Structs with named fields and tuple structs | The typestate attribute accepts structs with named fields and tuple structs, and it rejects other items. | `named-and-tuple` | active | nikessel (high/very_likely) |
| [TYPE-D008](areas/TYPE.md#type-d008) No erased enum in the first release | The first release of morphstate generates no enum that holds a value in any of its states. | `none-yet` | active | nikessel (low) |
| [TYPE-D009](areas/TYPE.md#type-d009) No methods per combination of states in the first release | The first release of morphstate generates no methods that dispatch on the combination of states. | `plain-impls` | active | nikessel (low) |
