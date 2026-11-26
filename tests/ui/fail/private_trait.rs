// The trait of a state list has the visibility of the struct.
mod inner {
    use morphstate::typestate;

    pub struct Cart;

    #[typestate(S: Stage in [Cart])]
    struct Order<S> {
        pub stage: S,
    }
}

pub fn generic<S: inner::Stage>() {}

fn main() {}
