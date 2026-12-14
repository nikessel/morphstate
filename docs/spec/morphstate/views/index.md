# morphstate: index

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

## Needs attention

### Decisions taken for the owner, least sure first

| decision | for | grade | why |
|---|---|---|---|
| [TYPE-D008](areas/TYPE.md#type-d008) An enum over all states of a value | nikessel | low, review when event `first-release` fires | nikessel built the erased enum in the old crate, so leaving it out may not be what they want. |
| [TYPE-D009](areas/TYPE.md#type-d009) Methods per combination of states | nikessel | low, review when event `first-release` fires | nikessel built this in the old crate, so leaving it out may not be what they want. |
| [MACRO-D001](areas/MACRO.md#macro-d001) How an impl reads its struct | nikessel | medium, review when event `first-release` fires | The mechanism is new to nikessel, it takes a name in the macro namespace, and it needs the dependency to keep its name. |
| [TRANS-D003](areas/TRANS.md#trans-d003) How the body of a transition runs | nikessel | medium, review when event `first-release` fires | It changes what a body means from the old crate, and nikessel may prefer bodies that return the whole value. |
| [TRANS-D006](areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes | nikessel | medium, review when event `first-release` fires | Reading defaults is new, and spelling as the rule may surprise an author who writes the same state two ways. |
| [TYPE-D003](areas/TYPE.md#type-d003) Which fields may name a state parameter | nikessel | medium, review when event `first-release` fires | It keeps the old rule, but point 1 of what went wrong may show that nikessel wanted wrapped fields. |
| [TYPE-D004](areas/TYPE.md#type-d004) Whether the set of states can be closed | nikessel | medium, review when event `first-release` fires | Adding the bound changes how a list behaves from the old crate, and nikessel may have left it out on purpose. |
| [CRATE-D001](areas/CRATE.md#crate-d001) How the crate is split | nikessel | high/likely, review when event `first-release` fires | The old crate was one proc-macro crate too, and nothing in the needs asks for items at run time. |
| [CRATE-D002](areas/CRATE.md#crate-d002) The major version of syn | nikessel | high/likely, review when event `first-release` fires | It follows the ecosystem, and syn is not visible to users. |
| [CRATE-D003](areas/CRATE.md#crate-d003) The oldest Rust release and the editions supported | nikessel | high/likely, review when event `first-release` fires | nikessel targets current Rust, and nothing in the needs asks for older compilers. |
| [CRATE-D004](areas/CRATE.md#crate-d004) How the crate is verified | nikessel | high/likely, review when event `first-release` fires | It carries out what nikessel said about compile-fail tests in session 1, and adds layers they did not ask against. |
| [DEV-D005](areas/DEV.md#dev-d005) What a test must do to count as a check | nikessel | high/likely, review when event `first-release` fires | nikessel agreed both lints in the list, but the branch rule cost three test rewrites they have not seen. |
| [DEV-D006](areas/DEV.md#dev-d006) Where the rules on generated code are checked | nikessel | high/likely, review when event `first-release` fires | nikessel agreed both lints in the list, and the tests they had before stay. |
| [DEV-D008](areas/DEV.md#dev-d008) How the code checks its input | nikessel | high/likely, review when event `first-release` fires | The lint list records the practice as a decision, and the code already follows it; leaving out the three lints is my own reading. |
| [DIAG-D001](areas/DIAG.md#diag-d001) How the macros report a mistake in their input | nikessel | high/likely, review when event `first-release` fires | It carries out NEED-008 in the way most Rust macros aim for. |
| [MACRO-D002](areas/MACRO.md#macro-d002) Types the macros see only as tokens | nikessel | high/likely, review when event `first-release` fires | It keeps the convenience nikessel had and closes the gap the session-2 briefing listed. |
| [TRANS-D001](areas/TRANS.md#trans-d001) Syntax of transitions | nikessel | high/likely, review when event `first-release` fires | It keeps nikessel's old syntax, and the optional name only adds a case the old crate could not express. |
| [TRANS-D002](areas/TRANS.md#trans-d002) How the return type names the new value | nikessel | high/likely, review when event `first-release` fires | It keeps nikessel's old syntax. |
| [TRANS-D004](areas/TRANS.md#trans-d004) The kinds of transition | nikessel | high/likely, review when event `first-release` fires | They are nikessel's own kinds from the old crate. |
| [TYPE-D001](areas/TYPE.md#type-d001) How the state parameters are declared | nikessel | high/likely, review when event `first-release` fires | It keeps nikessel's own design from the old crate, which the session-2 briefing found no fault with. |
| [TYPE-D002](areas/TYPE.md#type-d002) Where the data of a state lives | nikessel | high/likely, review when event `first-release` fires | It keeps nikessel's old design, and session 1 stressed that states hold their data. |
| [TYPE-D005](areas/TYPE.md#type-d005) How the first value is made | nikessel | high/likely, review when event `first-release` fires | It keeps nikessel's old design, and WONT-001 already says no builders. |
| [TYPE-D006](areas/TYPE.md#type-d006) What a state may be | nikessel | high/likely, review when event `first-release` fires | Session 1 said states hold their data, and the old crate already took any type. |
| [DEV-D001](areas/DEV.md#dev-d001) How the code turns a lint off at one place | nikessel | high/very_likely, review when event `first-release` fires | It is nikessel's own instruction for the shared lints, applied as written. |
| [DEV-D002](areas/DEV.md#dev-d002) What the code does with an error it does not pass on | nikessel | high/very_likely, review when event `first-release` fires | nikessel agreed the lint list that holds it, and the code had one fallback to fix. |
| [DEV-D003](areas/DEV.md#dev-d003) The type of an error in the code | nikessel | high/very_likely, review when event `first-release` fires | The code already used `syn::Error` everywhere, and nikessel agreed the lint list that holds it. |
| [DEV-D004](areas/DEV.md#dev-d004) How the code converts numbers | nikessel | high/very_likely, review when event `first-release` fires | nikessel agreed the lint list that holds it, and the code had no such cast. |
| [DEV-D007](areas/DEV.md#dev-d007) The span of errors and of names the macros make up | nikessel | high/very_likely, review when event `first-release` fires | It is what DIAG-R001 already asks, and nikessel agreed the lint list that holds it. |
| [DEV-D009](areas/DEV.md#dev-d009) Where public items are documented | nikessel | high/very_likely, review when event `first-release` fires | It is the stock Clippy baseline nikessel agreed for the three repos. |
| [TRANS-D005](areas/TRANS.md#trans-d005) Which receivers a transition takes | nikessel | high/very_likely, review when event `first-release` fires | Session 1 ruled that a transition moves the value. |
| [TYPE-D007](areas/TYPE.md#type-d007) Which struct shapes are accepted | nikessel | high/very_likely, review when event `first-release` fires | nikessel ruled it in session 1, and only the way to find the field is the agent's. |

### Coming back, earliest first

Each review point and deferral of an item in force. `spottor show ID` says whether it is due today.

| when | what | item |
|---|---|---|
| 2027-01-26 | grade comes back | [EV-001](needs.md#ev-001) The previous morphstate, as read from its code |
| 2027-01-26 | grade comes back | [EV-002](needs.md#ev-002) Session 1: needs and non-goals, as nikessel put them (2026-11-23) |
| 2027-01-26 | grade comes back | [EV-003](needs.md#ev-003) Session 2 briefing: modelling states |
| 2027-11-23 | review deferred: The non-goal is checked again every twelve months. | [WONT-001](needs.md#wont-001) No builders that check fields |
| 2027-11-23 | review deferred: The non-goal is checked again every twelve months. | [WONT-003](needs.md#wont-003) No graph at run time |
| 2027-11-23 | review deferred: The non-goal is checked again every twelve months. | [WONT-004](needs.md#wont-004) No values from stored rows |
| 2027-11-23 | review deferred: The non-goal is checked again every twelve months. | [WONT-005](needs.md#wont-005) No traits generic over moves |
| 2027-11-23 | review deferred: The non-goal is checked again every twelve months. | [WONT-007](needs.md#wont-007) No check of the whole graph |
| 2027-11-23 | review deferred: The non-goal is checked again every twelve months. | [WONT-008](needs.md#wont-008) No state machine at run time |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [CRATE-D001](areas/CRATE.md#crate-d001) How the crate is split |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [CRATE-D002](areas/CRATE.md#crate-d002) The major version of syn |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [CRATE-D003](areas/CRATE.md#crate-d003) The oldest Rust release and the editions supported |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [CRATE-D004](areas/CRATE.md#crate-d004) How the crate is verified |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [DEV-D001](areas/DEV.md#dev-d001) How the code turns a lint off at one place |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [DEV-D002](areas/DEV.md#dev-d002) What the code does with an error it does not pass on |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [DEV-D003](areas/DEV.md#dev-d003) The type of an error in the code |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [DEV-D004](areas/DEV.md#dev-d004) How the code converts numbers |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [DEV-D005](areas/DEV.md#dev-d005) What a test must do to count as a check |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [DEV-D006](areas/DEV.md#dev-d006) Where the rules on generated code are checked |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [DEV-D007](areas/DEV.md#dev-d007) The span of errors and of names the macros make up |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [DEV-D008](areas/DEV.md#dev-d008) How the code checks its input |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [DEV-D009](areas/DEV.md#dev-d009) Where public items are documented |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [DIAG-D001](areas/DIAG.md#diag-d001) How the macros report a mistake in their input |
| when event `first-release` fires | grade comes back | [EV-004](needs.md#ev-004) Facts checked on 2026-11-26: syn 3, docs.rs scripts, Rust features |
| when event `first-release` fires | grade comes back | [EV-005](needs.md#ev-005) Spike: closures, async bodies and unsafe code through a real proc macro |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [MACRO-D001](areas/MACRO.md#macro-d001) How an impl reads its struct |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [MACRO-D002](areas/MACRO.md#macro-d002) Types the macros see only as tokens |
| when event `first-release` fires | grade comes back | [MACRO-E001](areas/MACRO.md#macro-e001) Spike: linking an impl to its struct through the macro namespace |
| when event `first-release` fires | link to [GROUP-001](needs.md#group-001) nikessel comes back | [NEED-001](needs.md#need-001) Methods only in valid states |
| when event `first-release` fires | link to [GROUP-002](needs.md#group-002) Rust developers who want a typestate API comes back | [NEED-001](needs.md#need-001) Methods only in valid states |
| when event `first-release` fires | link to [GROUP-001](needs.md#group-001) nikessel comes back | [NEED-002](needs.md#need-002) Data held by its state |
| when event `first-release` fires | link to [GROUP-002](needs.md#group-002) Rust developers who want a typestate API comes back | [NEED-002](needs.md#need-002) Data held by its state |
| when event `first-release` fires | link to [GROUP-001](needs.md#group-001) nikessel comes back | [NEED-003](needs.md#need-003) No code to move fields |
| when event `first-release` fires | link to [GROUP-002](needs.md#group-002) Rust developers who want a typestate API comes back | [NEED-003](needs.md#need-003) No code to move fields |
| when event `first-release` fires | link to [GROUP-001](needs.md#group-001) nikessel comes back | [NEED-004](needs.md#need-004) Several independent states |
| when event `first-release` fires | link to [GROUP-002](needs.md#group-002) Rust developers who want a typestate API comes back | [NEED-004](needs.md#need-004) Several independent states |
| when event `first-release` fires | link to [GROUP-001](needs.md#group-001) nikessel comes back | [NEED-006](needs.md#need-006) No standard library needed |
| when event `first-release` fires | link to [GROUP-002](needs.md#group-002) Rust developers who want a typestate API comes back | [NEED-006](needs.md#need-006) No standard library needed |
| when event `first-release` fires | link to [GROUP-001](needs.md#group-001) nikessel comes back | [NEED-007](needs.md#need-007) No unsafe code in the library |
| when event `first-release` fires | link to [GROUP-002](needs.md#group-002) Rust developers who want a typestate API comes back | [NEED-007](needs.md#need-007) No unsafe code in the library |
| when event `first-release` fires | link to [GROUP-001](needs.md#group-001) nikessel comes back | [NEED-008](needs.md#need-008) Errors that say what is wrong |
| when event `first-release` fires | link to [GROUP-002](needs.md#group-002) Rust developers who want a typestate API comes back | [NEED-008](needs.md#need-008) Errors that say what is wrong |
| when event `first-release` fires | link to [GROUP-001](needs.md#group-001) nikessel comes back | [NEED-009](needs.md#need-009) Wrong code does not compile |
| when event `first-release` fires | link to [GROUP-002](needs.md#group-002) Rust developers who want a typestate API comes back | [NEED-009](needs.md#need-009) Wrong code does not compile |
| when event `first-release` fires | link to [GROUP-001](needs.md#group-001) nikessel comes back | [NEED-010](needs.md#need-010) No unsafe code generated |
| when event `first-release` fires | link to [GROUP-002](needs.md#group-002) Rust developers who want a typestate API comes back | [NEED-010](needs.md#need-010) No unsafe code generated |
| when event `first-release` fires | link to [GROUP-003](needs.md#group-003) developer comes back | [NEED-011](needs.md#need-011) Tests that can fail |
| when event `first-release` fires | link to [GROUP-003](needs.md#group-003) developer comes back | [NEED-012](needs.md#need-012) Failures stay visible |
| when event `first-release` fires | link to [GROUP-003](needs.md#group-003) developer comes back | [NEED-013](needs.md#need-013) Exceptions say why |
| when event `first-release` fires | link to [GROUP-003](needs.md#group-003) developer comes back | [NEED-014](needs.md#need-014) Documented where declared |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TRANS-D001](areas/TRANS.md#trans-d001) Syntax of transitions |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TRANS-D002](areas/TRANS.md#trans-d002) How the return type names the new value |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TRANS-D003](areas/TRANS.md#trans-d003) How the body of a transition runs |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TRANS-D004](areas/TRANS.md#trans-d004) The kinds of transition |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TRANS-D005](areas/TRANS.md#trans-d005) Which receivers a transition takes |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TRANS-D006](areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes |
| when event `first-release` fires | grade comes back | [TRANS-E001](areas/TRANS.md#trans-e001) Spike: running a transition body in a closure |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TYPE-D001](areas/TYPE.md#type-d001) How the state parameters are declared |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TYPE-D002](areas/TYPE.md#type-d002) Where the data of a state lives |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TYPE-D003](areas/TYPE.md#type-d003) Which fields may name a state parameter |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TYPE-D004](areas/TYPE.md#type-d004) Whether the set of states can be closed |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TYPE-D005](areas/TYPE.md#type-d005) How the first value is made |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TYPE-D006](areas/TYPE.md#type-d006) What a state may be |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TYPE-D007](areas/TYPE.md#type-d007) Which struct shapes are accepted |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TYPE-D008](areas/TYPE.md#type-d008) An enum over all states of a value |
| when event `first-release` fires | taken on behalf of nikessel: comes back | [TYPE-D009](areas/TYPE.md#type-d009) Methods per combination of states |
| when event `first-release` fires | review deferred: The deferred build landed with the code pull request, which nikessel went over and merged, so the area is next checked when morphstate is published. | area [CRATE](areas/CRATE.md) The crate |
| when event `first-release` fires | review deferred: The deferred build landed with the code pull request, which nikessel went over and merged, so the area is next checked when morphstate is published. | area [DIAG](areas/DIAG.md) Compile errors |
| when event `first-release` fires | review deferred: The deferred build landed with the code pull request, which nikessel went over and merged, and the change to the diagrams goes to nikessel in its own pull request, so the area is next checked when morphstate is published. | area [DOC](areas/DOC.md) Documentation output |
| when event `first-release` fires | review deferred: The deferred build landed with the code pull request, which nikessel went over and merged, so the area is next checked when morphstate is published. | area [MACRO](areas/MACRO.md) How the macros read code and meet |
| when event `first-release` fires | review deferred: The deferred build landed with the code pull request, which nikessel went over and merged, so the area is next checked when morphstate is published. | area [TRANS](areas/TRANS.md) Transitions |
| when event `first-release` fires | review deferred: The deferred build landed with the code pull request, which nikessel went over and merged, so the area is next checked when morphstate is published. | area [TYPE](areas/TYPE.md) The typestate type |

### Open questions

None.

## Counts

| kind | proposed | active | later | retired | total |
|---|---|---|---|---|---|
| need | 0 | 13 | 0 | 1 | 14 |
| non-goal | 0 | 7 | 0 | 0 | 7 |
| group | 1 | 2 | 0 | 0 | 3 |
| dimension | 0 | 1 | 0 | 0 | 1 |
| report | 0 | 7 | 0 | 0 | 7 |
| requirement | 0 | 87 | 0 | 13 | 100 |
| decision | 0 | 32 | 0 | 5 | 37 |
| question | 0 | 0 | 0 | 0 | 0 |
| assumption | 0 | 0 | 0 | 1 | 1 |
| spike | 0 | 0 | 0 | 2 | 2 |
| check-in | 0 | 0 | 0 | 0 | 0 |
| term | | | | | 78 |

## Areas

- [CRATE](areas/CRATE.md) The crate: How morphstate is built and shipped: its crates, its dependencies, the Rust versions and platforms it supports, and how its behaviour is checked. (requirements: 4, decisions: 4)
- [DEV](areas/DEV.md) Development practices: How morphstate's own source is written and checked: the practices its developer follows, and the lints that hold each rule of them. What the macros do for an author belongs to the other areas; DEV holds only the rules for the code that does it. (requirements: 25, decisions: 9)
- [DIAG](areas/DIAG.md) Compile errors: Which mistakes are reported, by the macros or by the Rust compiler, where each report points and what it says. (requirements: 7, decisions: 1)
- [DOC](areas/DOC.md) Documentation output: What the macros add to the documentation of an author's crate. It holds no active item since the state diagrams were removed on 2026-12-14. (requirements: 0, decisions: 0)
- [MACRO](areas/MACRO.md) How the macros read code and meet: How the macros read the code they are given, and how the macro on an impl learns the struct it belongs to; not what the generated methods do. (requirements: 5, decisions: 3)
- [TRANS](areas/TRANS.md) Transitions: The methods that change the state of a value: how an author declares them, what their bodies mean, and what each kind returns. (requirements: 32, decisions: 6)
- [TYPE](areas/TYPE.md) The typestate type: What the typestate attribute accepts on a struct and generates for it: state parameters, fields, state lists and the shapes of the struct; not the transitions. (requirements: 14, decisions: 9)

## Views

- [Needs, groups, non-goals and dimensions](needs.md)
- [Decisions](decisions.md)
- [Dictionary](dictionary.md)
- [Trace table](trace.md)
- [Check-ins](check-ins.md)
- [Releases](releases.md)
