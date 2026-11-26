# morphstate: dictionary

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

## Spec terms

| term | kind | definition | status |
|---|---|---|---|
| <a id="term-Rust"></a>`Rust` | proper noun | The language that the library is written in and that its macros generate. | approved |
| <a id="term-accepted-input"></a>`accepted input` | noun | Code given to a macro that the macro accepts and generates code from. | approved |
| <a id="term-author"></a>`author` | noun (plural authors) | A person who writes Rust code that uses the macros of morphstate. | approved |
| <a id="term-bon"></a>`bon` | proper noun | A Rust crate that another spec item names, to say what it covers. | approved |
| <a id="term-builder"></a>`builder` | noun (plural builders) | A type whose methods set the fields of a value one by one before the value is made. | approved |
| <a id="term-clone"></a>`clone` | verb (clones, cloned, cloned, cloning) | To make a second value from a value by a call to its clone method, so both can be used. | approved |
| <a id="term-code"></a>`code` | noun | Rust source text: what an author writes, and what the macros generate from it. | approved |
| <a id="term-compile-error"></a>`compile error` | noun (plural compile errors) | An error the Rust compiler reports at build time, which stops the build. | approved |
| <a id="term-copy"></a>`copy` | verb (copies, copied, copied, copying) | To make a second value with the same bits as a value whose type implements Copy, so both can be used. | approved |
| <a id="term-core"></a>`core` | proper noun | The part of the standard library that needs no operating system and no heap. | approved |
| <a id="term-enum"></a>`enum` | noun (plural enums) | A Rust type whose value is one of several variants. | approved |
| <a id="term-event"></a>`event` | noun (plural events) | An input at run time that a state machine reacts to. | approved |
| <a id="term-graph"></a>`graph` | noun (plural graphs) | The states of a type with the changes from one state to another, seen as points and lines. | approved |
| <a id="term-library"></a>`library` | noun (plural libraries) | The library this spec is about: the macros it exports and the code they generate in the crate of an author. | approved |
| <a id="term-move"></a>`move` | verb (moves, moved, moved, moving) | To pass the ownership of a value to a new owner, after which the old name of the value can not be used. | approved |
| <a id="term-rejected-input"></a>`rejected input` | noun | Code given to a macro that the macro does not accept, which ends in a compile error. | approved |
| <a id="term-rust-fsm"></a>`rust-fsm` | proper noun | A Rust crate that another spec item names, to say what it covers. | approved |
| <a id="term-sm"></a>`sm` | proper noun | A Rust crate that another spec item names, to say what it covers. | approved |
| <a id="term-standard-library"></a>`standard library` | noun (plural standard libraries) | The Rust std crate; a crate without it uses only core. | approved |
| <a id="term-state"></a>`state` | noun (plural states) | One of the types a value of a typestate type can be in, which decides the methods the value has; a state can hold data. | approved |
| <a id="term-state-machine"></a>`state machine` | noun (plural state machines) | The states of a type and the changes from one state to another, as one whole. | approved |
| <a id="term-statum"></a>`statum` | proper noun | A Rust crate that another spec item names, to say what it covers. | approved |
| <a id="term-std"></a>`std` | proper noun | The standard library of Rust. | approved |
| <a id="term-struct"></a>`struct` | noun (plural structs) | A Rust type with named fields. | approved |
| <a id="term-trait"></a>`trait` | noun (plural traits) | A Rust set of methods that types implement. | approved |
| <a id="term-tuple-struct"></a>`tuple struct` | noun (plural tuple structs) | A Rust struct whose fields are known by their position, not by name. | approved |
| <a id="term-typed-builder"></a>`typed-builder` | proper noun | A Rust crate that another spec item names, to say what it covers. | approved |
| <a id="term-typestate"></a>`typestate` | adjective | Said of a type whose state is a generic type, so the compiler knows the state of each value and allows only the methods of that state. | approved |
| <a id="term-unsafe-code"></a>`unsafe code` | noun | Rust code inside an unsafe block or item, which the compiler does not check for memory safety. | approved |
