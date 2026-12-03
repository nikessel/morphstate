// `#[typestate]` names at least one state parameter.
use morphstate::typestate;

#[typestate]
pub struct Order<S> {
    pub stage: S,
}

#[typestate()]
pub struct Parcel<S> {
    pub at: S,
}

fn main() {}
