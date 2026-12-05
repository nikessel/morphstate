// `#[typestate]` with no state parameter says so on any item, not only on a struct.
use morphstate::typestate;

#[typestate]
pub enum Stage<S> {
    Cart(S),
}

#[typestate]
pub union Raw<S: Copy> {
    pub stage: S,
}

#[typestate]
pub fn order() {}

fn main() {}
