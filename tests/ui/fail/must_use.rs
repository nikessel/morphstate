// A transition's result is `must_use`: the value is gone into it.
#![deny(unused_must_use)]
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
    pub fn place(self) -> _ {
        Placed
    }
}

fn main() {
    Order { stage: Cart }.place();
}
