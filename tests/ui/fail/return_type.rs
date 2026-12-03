// A transition returns `_`, `Result<_, E>`, `Result<_, (Self, E)>`, `Result<_, _>` with an
// error state, or `Option<_>`.
use morphstate::{transition, transitions, typestate};

pub struct Cart;
pub struct Placed;
pub struct Lost;

#[typestate(S)]
pub struct Order<S> {
    pub stage: S,
}

#[transitions]
impl Order<Cart> {
    #[transition(Cart => Placed)]
    pub fn nothing(self) {}

    #[transition(Cart => Placed)]
    pub fn named(self) -> Order<Placed> {
        todo!()
    }

    #[transition(Cart => Placed)]
    pub fn listed(self) -> Vec<_> {
        todo!()
    }

    #[transition(Cart => Placed)]
    pub fn no_error_state(self) -> Result<_, _> {
        todo!()
    }

    #[transition(Cart => Placed else Lost)]
    pub fn error_state_plain(self) -> _ {
        Placed
    }

    #[transition(Cart => Placed else Lost)]
    pub fn error_state_named(self) -> Result<_, Lost> {
        todo!()
    }
}

fn main() {}
