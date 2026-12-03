// A named state parameter must be a state parameter, and be in the old state.
use morphstate::{transition, transitions, typestate};

pub struct Off;
pub struct On;

#[typestate(L, R)]
pub struct Pair<L, R> {
    pub left: L,
    pub right: R,
}

#[transitions]
impl Pair<Off, On> {
    #[transition(R: Off => On)]
    pub fn right_on(self) -> _ {
        On
    }

    #[transition(Q: Off => On)]
    pub fn unknown(self) -> _ {
        On
    }
}

fn main() {}
