# Spike: running a transition body in a closure

Run on 2026-11-26 by claude (claude-opus-5-5) for nikessel, in a scratch crate outside this
repository (`/root/spikes/body` in the ai-dev container). The code below is what a macro would
generate; it was written by hand, with no macro, to learn what Rust accepts.

## Question

The old crate ran the body of an infallible transition inline and wrapped the body of a fallible
one in a closure, so `return` meant two different things (session-2 briefing; the transitions
session). If the body always runs in a closure (an `async` block for an `async fn`), whose return
type is the declared one with the new state's data in place of `_`:

1. can the body move data out of the old state (`self.stage.address`) and still leave the other
   fields to be moved into the new value afterwards?
2. does `?` and `return` act as in an ordinary function of that type?
3. can the recoverable kind, `Result<_, (Self, E)>`, hand the old value back on error?

## Setup

```rust
#![no_std]
extern crate alloc;
use alloc::string::String;
pub struct Placed { pub address: String }
pub struct Shipped { pub address: String, pub tracking: String }
pub struct Order<S, P> { pub id: u64, pub customer: String, pub stage: S, pub payment: P }
#[derive(Debug)] pub struct E;

impl<P> Order<Placed, P> {
    // infallible: the body moves data out of the old state
    pub fn ship(self, tracking: &str) -> Order<Shipped, P> {
        let __ms = (|| -> Shipped {
            if tracking.is_empty() { return Shipped { address: String::new(), tracking: String::new() }; }
            Shipped { address: self.stage.address, tracking: tracking.into() }
        })();
        Order { id: self.id, customer: self.customer, stage: __ms, payment: self.payment }
    }
    // fallible: the old value is dropped on error
    pub fn try_ship(self, tracking: &str) -> Result<Order<Shipped, P>, E> {
        match (|| -> Result<Shipped, E> {
            if tracking.is_empty() { return Err(E); }
            let n: u8 = tracking.parse().map_err(|_| E)?;
            Ok(Shipped { address: self.stage.address, tracking: alloc::format!("{n}") })
        })() {
            Ok(__ms) => Ok(Order { id: self.id, customer: self.customer, stage: __ms, payment: self.payment }),
            Err(e) => Err(e),
        }
    }
    // recoverable: the body only borrows, the old value comes back on error
    pub fn recover(self, tracking: &str) -> Result<Order<Shipped, P>, (Self, E)> {
        match (|| -> Result<Shipped, E> {
            if tracking.is_empty() { return Err(E); }
            Ok(Shipped { address: self.stage.address.clone(), tracking: tracking.into() })
        })() {
            Ok(__ms) => Ok(Order { id: self.id, customer: self.customer, stage: __ms, payment: self.payment }),
            Err(e) => Err((self, e)),
        }
    }
    pub async fn ship_async(self, tracking: &str) -> Result<Order<Shipped, P>, (Self, E)> {
        match async {
            if tracking.is_empty() { return Err(E); }
            core::future::ready(()).await;
            Ok::<Shipped, E>(Shipped { address: self.stage.address.clone(), tracking: tracking.into() })
        }.await {
            Ok(__ms) => Ok(Order { id: self.id, customer: self.customer, stage: __ms, payment: self.payment }),
            Err(e) => Err((self, e)),
        }
    }
    pub async fn ship_async_move(self, tracking: &str) -> Order<Shipped, P> {
        let __ms = async {
            core::future::ready(()).await;
            Shipped { address: self.stage.address, tracking: tracking.into() }
        }.await;
        Order { id: self.id, customer: self.customer, stage: __ms, payment: self.payment }
    }
}
```

## Findings

1. **Moving out of the old state works on edition 2021 and later.** Closures there capture
   disjoint fields (RFC 2229), so the closure takes only `self.stage.address`, and `self.id`,
   `self.customer` and `self.payment` can still be moved into the new value after it ran. The same
   holds for `async` blocks.
2. **Edition 2018 rejects it.** The closure captures the whole of `self`, and moving the other
   fields afterwards is E0382 (use of moved value). A body on edition 2018 can only read the old
   state, by borrow or clone.
3. **`return` and `?` act on the closure**, whose type is the declared return type with the new
   state's data in place of `_` (`Shipped`, `Result<Shipped, E>`). They therefore act as they
   would in an ordinary function of that type, in every kind.
4. **The recoverable kind needs a body that only borrows `self`**, since `self` is handed back on
   error. The compiler enforces it: a body that moves `self.stage.address` in `recover` fails
   with E0382 at `Err((self, e))`. The macro need not check it.

The crate built with `cargo remote check` on the current stable release, `#![no_std]`, with
`alloc` only for `String`.
