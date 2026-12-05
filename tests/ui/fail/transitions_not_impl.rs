// `#[transitions]` goes on an impl; on another item the error is at the item's name.
use morphstate::{transitions, typestate};

pub struct Cart;

#[typestate(S)]
pub struct Order<S> {
    pub stage: S,
}

#[transitions]
pub fn place(order: Order<Cart>) -> Order<Cart> {
    order
}

fn main() {}
