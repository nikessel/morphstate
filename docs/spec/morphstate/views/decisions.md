# morphstate: decisions

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

## [CRATE](areas/CRATE.md) The crate

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [CRATE-D001](areas/CRATE.md#crate-d001) How the crate is split | morphstate is one `proc-macro` crate with no crate for run time, and its logic works on `proc_macro2` tokens so that tests can call it. | `one-crate` | active | nikessel (high/likely) |
| [CRATE-D002](areas/CRATE.md#crate-d002) The major version of syn | morphstate parses its input with `syn` 3. | `syn3` | active | nikessel (high/likely) |
| [CRATE-D003](areas/CRATE.md#crate-d003) The oldest Rust release and the editions supported | morphstate builds with Rust 1.85 and later, is written in edition 2024, and supports user crates of the 2021 and 2024 editions. | `msrv-185` | active | nikessel (high/likely) |
| [CRATE-D004](areas/CRATE.md#crate-d004) How the crate is verified | morphstate is verified in layers: compile-fail tests, run-time tests, snapshots, a `no_std` crate, a check for unsafe code, a mutation corpus, Clippy and Rust 1.85. | `layered` | active | nikessel (high/likely) |

## [DEV](areas/DEV.md) Development practices

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [DEV-D001](areas/DEV.md#dev-d001) How the code turns a lint off at one place | morphstate's code turns a lint off at one place only with an `#[expect]` that gives a real reason, and each `#[ignore]` gives its reason. | `expect-with-reason` | active | nikessel (high/very_likely) |
| [DEV-D002](areas/DEV.md#dev-d002) What the code does with an error it does not pass on | morphstate's code passes on, matches or reports each error, and never turns one into a fallback value or drops a must_use value unseen. | `handle-or-pass` | active | nikessel (high/very_likely) |
| [DEV-D003](areas/DEV.md#dev-d003) The type of an error in the code | morphstate's code gives each error a type its caller can match, never a bare `String`. | `typed` | active | nikessel (high/very_likely) |
| [DEV-D004](areas/DEV.md#dev-d004) How the code converts numbers | morphstate's code converts a number with `From` or `TryFrom`, never with an `as` cast that can lose part of the value. | `from-try-from` | active | nikessel (high/very_likely) |
| [DEV-D005](areas/DEV.md#dev-d005) What a test must do to count as a check | Each test of morphstate asserts its claim, takes one path through its body, and neither sleeps nor reads the real clock. | `assert-no-branch` | active | nikessel (high/likely) |
| [DEV-D006](areas/DEV.md#dev-d006) Where the rules on generated code are checked | morphstate checks the rules on its generated code both by lints on its `quote!` sources and by tests on expanded samples. | `lint-and-test` | active | nikessel (high/likely) |
| [DEV-D007](areas/DEV.md#dev-d007) The span of errors and of names the macros make up | morphstate gives each error the span of the input tokens it is about, and each name it makes up `Span::mixed_site()` unless the user calls it. | `input-and-mixed-site` | active | nikessel (high/very_likely) |
| [DEV-D008](areas/DEV.md#dev-d008) How the code checks its input | morphstate's code reads each macro input once into types that hold only checked values, and later code takes those types. | `parse-once` | active | nikessel (high/likely) |
| [DEV-D009](areas/DEV.md#dev-d009) Where public items are documented | Each public item of morphstate has a doc comment where it is declared, which says when a function fails or panics. | `doc-at-item` | active | nikessel (high/very_likely) |

## [DIAG](areas/DIAG.md) Compile errors

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [DIAG-D001](areas/DIAG.md#diag-d001) How the macros report a mistake in their input | Each mistake the macros can see is a compile error at the wrong tokens that says what to write, and the macros never panic. | `contract` | active | nikessel (high/likely) |

## [DOC](areas/DOC.md) Documentation output

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [DOC-D001](areas/DOC.md#doc-d001) How the state diagrams are drawn (retired) | Each impl adds a Mermaid diagram of its transitions to its docs, and a script on the struct joins them for each state parameter. | `blocks-and-join` | retired | nikessel (medium) |
| [DOC-D002](areas/DOC.md#doc-d002) Whether the diagrams come with a feature (retired) | The state diagrams come only with the feature `diagrams` of morphstate, which is off by default. | `feature-off` | retired |  |
| [DOC-D003](areas/DOC.md#doc-d003) The crate documentation draws its first example (retired) | The documentation of morphstate shows the drawn diagram of its first example. A test checks that diagram against what the macros give. | `checked-part` | retired | nikessel (medium) |
| [DOC-D004](areas/DOC.md#doc-d004) The diagram option without the feature (retired) | Without the `diagrams` feature, the typestate attribute takes no option, and `diagram` is a compile error that names the feature. | `error-without-feature` | retired |  |
| [DOC-D005](areas/DOC.md#doc-d005) Where the crate's own docs show a diagram (retired) | The README, which `crates.io` shows as the page of morphstate, and the start of the crate documentation both draw the diagram of the first example. Tests check both against what the macros give. | `readme-and-start` | retired |  |

## [MACRO](areas/MACRO.md) How the macros read code and meet

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [MACRO-D001](areas/MACRO.md#macro-d001) How an impl reads its struct | The typestate attribute binds a hidden macro under the name of the struct, and the transitions attribute calls it to read the struct. | `namespace` | active | nikessel (medium) |
| [MACRO-D002](areas/MACRO.md#macro-d002) Types the macros see only as tokens | The macros recognise `PhantomData`, `Result`, `Option` and states by their tokens, and the generated code names each by an absolute path. | `absolute-paths` | active | nikessel (high/likely) |
| [MACRO-D003](areas/MACRO.md#macro-d003) What holds the rule that the macros read only their input | The macros read nothing but their input, which Clippy holds through its `disallowed_methods` lint, with a `dylint` lint only where Clippy cannot. | `clippy` | active |  |

## [TRANS](areas/TRANS.md) Transitions

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [TRANS-D001](areas/TRANS.md#trans-d001) Syntax of transitions | An impl takes the transitions attribute, and each transition takes `transition(A => B)`, which may also name its state parameter. | `method-attribute` | active | nikessel (high/likely) |
| [TRANS-D002](areas/TRANS.md#trans-d002) How the return type names the new value | The return type of a transition names the new value with the placeholder, and morphstate writes out the full type. | `placeholder` | active | nikessel (high/likely) |
| [TRANS-D003](areas/TRANS.md#trans-d003) How the body of a transition runs | The body of a transition always runs in a closure with its return type written out, an async closure for an async method. | `closure` | active | nikessel (medium) |
| [TRANS-D004](areas/TRANS.md#trans-d004) The kinds of transition | A transition returns the new value, or `Result` or `Option` of it, in the five kinds of the old crate, each also async. | `old-kinds` | active | nikessel (high/likely) |
| [TRANS-D005](areas/TRANS.md#trans-d005) Which receivers a transition takes | A transition takes `self` or `mut self`, and any other receiver is rejected. | `by-value` | active | nikessel (high/very_likely) |
| [TRANS-D006](areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes | morphstate finds the state parameter that a transition changes by matching its old state against the arguments of the type of the impl. | `spelling-with-defaults` | active | nikessel (medium) |

## [TYPE](areas/TYPE.md) The typestate type

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [TYPE-D001](areas/TYPE.md#type-d001) How the state parameters are declared | The typestate attribute names the state parameters, as in `typestate(S, P)`, and every other generic parameter passes through unchanged. | `named-in-attribute` | active | nikessel (high/likely) |
| [TYPE-D002](areas/TYPE.md#type-d002) Where the data of a state lives | The data of a state lives in the one field whose type is exactly its state parameter, and code reads it through that field. | `exact-field` | active | nikessel (high/likely) |
| [TYPE-D003](areas/TYPE.md#type-d003) Which fields may name a state parameter | Each field is a data field, a marker field or a plain field, and any other field that names a state parameter is rejected. | `three-roles` | active | nikessel (medium) |
| [TYPE-D004](areas/TYPE.md#type-d004) Whether the set of states can be closed | A state list generates a sealed trait that each listed state implements, and the macro adds the bound of that trait to the state parameter. | `seal-and-bound` | active | nikessel (medium) |
| [TYPE-D005](areas/TYPE.md#type-d005) How the first value is made | morphstate generates no constructor and has no start state, so the author builds the first value and controls who may build it. | `author-builds` | active | nikessel (high/likely) |
| [TYPE-D006](areas/TYPE.md#type-d006) What a state may be | A state may be any type the author writes, and morphstate generates no state types. | `any-type` | active | nikessel (high/likely) |
| [TYPE-D007](areas/TYPE.md#type-d007) Which struct shapes are accepted | The typestate attribute accepts structs with named fields and tuple structs, and it rejects other items. | `named-and-tuple` | active | nikessel (high/very_likely) |
| [TYPE-D008](areas/TYPE.md#type-d008) An enum over all states of a value | The first release of morphstate generates no enum that holds a value in any of its states. | `none-yet` | active | nikessel (low) |
| [TYPE-D009](areas/TYPE.md#type-d009) Methods per combination of states | The first release of morphstate generates no methods that dispatch on the combination of states. | `plain-impls` | active | nikessel (low) |
