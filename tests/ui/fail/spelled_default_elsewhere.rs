// A default spelled out where the impl is must name the struct's default.
use morphstate::{transition, transitions, typestate};

mod gate {
    use super::typestate;

    pub struct Off;

    #[typestate(A, B)]
    pub struct Gate<A = Off, B = Off> {
        pub a: A,
        pub b: B,
    }
}

mod elsewhere {
    use super::{transition, transitions};

    // Another type of the same name as the default.
    pub struct Off;
    pub struct On;

    #[transitions]
    impl crate::gate::Gate {
        #[transition(B: Off => On)]
        pub fn open_b(self) -> _ {
            On
        }
    }
}

fn main() {}
