# morphstate

Typestate structs whose states hold their data, with the transitions between them generated.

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
```

- States are any types, and each holds its own data in the struct's data field.
- A transition returns the new value, or a `Result` or `Option` of it: on failure the value is
  dropped, handed back unchanged, or moved to an error state. Async transitions work the same.
- A state list generates a sealed trait, so a state outside the list does not compile.
- With the `diagrams` feature on, each impl's documentation gets a Mermaid state diagram, and
  the struct's documentation joins them into one diagram of the whole machine. The feature is
  off by default; the crate documentation shows a drawn example and how to turn it on for
  docs.rs only.
- The generated code needs only `core`, holds no `unsafe` that its input does not, and works on
  editions 2021 and 2024 from Rust 1.85.

The macros work only where a crate depends on morphstate by the name `morphstate`. The crate
documentation covers the rest.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT license](LICENSE-MIT), at your option.
