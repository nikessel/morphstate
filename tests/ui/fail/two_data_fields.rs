// A state parameter has one data field.
use morphstate::typestate;

#[typestate(S)]
pub struct Order<S> {
    pub stage: S,
    pub again: S,
}

fn main() {}
