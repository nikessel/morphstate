# morphstate: dictionary

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

## Spec terms

| term | kind | definition | status |
|---|---|---|---|
| <a id="term-Clippy"></a>`Clippy` | proper noun | The tool of Rust that checks code for common mistakes and warns of them. | approved |
| <a id="term-Mermaid"></a>`Mermaid` | proper noun | A library of the web that draws diagrams on a page of documentation from text. | approved |
| <a id="term-None"></a>`None` | proper noun | The value of Option that holds no value. | approved |
| <a id="term-Option"></a>`Option` | proper noun | The enum of core whose value is either Some with a value or None. | approved |
| <a id="term-PhantomData"></a>`PhantomData` | proper noun | The type of core that a struct holds to name a type parameter that no other field names; it holds no data. | approved |
| <a id="term-Result"></a>`Result` | proper noun | The enum of core whose value is either a value or an error. | approved |
| <a id="term-Rust"></a>`Rust` | proper noun | The language that the library is written in and that its macros generate. | approved |
| <a id="term-Self"></a>`Self` | proper noun | The Rust name, inside an impl, of the type that the impl is for. | approved |
| <a id="term-absolute-path"></a>`absolute path` | noun (plural absolute paths) | A path that starts at the root of a crate, so that no name in the code around it can change what it names. | approved |
| <a id="term-accepted-input"></a>`accepted input` | noun | Code given to a macro that the macro accepts and generates code from. | approved |
| <a id="term-argument"></a>`argument` | noun (plural arguments) | The type or value that a use of a generic item gives for one of its generic parameters. | approved |
| <a id="term-async"></a>`async` | adjective | Said of a Rust function that returns a future, which runs its body when the caller awaits it. | approved |
| <a id="term-attribute"></a>`attribute` | noun (plural attributes) | A Rust annotation, written before an item, that can run a macro on the item. | approved |
| <a id="term-author"></a>`author` | noun (plural authors) | A person who writes Rust code that uses the macros of morphstate. | approved |
| <a id="term-body"></a>`body` | noun (plural bodies) | The block of code of a function or a method. | approved |
| <a id="term-bon"></a>`bon` | proper noun | A Rust crate that another spec item names, to say what it covers. | approved |
| <a id="term-bound"></a>`bound` | noun (plural bounds) | A trait that a type parameter must implement, written after the type parameter. | approved |
| <a id="term-builder"></a>`builder` | noun (plural builders) | A type whose methods set the fields of a value one by one before the value is made. | approved |
| <a id="term-clone"></a>`clone` | verb (clones, cloned, cloned, cloning) | To make a second value from a value by a call to its clone method, so both can be used. | approved |
| <a id="term-closure"></a>`closure` | noun (plural closures) | A Rust function without a name, written inside other code, that can use the names around it. | approved |
| <a id="term-code"></a>`code` | noun | Rust source text: what an author writes, and what the macros generate from it. | approved |
| <a id="term-compile-error"></a>`compile error` | noun (plural compile errors) | An error the Rust compiler reports at build time, which stops the build. | approved |
| <a id="term-compiler"></a>`compiler` | noun (plural compilers) | The program that builds a Rust crate and runs its macros. | approved |
| <a id="term-const-parameter"></a>`const parameter` | noun (plural const parameters) | A generic parameter that stands for a constant value. | approved |
| <a id="term-copy"></a>`copy` | verb (copies, copied, copied, copying) | To make a second value with the same bits as a value whose type implements Copy, so both can be used. | approved |
| <a id="term-core"></a>`core` | proper noun | The part of the standard library that needs no operating system and no heap. | approved |
| <a id="term-data-field"></a>`data field` | noun (plural data fields) | The field of a typestate type whose type is one of its state parameters, which holds the data of that state. | approved |
| <a id="term-default"></a>`default` | noun (plural defaults) | The type that a type parameter takes where a use of the item leaves its argument out. | approved |
| <a id="term-edition"></a>`edition` | noun (plural editions) | A version of the Rust language that a crate chooses, such as 2021 or 2024. | approved |
| <a id="term-enum"></a>`enum` | noun (plural enums) | A Rust type whose value is one of several variants. | approved |
| <a id="term-error-state"></a>`error state` | noun (plural error states) | A state that a failed transition puts the value in, with the error as the data of that state. | approved |
| <a id="term-event"></a>`event` | noun (plural events) | An input at run time that a state machine reacts to. | approved |
| <a id="term-generic-parameter"></a>`generic parameter` | noun (plural generic parameters) | A name, written in angle brackets after the name of a Rust item, that each use of the item fills in. | approved |
| <a id="term-graph"></a>`graph` | noun (plural graphs) | The states of a type with the changes from one state to another, seen as points and lines. | approved |
| <a id="term-impl"></a>`impl` | noun (plural impls) | A Rust item that gives a type its methods. | approved |
| <a id="term-import"></a>`import` | noun (plural imports) | A Rust use item, which brings the name of an item into a module. | approved |
| <a id="term-library"></a>`library` | noun (plural libraries) | The library this spec is about: the macros it exports and the code they generate in the crate of an author. | approved |
| <a id="term-lifetime"></a>`lifetime` | noun (plural lifetimes) | A generic parameter that stands for how long a borrow lasts. | approved |
| <a id="term-lint"></a>`lint` | noun (plural lints) | A rule that a tool checks in the source of morphstate at build time, failing at each place that breaks it: a rule of the Rust compiler, of Clippy, or of the shared library `dev_lints` that `lints/run.sh` runs. | approved |
| <a id="term-marker-field"></a>`marker field` | noun (plural marker fields) | A field of a typestate type whose type is PhantomData of a type that names a state parameter. | approved |
| <a id="term-module"></a>`module` | noun (plural modules) | A named part of a Rust crate that holds items. | approved |
| <a id="term-move"></a>`move` | verb (moves, moved, moved, moving) | To pass the ownership of a value to a new owner, after which the old name of the value can not be used. | approved |
| <a id="term-must_use"></a>`must_use` | proper noun | The Rust attribute that tells the compiler to warn where code drops the value that a call returns. | approved |
| <a id="term-nikessel"></a>`nikessel` | proper noun | The person who wrote the first morphstate and for whom this spec is written. | approved |
| <a id="term-panic"></a>`panic` | noun (plural panics) | A stop of running Rust code; in a macro, it stops the build with a message that points at no code of the author. | approved |
| <a id="term-path"></a>`path` | noun (plural paths) | A Rust name of an item, with the names of the modules that lead to it. | approved |
| <a id="term-placeholder"></a>`placeholder` | noun (plural placeholders) | The underscore in the return type of a transition, which stands for the value in the new state. | approved |
| <a id="term-rejected-input"></a>`rejected input` | noun | Code given to a macro that the macro does not accept, which ends in a compile error. | approved |
| <a id="term-return-type"></a>`return type` | noun (plural return types) | The type of the value that a function returns. | approved |
| <a id="term-rust-fsm"></a>`rust-fsm` | proper noun | A Rust crate that another spec item names, to say what it covers. | approved |
| <a id="term-script"></a>`script` | noun (plural scripts) | Code that a web browser runs on a page of documentation. | approved |
| <a id="term-self"></a>`self` | noun | The Rust name, inside a method, of the value that the method is called on. | approved |
| <a id="term-sm"></a>`sm` | proper noun | A Rust crate that another spec item names, to say what it covers. | approved |
| <a id="term-standard-library"></a>`standard library` | noun (plural standard libraries) | The Rust std crate; a crate without it uses only core. | approved |
| <a id="term-state"></a>`state` | noun (plural states) | One of the types a value of a typestate type can be in, which decides the methods the value has; a state can hold data. | approved |
| <a id="term-state-list"></a>`state list` | noun (plural state lists) | The list of states that the typestate attribute gives a state parameter, which closes the set of its states. | approved |
| <a id="term-state-machine"></a>`state machine` | noun (plural state machines) | The states of a type and the changes from one state to another, as one whole. | approved |
| <a id="term-state-parameter"></a>`state parameter` | noun (plural state parameters) | A type parameter of a typestate type that the typestate attribute names, whose argument is the state of one independent part of a value. | approved |
| <a id="term-statum"></a>`statum` | proper noun | A Rust crate that another spec item names, to say what it covers. | approved |
| <a id="term-std"></a>`std` | proper noun | The standard library of Rust. | approved |
| <a id="term-struct"></a>`struct` | noun (plural structs) | A Rust type with named fields. | approved |
| <a id="term-token"></a>`token` | noun (plural tokens) | One unit of Rust source text, such as a name, a symbol or a literal, as a macro reads it. | approved |
| <a id="term-trait"></a>`trait` | noun (plural traits) | A Rust set of methods that types implement. | approved |
| <a id="term-transition"></a>`transition` | noun (plural transitions) | A method that takes a value in one state and returns the value in another state, which morphstate generates from a method an author marks. | approved |
| <a id="term-transition-attribute"></a>`transition attribute` | noun (plural transition attributes) | The attribute named transition on a method, which names the old state and the new state of a transition. | approved |
| <a id="term-transitions-attribute"></a>`transitions attribute` | noun (plural transitions attributes) | The attribute named transitions on an impl, whose methods may carry the transition attribute. | approved |
| <a id="term-tuple"></a>`tuple` | noun (plural tuples) | A Rust value that groups values by position, written in parentheses. | approved |
| <a id="term-tuple-struct"></a>`tuple struct` | noun (plural tuple structs) | A Rust struct whose fields are known by their position, not by name. | approved |
| <a id="term-type-parameter"></a>`type parameter` | noun (plural type parameters) | A generic parameter that stands for a type. | approved |
| <a id="term-typed-builder"></a>`typed-builder` | proper noun | A Rust crate that another spec item names, to say what it covers. | approved |
| <a id="term-typestate"></a>`typestate` | adjective | Said of a type whose state is a generic type, so the compiler knows the state of each value and allows only the methods of that state. | approved |
| <a id="term-typestate-attribute"></a>`typestate attribute` | noun (plural typestate attributes) | The attribute named typestate, which an author puts on a struct to make it a typestate type. | approved |
| <a id="term-typestate-type"></a>`typestate type` | noun (plural typestate types) | A struct that the typestate attribute marks, whose state parameters hold its states. | approved |
| <a id="term-unsafe-code"></a>`unsafe code` | noun | Rust code inside an unsafe block or item, which the compiler does not check for memory safety. | approved |
| <a id="term-visibility"></a>`visibility` | noun (plural visibilities) | Which code may name an item, as the pub keyword of the item says. | approved |

## Terms of [DEV](areas/DEV.md) Development practices

| term | kind | definition | status |
|---|---|---|---|
| <a id="term-doc-comment"></a>`doc comment` | noun (plural doc comments) | A comment written as `///` before an item, which `rustdoc` turns into the documentation of that item. | approved |
| <a id="term-span"></a>`span` | noun (plural spans) | The part of the source that a token comes from: a compile error points at it, and the compiler finds what a name means by it. | approved |

## Terms of [DOC](areas/DOC.md) Documentation output

| term | kind | definition | status |
|---|---|---|---|
| <a id="term-feature"></a>`feature` | noun (plural features) | A name that a crate lists in its `Cargo.toml`; a crate that depends on it may ask for it, and then gets what the name adds. | approved |
