// The attribute names type parameters of the struct, each once, and no other option.
use morphstate::typestate;

#[typestate(T)]
pub struct Order<S> {
    pub stage: S,
}

#[typestate(N)]
pub struct Sized<const N: usize> {
    pub raw: [u8; N],
}

#[typestate(S, S)]
pub struct Twice<S> {
    pub stage: S,
}

#[typestate(S, S = Cart)]
pub struct Defaulted<S> {
    pub stage: S,
}

fn main() {}
