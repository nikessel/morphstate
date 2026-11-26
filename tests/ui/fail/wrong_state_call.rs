// A transition exists only in its old state.
use morphstate::{transition, transitions, typestate};

pub struct Cart;
pub struct Placed;
pub struct Shipped;

#[typestate(S: Stage in [Cart, Placed, Shipped])]
pub struct Order<S> {
    pub stage: S,
}

#[transitions]
impl Order<Placed> {
    #[transition(Placed => Shipped)]
    pub fn ship(self) -> _ {
        Shipped
    }
}

fn main() {
    let cart = Order { stage: Cart };
    let _ = cart.ship();
}
