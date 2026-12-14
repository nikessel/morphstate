# morphstate: check-ins

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

What the owner understood of the items each check-in covers, at their revisions then. A covered item that changed since is marked stale.

## Coverage

Check-ins are off.

## Check-ins

### <a id="chk-001"></a>CHK-001 Review of release 0.1.0

- **Release:** 0.1.0; 0 of 119 items answered
- **Status:** proposed since 2026-12-14
- **Last seen by the owner:** never
- **Last write:** 2026-12-14 created at autonomous by claude (claude-opus-5-5) for nikessel
- **Covers:** [CRATE-R001](areas/CRATE.md#crate-r001) Generated code needs only core: not answered yet
- **Covers:** [CRATE-R002](areas/CRATE.md#crate-r002) No unsafe code in the crate: not answered yet
- **Covers:** [CRATE-R003](areas/CRATE.md#crate-r003) No unsafe code generated: not answered yet
- **Covers:** [CRATE-R004](areas/CRATE.md#crate-r004) Editions 2021 and 2024: not answered yet
- **Covers:** [DEV-R001](areas/DEV.md#dev-r001) Lints are turned off only with expect: not answered yet
- **Covers:** [DEV-R002](areas/DEV.md#dev-r002) Each exception has a reason: not answered yet
- **Covers:** [DEV-R003](areas/DEV.md#dev-r003) A reason says something: not answered yet
- **Covers:** [DEV-R004](areas/DEV.md#dev-r004) An ignored test says why: not answered yet
- **Covers:** [DEV-R005](areas/DEV.md#dev-r005) No error turned into a fallback: not answered yet
- **Covers:** [DEV-R006](areas/DEV.md#dev-r006) No must_use value dropped: not answered yet
- **Covers:** [DEV-R007](areas/DEV.md#dev-r007) No error that is only text: not answered yet
- **Covers:** [DEV-R008](areas/DEV.md#dev-r008) No cast that can lose part of a number: not answered yet
- **Covers:** [DEV-R009](areas/DEV.md#dev-r009) Each test asserts: not answered yet
- **Covers:** [DEV-R010](areas/DEV.md#dev-r010) A test takes one path: not answered yet
- **Covers:** [DEV-R011](areas/DEV.md#dev-r011) No unsafe token written in a quote: not answered yet
- **Covers:** [DEV-R012](areas/DEV.md#dev-r012) Standard library paths in a quote start at ::core: not answered yet
- **Covers:** [DEV-R013](areas/DEV.md#dev-r013) No bare prelude name in a quote: not answered yet
- **Covers:** [DEV-R014](areas/DEV.md#dev-r014) No error at the call site: not answered yet
- **Covers:** [DEV-R015](areas/DEV.md#dev-r015) Names the macros make up are mixed-site: not answered yet
- **Covers:** [DEV-R016](areas/DEV.md#dev-r016) Each public item has a doc comment: not answered yet
- **Covers:** [DEV-R017](areas/DEV.md#dev-r017) A public function says when it fails: not answered yet
- **Covers:** [DEV-R018](areas/DEV.md#dev-r018) A public function says when it panics: not answered yet
- **Covers:** [DEV-R019](areas/DEV.md#dev-r019) No public field in a newtype: not answered yet
- **Covers:** [DEV-R020](areas/DEV.md#dev-r020) Deserializing goes through the constructor: not answered yet
- **Covers:** [DEV-R021](areas/DEV.md#dev-r021) No empty input refused at run time: not answered yet
- **Covers:** [DEV-R022](areas/DEV.md#dev-r022) No branch on an error message: not answered yet
- **Covers:** [DEV-R023](areas/DEV.md#dev-r023) Tests neither sleep nor read the clock: not answered yet
- **Covers:** [DEV-R024](areas/DEV.md#dev-r024) Restricted paths stay in their modules: not answered yet
- **Covers:** [DEV-R025](areas/DEV.md#dev-r025) No hash order in written output: not answered yet
- **Covers:** [DIAG-R001](areas/DIAG.md#diag-r001) Errors point at the wrong tokens: not answered yet
- **Covers:** [DIAG-R002](areas/DIAG.md#diag-r002) Every mistake in one build: not answered yet
- **Covers:** [DIAG-R003](areas/DIAG.md#diag-r003) No panic: not answered yet
- **Covers:** [DIAG-R004](areas/DIAG.md#diag-r004) Calls in a wrong state do not compile: not answered yet
- **Covers:** [DIAG-R005](areas/DIAG.md#diag-r005) The error for an unlisted state names the list: not answered yet
- **Covers:** [DIAG-R006](areas/DIAG.md#diag-r006) The error for an unlisted state names the trait: not answered yet
- **Covers:** [DIAG-R007](areas/DIAG.md#diag-r007) The macros print nothing: not answered yet
- **Covers:** [MACRO-R001](areas/MACRO.md#macro-r001) An impl may be in any module: not answered yet
- **Covers:** [MACRO-R002](areas/MACRO.md#macro-r002) Generated code names items by absolute path: not answered yet
- **Covers:** [MACRO-R003](areas/MACRO.md#macro-r003) Macros read only their input: not answered yet
- **Covers:** [MACRO-R004](areas/MACRO.md#macro-r004) Macros keep no state: not answered yet
- **Covers:** [MACRO-R005](areas/MACRO.md#macro-r005) The documentation names the dependency: not answered yet
- **Covers:** [TRANS-R001](areas/TRANS.md#trans-r001) A transition returns the value in the new state: not answered yet
- **Covers:** [TRANS-R002](areas/TRANS.md#trans-r002) Plain fields move unchanged: not answered yet
- **Covers:** [TRANS-R003](areas/TRANS.md#trans-r003) The new data goes into the data field: not answered yet
- **Covers:** [TRANS-R004](areas/TRANS.md#trans-r004) Marker fields are made anew: not answered yet
- **Covers:** [TRANS-R005](areas/TRANS.md#trans-r005) Unnamed state parameters keep their state: not answered yet
- **Covers:** [TRANS-R006](areas/TRANS.md#trans-r006) The body runs as a closure: not answered yet
- **Covers:** [TRANS-R007](areas/TRANS.md#trans-r007) The return type of the body closure: not answered yet
- **Covers:** [TRANS-R008](areas/TRANS.md#trans-r008) The body of a recoverable transition returns the error alone: not answered yet
- **Covers:** [TRANS-R009](areas/TRANS.md#trans-r009) The body of a transition with an error state returns its data: not answered yet
- **Covers:** [TRANS-R010](areas/TRANS.md#trans-r010) An async body runs as an async closure: not answered yet
- **Covers:** [TRANS-R011](areas/TRANS.md#trans-r011) The body may move the old data: not answered yet
- **Covers:** [TRANS-R012](areas/TRANS.md#trans-r012) A failed Result transition returns the error alone: not answered yet
- **Covers:** [TRANS-R013](areas/TRANS.md#trans-r013) A failed transition can hand back the old value: not answered yet
- **Covers:** [TRANS-R014](areas/TRANS.md#trans-r014) A failed transition can go to its error state: not answered yet
- **Covers:** [TRANS-R015](areas/TRANS.md#trans-r015) A failed Option transition returns None alone: not answered yet
- **Covers:** [TRANS-R016](areas/TRANS.md#trans-r016) Async transitions: not answered yet
- **Covers:** [TRANS-R017](areas/TRANS.md#trans-r017) Several state parameters change from one tuple: not answered yet
- **Covers:** [TRANS-R018](areas/TRANS.md#trans-r018) A transition takes self by value: not answered yet
- **Covers:** [TRANS-R019](areas/TRANS.md#trans-r019) Transitions from a default state: not answered yet
- **Covers:** [TRANS-R020](areas/TRANS.md#trans-r020) Transitions from any state: not answered yet
- **Covers:** [TRANS-R021](areas/TRANS.md#trans-r021) Transitions are must_use: not answered yet
- **Covers:** [TRANS-R022](areas/TRANS.md#trans-r022) A transition attribute outside a transitions impl is rejected: not answered yet
- **Covers:** [TRANS-R023](areas/TRANS.md#trans-r023) Other methods stay unchanged: not answered yet
- **Covers:** [TRANS-R024](areas/TRANS.md#trans-r024) An old state the impl does not have is rejected: not answered yet
- **Covers:** [TRANS-R025](areas/TRANS.md#trans-r025) A transition may name its state parameter: not answered yet
- **Covers:** [TRANS-R026](areas/TRANS.md#trans-r026) An old state that matches several arguments is rejected: not answered yet
- **Covers:** [TRANS-R027](areas/TRANS.md#trans-r027) A return type of no allowed form is rejected: not answered yet
- **Covers:** [TRANS-R028](areas/TRANS.md#trans-r028) A named state parameter must have the old state: not answered yet
- **Covers:** [TRANS-R029](areas/TRANS.md#trans-r029) One change for each state parameter: not answered yet
- **Covers:** [TRANS-R030](areas/TRANS.md#trans-r030) A trait impl is rejected: not answered yet
- **Covers:** [TRANS-R031](areas/TRANS.md#trans-r031) A spelled default is checked: not answered yet
- **Covers:** [TRANS-R032](areas/TRANS.md#trans-r032) An error state goes with one change: not answered yet
- **Covers:** [TYPE-R001](areas/TYPE.md#type-r001) The attribute names the state parameters: not answered yet
- **Covers:** [TYPE-R002](areas/TYPE.md#type-r002) Other generic parameters pass through: not answered yet
- **Covers:** [TYPE-R003](areas/TYPE.md#type-r003) The data field of a state parameter: not answered yet
- **Covers:** [TYPE-R004](areas/TYPE.md#type-r004) Two data fields for one state parameter are rejected: not answered yet
- **Covers:** [TYPE-R005](areas/TYPE.md#type-r005) Other uses of a state parameter in a field are rejected: not answered yet
- **Covers:** [TYPE-R006](areas/TYPE.md#type-r006) A state list generates a trait: not answered yet
- **Covers:** [TYPE-R007](areas/TYPE.md#type-r007) The trait of a state list is sealed: not answered yet
- **Covers:** [TYPE-R008](areas/TYPE.md#type-r008) The struct is bounded by the trait of its state list: not answered yet
- **Covers:** [TYPE-R009](areas/TYPE.md#type-r009) The trait of a state list has the visibility of the struct: not answered yet
- **Covers:** [TYPE-R010](areas/TYPE.md#type-r010) Tuple structs: not answered yet
- **Covers:** [TYPE-R011](areas/TYPE.md#type-r011) Other items are rejected: not answered yet
- **Covers:** [TYPE-R012](areas/TYPE.md#type-r012) Any type is a state: not answered yet
- **Covers:** [TYPE-R013](areas/TYPE.md#type-r013) A name that is not a type parameter is rejected: not answered yet
- **Covers:** [TYPE-R014](areas/TYPE.md#type-r014) Several typestate types in one module: not answered yet
- **Covers:** [CRATE-D001](areas/CRATE.md#crate-d001) How the crate is split: not answered yet
- **Covers:** [CRATE-D002](areas/CRATE.md#crate-d002) The major version of syn: not answered yet
- **Covers:** [CRATE-D003](areas/CRATE.md#crate-d003) The oldest Rust release and the editions supported: not answered yet
- **Covers:** [CRATE-D004](areas/CRATE.md#crate-d004) How the crate is verified: not answered yet
- **Covers:** [DEV-D001](areas/DEV.md#dev-d001) How the code turns a lint off at one place: not answered yet
- **Covers:** [DEV-D002](areas/DEV.md#dev-d002) What the code does with an error it does not pass on: not answered yet
- **Covers:** [DEV-D003](areas/DEV.md#dev-d003) The type of an error in the code: not answered yet
- **Covers:** [DEV-D004](areas/DEV.md#dev-d004) How the code converts numbers: not answered yet
- **Covers:** [DEV-D005](areas/DEV.md#dev-d005) What a test must do to count as a check: not answered yet
- **Covers:** [DEV-D006](areas/DEV.md#dev-d006) Where the rules on generated code are checked: not answered yet
- **Covers:** [DEV-D007](areas/DEV.md#dev-d007) The span of errors and of names the macros make up: not answered yet
- **Covers:** [DEV-D008](areas/DEV.md#dev-d008) How the code checks its input: not answered yet
- **Covers:** [DEV-D009](areas/DEV.md#dev-d009) Where public items are documented: not answered yet
- **Covers:** [DIAG-D001](areas/DIAG.md#diag-d001) How the macros report a mistake in their input: not answered yet
- **Covers:** [MACRO-D001](areas/MACRO.md#macro-d001) How an impl reads its struct: not answered yet
- **Covers:** [MACRO-D002](areas/MACRO.md#macro-d002) Types the macros see only as tokens: not answered yet
- **Covers:** [MACRO-D003](areas/MACRO.md#macro-d003) What holds the rule that the macros read only their input: not answered yet
- **Covers:** [TRANS-D001](areas/TRANS.md#trans-d001) Syntax of transitions: not answered yet
- **Covers:** [TRANS-D002](areas/TRANS.md#trans-d002) How the return type names the new value: not answered yet
- **Covers:** [TRANS-D003](areas/TRANS.md#trans-d003) How the body of a transition runs: not answered yet
- **Covers:** [TRANS-D004](areas/TRANS.md#trans-d004) The kinds of transition: not answered yet
- **Covers:** [TRANS-D005](areas/TRANS.md#trans-d005) Which receivers a transition takes: not answered yet
- **Covers:** [TRANS-D006](areas/TRANS.md#trans-d006) How a transition finds the state parameter it changes: not answered yet
- **Covers:** [TYPE-D001](areas/TYPE.md#type-d001) How the state parameters are declared: not answered yet
- **Covers:** [TYPE-D002](areas/TYPE.md#type-d002) Where the data of a state lives: not answered yet
- **Covers:** [TYPE-D003](areas/TYPE.md#type-d003) Which fields may name a state parameter: not answered yet
- **Covers:** [TYPE-D004](areas/TYPE.md#type-d004) Whether the set of states can be closed: not answered yet
- **Covers:** [TYPE-D005](areas/TYPE.md#type-d005) How the first value is made: not answered yet
- **Covers:** [TYPE-D006](areas/TYPE.md#type-d006) What a state may be: not answered yet
- **Covers:** [TYPE-D007](areas/TYPE.md#type-d007) Which struct shapes are accepted: not answered yet
- **Covers:** [TYPE-D008](areas/TYPE.md#type-d008) An enum over all states of a value: not answered yet
- **Covers:** [TYPE-D009](areas/TYPE.md#type-d009) Methods per combination of states: not answered yet
