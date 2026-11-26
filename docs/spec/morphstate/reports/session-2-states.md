# Session 2 briefing: modelling states

A neutral briefing for the session on how a typestate type and its states are modelled. It says
how the previous morphstate did it, what went wrong there, and what four other crates do. It
ranks nothing and favours no option; the choices are nikessel's. Transitions, the erased enum,
per-combination behaviour and diagrams have their own sessions and appear here only where they
touch the model of states.

## The previous morphstate

Read from the previous implementation at commit `26fdbba` (2026-11-20). The model of states came
in with `7ebee6c` (per-dimension helpers), `fb9ff21` (several dimensions with lifetimes and const
generics) and `c1b9455` (sealed state traits). Prose only; no code is carried over.

### Dimensions

- The author lists the dimensions in the struct attribute: `#[typestate(S, P)]`. Each name must
  be a type parameter of the struct; a name that is not is an error at the name.
- The struct may have other type parameters, lifetimes and const parameters that are not
  dimensions. They pass through every change of state unchanged.
- Each dimension changes on its own. Changing one dimension leaves the state of every other
  dimension as it was.
- A dimension is open by default: any type can be its state, with no trait and no list. The
  author can close it by naming a trait and its states, `S: Stage in [Cart, Placed]` (see
  Sealing).
- The same type may be a state of two dimensions. Transitions then have to say which position
  they change (session 3).

### How a field relates to a dimension

The macro sorts every field of the struct into one of three roles, by the field's type:

- **Payload.** A field whose type is exactly the dimension parameter (`stage: S`) holds the data of
  the current state. A dimension has at most one such field; a second one is an error. On a change
  of that dimension the field gets the new state's value. The data is read through the field, as
  in `order.stage.address`.
- **Phantom.** A `PhantomData<..>` field that mentions one or more dimensions anywhere in its type
  argument. It is rebuilt as a fresh `PhantomData` whenever any dimension it mentions changes. A
  dimension with no payload field uses one of these to mark its state.
- **Plain.** A field that mentions no dimension is moved across unchanged.

Any other mention of a dimension is an error at the field: `Vec<S>`, `Option<S>`, `Box<S>`, a
reference to `S`, or a second payload. The reason given is that such a field could not be rebuilt
for a different state.

A dimension with neither a payload nor a phantom field is left to the Rust compiler, which rejects
an unused type parameter.

### Marker states and data-carrying states

- There is no separate notion of a marker state. A unit struct is a state whose data is empty; a
  struct with fields is a state with data. Both sit in the payload field the same way.
- A dimension marked only by `PhantomData` holds no data in any of its states.
- A state type may be generic itself (`Tagged<u8>` is accepted in a list of states).
- States are whatever types the author writes: unit structs, structs with fields, enums. The
  library generates no state types.

### Bounds

- Bounds the author puts on a dimension parameter, inline or in a `where` clause, carry over to
  the new state of a change: the new state must meet them too.
- A derive on the struct, such as `Debug`, puts its usual bounds on every parameter, so every
  state must then implement that trait. The library adds nothing to this.

### Sealing

- `S: Stage in [Cart, Placed, Shipped]` generates a public trait `Stage`, implemented by exactly
  the listed states. Its supertrait lives in a hidden module, so another crate can not add a state.
- The author must also write the bound `S: Stage` on the struct's parameter for the trait to
  restrict anything; the attribute does not add it.
- Inside the defining crate the seal is weak: a child module can name the hidden module and add a
  state to the set.
- The trait name may not be the struct's name, and two dimensions may not share a trait.
- A state listed twice is an error, found by comparing the types as token strings: `Idle` and
  `crate::Idle` count as two states.
- A list of states is required for the erased enum (session 5) and for per-combination behaviour
  (session 6).

### Defaults and the first value

- A default on a dimension parameter (`S = Cart`) is plain Rust. The library neither requires nor
  reads it, and the struct macro generates nothing for it.
- The transition macro can not see the default, since attribute macros share no state. An impl
  block on `Order` with the default left out is an error that asks the author to write the state
  out.
- The library generates no constructor and has no notion of a start state. The first value is
  built with a struct literal, or with a constructor the author writes. Code that can see the
  fields can build a value in any state, without passing through a transition.

### Lifetimes and const generics

- Lifetimes and const parameters on the struct are kept through every change of state.
- The hidden helpers that rebuild the struct are chosen by the position of the dimension among the
  type and const parameters, with lifetimes skipped. A const parameter before a dimension shifts
  its position. This coupling by position belongs to session 4.

### Shapes of the typestate type

- Only structs with named fields are accepted. A tuple struct or a unit struct is an error.
  Session 1 decided that tuple structs are to be supported, and that an enum is not a
  typestate type.

### What went wrong

These are the points of the previous model that the session may want to decide on purpose:

1. Fields that hold a state indirectly (`Option<S>`, `Vec<S>`, `Box<S>`) are rejected outright.
2. `PhantomData` is recognised by the last segment of its path, so any type named `PhantomData`
   counts, and a type alias of it does not.
3. States are compared as token strings, so two paths to the same type count as two states.
4. Sealing is weak inside the defining crate.
5. A sealed list does nothing unless the author also writes the bound on the parameter.
6. The default state of a parameter is invisible to the transition macro.
7. Anyone who can see the fields can build a value in any combination of states.
8. The rebuild helpers are tied to the position of each dimension among the parameters.

## Other crates

Read from each crate's source on 2026-11-24, at the commits named below. Where a point is
inferred from the macro's source and not from a test, it says so. Unranked.

### statum

Read at `da8ae96` (2026-08-31, after the 0.9.0 release), <https://github.com/eboody/statum>.

- **Declaring states.** The author writes one enum of states under a `state` attribute. The macro
  turns each variant into a struct of its own. The machine is a struct under a `machine`
  attribute whose first generic parameter has the same name as the enum.
- **Data.** A variant may have no fields, one unnamed field, or named fields; named fields become a
  generated data struct. The data sits in a generated public field of the machine, typed by an
  associated type of the state. A transition passes in the new data, or maps the old data to the
  new.
- **Dimensions.** One. Only the first generic parameter is a state.
- **Fields.** The macro adds a phantom field and the data field to the struct. The author's own
  field types can not mention the state parameter: the macro moves them into aliases that take
  only the other parameters (from the source). Two field names are reserved.
- **Sealing.** None found; the state trait has the enum's visibility.
- **Defaults and the first value.** No default state. A generated builder makes the first value
  in a state the caller names; a generated marker is the entry point for rebuilding from stored
  rows.
- **Generics.** Other type and const parameters after the state work. Since the state must be the
  first parameter and Rust puts lifetimes first, lifetimes appear to be excluded (inferred; no test
  found). A generic state enum is rejected, with advice to move the generic data into a payload
  type.
- **Shapes.** A tuple-struct machine has its unnamed fields dropped and is emitted with braces
  (from the source).

### state-shift

Read at `beb4258` (tag v2.1.1, 2025-03-20), <https://github.com/ozgunozerk/state-shift>.

- **Declaring states.** The author lists state names in the struct attribute; the macro generates
  a public unit struct for each. Methods name the states they need and the state they move to.
- **Data.** None. States are markers only; data lives in the struct's own fields, in the examples
  as optional fields.
- **Dimensions.** Several, called slots. Each slot is a generated type parameter, and all slots
  draw from the one list of states and share one sealing trait.
- **Fields.** The macro adds one phantom field holding a tuple of all slots, and writes it into
  the struct literals of each method. The author builds the rest of the struct by hand in each
  method, and is told not to use `Self` or the `..self` syntax where the state changes.
- **Sealing.** A private module holds the supertrait; code in the defining module can still reach
  it.
- **Defaults and the first value.** The starting state of each slot becomes the default of its
  type parameter. The constructor is an ordinary method that requires the starting states.
- **Generics.** The author's lifetimes and type parameters are kept, placed before the generated
  state parameters. Const parameters pass through, untested.
- **Shapes.** States are bare names, so a state can not be generic. A state name of one letter is
  read as a generic wildcard. Since the markers are generated in the enclosing module, two machines
  in one module need different state names. Tuple and unit structs make the macro panic.

### typestate

Read at `c877528` (2023-07-04, archived; the last release, 0.8.0, is from 2021),
<https://github.com/rustype/typestate-rs>.

- **Declaring states.** The whole machine is a module under an attribute: one automaton struct,
  one struct per state, and one trait per state that lists its methods.
- **Data.** A state is an ordinary struct with fields. The data sits in a generated public field
  of the automaton; the author builds the next state by hand. An option generates constructors for
  states with named fields.
- **Dimensions.** One: a second automaton in the module is an error.
- **Fields.** The macro adds the state parameter and a public `state` field to the automaton. An
  open issue notes that this field is public.
- **Sealing.** A private module holds the supertrait; the docs say this stops states being added
  from outside.
- **Defaults and the first value.** No default. The start state is inferred from a function that
  takes no `self` and returns a state, and an end state from one that takes `self` and returns
  none; a machine without them is a compile error.
- **Generics.** A state with a lifetime passes a test. Generic states only partly work (open
  issues), and the generated types drop the automaton's own generics (from the source).
- **Shapes.** A tuple-struct state is accepted; a tuple-struct automaton is rejected. An enum of
  unit variants that name states expresses a choice between next states, not a state.

### statecraft

Read at `b7183b5` (release 0.1.0, 2026-07-07), <https://github.com/Zetier/statecraft>.

- **Declaring states.** Each state is any type of the author's with a derive that marks it as a
  state. The machine is a struct with a derive that names which parameter is its state.
  Transitions are trait impls the author writes.
- **Data.** Any state may hold data. It sits in whatever field the author declares and is built
  by hand in each transition.
- **Dimensions.** One state per machine; transitions are free-form, but the crate has no notion of
  several dimensions.
- **Fields.** Nothing is generated in the struct. Fields may mention the state parameter freely,
  and a machine with a fixed, non-generic state is also accepted.
- **Sealing.** None. The state trait is public and empty.
- **Defaults and the first value.** None; the first value is a struct literal.
- **Generics.** Lifetimes, type and const parameters carry into the impls. A generic state named
  in the attribute makes the macro panic.
- **Shapes.** A state may be any struct or enum, generic or not. Tuple and unit machines are
  accepted.

## Questions this session settles

Asked before any options are shown (options:human_first):

1. How does an author say which parameters of the type are states, and may the type have
   parameters that are not?
2. Where does the data of a state live in the value, and how does code read it?
3. Which fields may mention a state parameter, and what happens to each on a change of state?
4. Is the set of states of a dimension closed, and against whom: other crates, or also the
   defining crate?
5. How is the first value made: is there a start state, and may code build a value in any state?
6. What may a state be (unit struct, struct, enum, generic type), and what of lifetimes and const
   parameters on the type and on its states?
7. In a tuple struct, how is the field that holds a state found?
