// A field holds a state parameter only as its whole type or inside `PhantomData`.
use morphstate::typestate;

#[typestate(S)]
pub struct Order<S> {
    pub stage: S,
    pub maybe: Option<S>,
    pub two: [S; 2],
    pub make: fn() -> S,
}

fn main() {}
