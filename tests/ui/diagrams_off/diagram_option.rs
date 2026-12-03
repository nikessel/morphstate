// The `diagram` option exists only with the `diagrams` feature.
use morphstate::typestate;

#[typestate(S, diagram = false)]
pub struct Order<S> {
    pub stage: S,
}

fn main() {}
