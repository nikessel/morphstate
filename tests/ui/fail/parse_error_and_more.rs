// A mistake that stops an attribute from parsing hides none of the others.
use morphstate::{transition, transitions, typestate};

pub struct Cart;
pub struct Placed;

#[typestate(S: Stage [Cart, Placed])]
pub struct Broken<S> {
    pub stage: S,
    pub maybe: Option<S>,
}

#[typestate(S)]
pub struct Order<S> {
    pub stage: S,
}

#[transitions]
impl Order<Cart> {
    #[transition(Cart -> Placed)]
    pub fn place(self) -> Vec<_> {
        todo!()
    }
}

fn main() {}
