// `#[transition]` works only in an impl with `#[transitions]`.
use morphstate::{transition, typestate};

pub struct Cart;
pub struct Placed;

#[typestate(S)]
pub struct Order<S> {
    pub stage: S,
}

impl Order<Cart> {
    #[transition(Cart => Placed)]
    pub fn place(self) -> Order<Placed> {
        Order { stage: Placed }
    }
}

#[transition(Cart => Placed)]
pub fn free() {}

fn main() {}
