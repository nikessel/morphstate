// A transition takes `self` or `mut self`.
use morphstate::{transition, transitions, typestate};

pub struct Cart;
pub struct Placed;

#[typestate(S)]
pub struct Order<S> {
    pub stage: S,
}

#[transitions]
impl Order<Cart> {
    #[transition(Cart => Placed)]
    pub fn by_ref(&self) -> _ {
        Placed
    }

    #[transition(Cart => Placed)]
    pub fn by_mut(&mut self) -> _ {
        Placed
    }

    #[transition(Cart => Placed)]
    pub fn boxed(self: Box<Self>) -> _ {
        Placed
    }

    #[transition(Cart => Placed)]
    pub fn none() -> _ {
        Placed
    }
}

fn main() {}
