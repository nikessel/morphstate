<div align="center">
  <img src="docs/logo.svg" width="96" height="96" alt="">
  <h1>morphstate</h1>
  <p>Typestate structs whose states hold their data, with the transitions between them generated.</p>
  <p>
    <a href="#getting-started">Getting started</a> ·
    <a href="https://docs.rs/morphstate">Documentation</a> ·
    <a href="#how-it-compares">How it compares</a> ·
    <a href="CHANGELOG.md">Changelog</a> ·
    <a href="docs/spec">Spec</a>
  </p>
</div>

`morphstate` is a Rust macro crate for the typestate pattern (also written type-state): a state
machine in the type system, with compile-time checked state transitions. You write a struct
with a type parameter for its state and the methods that change it, and the compiler rejects a
call that the current state does not allow. Each state is a type of its own that holds the data
the value has in that state, and `morphstate` writes the boilerplate of moving the other fields
into the new value.

**Status:** early and in development. Until 1.0, a minor version may break the API.

A typestate type is a struct with a type parameter for its state, such as `Order<Cart>` and
`Order<Placed>`. Each state is a type of its own, and the value of that type is the data the
order has in that state. A transition is a method that takes the value in one state and returns
it in another, so a call that the current state does not allow does not compile.

```rust
use morphstate::{transition, transitions, typestate};

pub struct Cart {
    pub items: u32,
}
pub struct Placed {
    pub address: String,
    pub items: u32,
}
pub struct Shipped {
    pub tracking: u64,
}

#[typestate(S: Stage in [Cart, Placed, Shipped])]
pub struct Order<S> {
    pub id: u32,
    pub stage: S,
}

#[transitions]
impl Order<Cart> {
    /// The body returns the data of the new state; `id` moves over unchanged.
    #[transition(Cart => Placed)]
    pub fn place(self, address: String) -> _ {
        Placed { address, items: self.stage.items }
    }
}

#[transitions]
impl Order<Placed> {
    /// A failed shipment hands the order back, still placed.
    #[transition(Placed => Shipped)]
    pub fn ship(self, tracking: u64) -> Result<_, (Self, &'static str)> {
        if tracking == 0 {
            return Err("no tracking number");
        }
        Ok(Shipped { tracking })
    }
}

let order = Order { id: 1, stage: Cart { items: 3 } };
let order: Order<Placed> = order.place("1 Main St".to_owned());
let (order, _why) = order.ship(0).err().unwrap();
let order: Order<Shipped> = order.ship(42).ok().unwrap();
assert_eq!((order.id, order.stage.tracking), (1, 42));
```

`ship` exists only on `Order<Placed>`, so calling it on an `Order<Cart>` is a compile error.

## What it does

- **`#[typestate]`** goes on your own struct and names its state parameters. A state list, as
  in `S: Stage in [Cart, Placed, Shipped]`, also generates a sealed trait, so no other state
  compiles.
- **`#[transition(Old => New)]`** goes on a method whose body returns only the data of the new
  state. The generated method builds the new value and moves every other field from `self`.
- **Transitions can fail** in the ways the [table below](#transitions) lists: drop the value,
  hand it back unchanged, or move it into an error state.
- A struct can have **several state parameters**, a state can be held **without data**, and a
  transition can start **from every state** or be **async**.
- The generated code **needs only `core`** and adds nothing at run time but the moves of the
  fields, and a mistake in the input is a compile error at the tokens that are wrong.

## Is it for you?

`morphstate` pays off for a value that goes through a few states that are known when you write
the code, such as an order, a connection, a document under review or a handshake, and whose
data differs from state to state. Without it, you either keep one struct with `Option` fields
that are set in some states and checked at run time, or write the typestate by hand: one
`impl` per state and a struct literal in every transition that moves each field over.

It is not the right tool when:

- **The state can only be known at run time.** A lot of code checks at run time a state that
  its own flow already settles, and that code is what `morphstate` is for. But where the state
  truly comes from outside, such as the next event from a queue, `Order<S>` needs `S` at compile
  time, so you would match on an enum of every state anyway, and a runtime state machine fits
  better. Such cases are fewer than they first seem.
- **The machine is event-driven or hierarchical**, with events dispatched to the current
  state, entry and exit actions, or nested states. `morphstate` has none of these.
- **You need values in different states in one collection.** Each state is its own type, and
  `morphstate` generates no enum over them.

## How it compares

Other crates in this space, and how they differ:

- [typestate](https://github.com/rustype/typestate-rs) (archived) declares states and
  transitions in a module of structs and traits, and can export diagrams; `morphstate`
  annotates an ordinary struct and its impls, and a transition body returns only the new
  state's data.
- [state-machines](https://github.com/state-machines/state-machines-rs) generates a typestate
  machine from a DSL with guards, callbacks, hierarchy and an optional runtime mode;
  `morphstate` has no DSL, and each state is your own type stored in your own struct.
- [state-shift](https://github.com/ozgunozerk/state-shift) adds attribute macros to your struct
  with marker states, and a method returns the whole struct; in `morphstate` each state carries
  its own data and a transition returns only that data.
- [statig](https://github.com/mdeloof/statig) builds event-driven hierarchical machines that
  hold the current state in a runtime enum; `morphstate` checks transitions at compile time,
  with the state in the type.
- [rust-fsm](https://github.com/eugene-babichenko/rust-fsm) describes input/output machines in
  a compact DSL and steps them at run time; `morphstate` is for values whose state, with its
  data, is in the type.

## Getting started

```sh
cargo add morphstate
```

The macros work only where a crate depends on morphstate by the name `morphstate`, since the
code they generate calls `::morphstate::..` paths.

## The typestate type

`#[typestate]` goes on a struct with named fields or on a tuple struct, and names its state
parameters: the type parameters that hold a state, as the `S` and `P` of
`#[typestate(S, P)] struct Order<S, P>`. Any type can be a state: a struct, an enum, a unit
struct, `u8`, `Tagged<u8>` or `Borrowed<'a>`. Each field has one of three roles:

- **Data field**: its type is exactly a state parameter, as `stage: S`. It holds the data of the
  current state.
- **Marker field**: its type is a `PhantomData` that names state parameters, as
  `state: PhantomData<fn() -> S>`. It is made anew when one of them changes, so a state parameter
  can also be held without data.
- **Plain field**: it names no state parameter, and moves into the new value unchanged.

A state list, as in `#[typestate(S: Stage in [Cart, Placed])]`, generates a sealed trait
`Stage` that each listed state implements, and bounds `S` by it, so a state outside the list
does not compile. A default for a state parameter goes on the struct, as in
`struct Order<S, P = Unpaid>`. `morphstate` generates no constructor: you build the first value,
and control who may build it through the visibility of the fields.

## Transitions

`#[transitions]` goes on an inherent impl of a typestate type, in any module of the crate, and
`#[transition(Old => New)]` on each method that changes the state. The body returns the data of
the new state, and `morphstate` builds the new value from it, moving every other field from
`self`. The return type names the new value with `_`, and the generated method spells it out:

| Return type | The body returns | On failure, the method returns |
|---|---|---|
| `_` | the new data | (cannot fail) |
| `Result<_, E>` | `Result<New, E>` | `Err(E)`; the value is dropped |
| `Result<_, (Self, E)>` | `Result<New, E>` | `Err((value, E))`, the value unchanged |
| `Result<_, _>` with `else Lost` | `Result<New, Lost>` | `Err(value in Lost)` |
| `Option<_>` | `Option<New>` | `None`; the value is dropped |

An error state is written after the change, as in `#[transition(Sent => Delivered else Lost)]`.
Async transitions work the same way. A transition can change several state parameters at once,
and the old state may be a type parameter of the impl, for a transition from every state:

```rust
use morphstate::{transition, transitions, typestate};

pub struct Cart;
pub struct Placed;
pub struct Cancelled;

#[typestate(S: Stage in [Cart, Placed, Cancelled])]
pub struct Order<S> {
    pub stage: S,
}

#[transitions]
impl<S: Stage> Order<S> {
    #[transition(S => Cancelled)]
    pub fn cancel(self) -> _ {
        Cancelled
    }
}

let cancelled: Order<Cancelled> = Order { stage: Placed }.cancel();
```

## Guarantees

- The generated code needs only `core`, so it works in `no_std` crates.
- `morphstate` holds no unsafe code, and the code it generates holds no `unsafe` that its input
  does not.
- Crates of edition 2021 and 2024 are supported, from Rust 1.85.
- A mistake in the input is a compile error at the tokens that are wrong, and every mistake of
  one input is reported in the same build.

The crate documentation (`cargo doc --open`) covers the rest: the roles of fields in
detail, defaults, what the body of a transition can do, and which state parameter changes.

## Building

```sh
cargo build
cargo test --workspace
cargo doc --open
```

The UI tests compare compiler errors with the expected output in `tests/ui`, which was made with
Rust 1.97.0; another compiler version can word an error differently.
The crate itself builds from Rust 1.85.

## Contributing

Issues are welcome. The design is spec-first: a change starts in the
requirements under [`docs/spec`](docs/spec), and the code follows them.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT license](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without
any additional terms or conditions.
