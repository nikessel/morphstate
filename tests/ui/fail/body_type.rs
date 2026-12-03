// The body returns the new state's data, so the compiler checks it against that type.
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
    #[transition(Cart => Placed)]
    pub fn place(self) -> _ {
        Shipped
    }

    #[transition(Cart => Placed)]
    pub fn try_place(self) -> Result<_, (Self, &'static str)> {
        Err((self, "no"))
    }
}

fn main() {}
