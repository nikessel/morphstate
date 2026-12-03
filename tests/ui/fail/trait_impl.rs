// `#[transitions]` goes on an inherent impl.
use morphstate::{transition, transitions, typestate};

pub struct Cart;
pub struct Placed;

#[typestate(S)]
pub struct Order<S> {
    pub stage: S,
}

pub trait Place {
    fn place(self) -> Order<Placed>;
}

#[transitions]
impl Place for Order<Cart> {
    #[transition(Cart => Placed)]
    fn place(self) -> Order<Placed> {
        Order { stage: Placed }
    }
}

fn main() {}
