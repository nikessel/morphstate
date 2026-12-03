// Only a struct with fields is a typestate type.
use morphstate::typestate;

#[typestate(S)]
pub enum Stage<S> {
    Cart(S),
}

#[typestate(S)]
pub union Raw<S: Copy> {
    pub stage: S,
}

#[typestate(S)]
pub struct Unit;

#[typestate(S)]
pub fn order() {}

fn main() {}
