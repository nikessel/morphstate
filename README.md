# morphstate

Typestate structs whose states hold their data, with the transitions between them generated.

**Status:** pre-release, in development. morphstate is not on crates.io; depend on it from git.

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

With the `diagrams` feature on, the documentation of `Order` draws its states and the
transitions between them:

```mermaid
stateDiagram-v2
    %% morphstate Order S
    state "Cart" as s_Cart
    state "Placed" as s_Placed
    s_Cart --> s_Placed: place
    state "Shipped" as s_Shipped
    s_Placed --> s_Shipped: ship
```

## Getting started

```toml
[dependencies]
morphstate = { git = "https://github.com/nikessel/morphstate" }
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
`struct Order<S, P = Unpaid>`. morphstate generates no constructor: you build the first value,
and control who may build it through the visibility of the fields.

## Transitions

`#[transitions]` goes on an inherent impl of a typestate type, in any module of the crate, and
`#[transition(Old => New)]` on each method that changes the state. The body returns the data of
the new state, and morphstate builds the new value from it, moving every other field from `self`.
The return type names the new value with `_`, and the generated method spells it out:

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

## State diagrams

With the `diagrams` feature on, the documentation of each `#[transitions]` impl gets a Mermaid
state diagram of its transitions, and the documentation of the struct joins them into one
diagram of the whole type, as the one of `Order` above. The feature is off by default, so a
crate's documentation gets no diagram and loads no script unless it asks for them:

```toml
[dependencies]
morphstate = { git = "https://github.com/nikessel/morphstate", features = ["diagrams"] }
```

To draw them only on docs.rs, forward the feature from one of your crate's own, and name that one
in your crate's docs.rs metadata:

```toml
[features]
diagrams = ["morphstate/diagrams"]

[package.metadata.docs.rs]
features = ["diagrams"]
```

With the feature on, `#[typestate(S, diagram = false)]` keeps the diagrams off for one struct.
Without the feature, that option does not exist.

## Guarantees

- The generated code needs only `core`, so it works in `no_std` crates.
- morphstate holds no unsafe code, and the code it generates holds no `unsafe` that its input
  does not.
- Crates of edition 2021 and 2024 are supported, from Rust 1.85.
- A mistake in the input is a compile error at the tokens that are wrong, and every mistake of
  one input is reported in the same build.

The crate documentation (`cargo doc --open`) covers the rest: the roles of fields in
detail, defaults, what the body of a transition can do, and which state parameter changes.

## Building

```sh
cargo build
cargo test --workspace --all-features
cargo doc --open --features diagrams
```

The UI tests compare compiler errors with the expected output in `tests/ui`, which was made with
Rust 1.97.0, the version CI tests with; another compiler version can word an error differently.
The crate itself builds from Rust 1.85.

## Contributing

Issues are welcome. The design is spec-first: see [`docs/spec`](docs/spec).

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT license](LICENSE-MIT), at your option.
