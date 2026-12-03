// A state outside the list, and an impl generic over the state without the list's bound.
use morphstate::typestate;

pub struct Cart;
pub struct Placed;
pub struct Lost;

#[typestate(S: Stage in [Cart, Placed])]
pub struct Order<S> {
    pub stage: S,
}

pub fn lost() -> Order<Lost> {
    Order { stage: Lost }
}

impl<S> Order<S> {
    pub fn stage(&self) -> &S {
        &self.stage
    }
}

fn main() {}
