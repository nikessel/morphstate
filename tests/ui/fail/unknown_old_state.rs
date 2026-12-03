// The old state is one the impl's type has.
use morphstate::{transition, transitions, typestate};

pub struct Cart;
pub struct Placed;
pub struct Shipped;

#[typestate(S)]
pub struct Order<S> {
    pub stage: S,
}

#[transitions]
impl Order<Cart> {
    #[transition(Placed => Shipped)]
    pub fn ship(self) -> _ {
        Shipped
    }

    // Spelled otherwise than the impl's type spells it.
    #[transition(crate::Cart => Placed)]
    pub fn place(self) -> _ {
        Placed
    }
}

fn main() {}
