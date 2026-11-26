// An error state goes with one change.
use morphstate::{transition, transitions, typestate};

pub struct Cart;
pub struct Placed;
pub struct Unpaid;
pub struct Paid;
pub struct Lost;

#[typestate(S, P)]
pub struct Order<S, P> {
    pub stage: S,
    pub payment: P,
}

#[transitions]
impl Order<Cart, Unpaid> {
    #[transition(Cart => Placed, Unpaid => Paid else Lost)]
    pub fn checkout(self) -> Result<_, _> {
        todo!()
    }
}

fn main() {}
