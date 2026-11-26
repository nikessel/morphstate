// An old state that two state parameters have needs the parameter's name.
use morphstate::{transition, transitions, typestate};

pub struct Off;
pub struct On;

#[typestate(L, R)]
pub struct Pair<L, R> {
    pub left: L,
    pub right: R,
}

#[transitions]
impl Pair<Off, Off> {
    #[transition(Off => On)]
    pub fn on(self) -> _ {
        On
    }
}

fn main() {}
