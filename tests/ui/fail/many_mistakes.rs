// One build reports every mistake, of the struct and of each transition.
use morphstate::{transition, transitions, typestate};

pub struct Cart;
pub struct Placed;
pub struct Shipped;

#[typestate(S, T)]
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
    #[transition(Placed => Shipped)]
    pub fn ship(self) -> _ {
        Shipped
    }

    #[transition(Cart => Placed)]
    pub fn place(&self) -> Vec<_> {
        todo!()
    }
}

fn main() {}
