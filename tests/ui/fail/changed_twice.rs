// A state parameter changes once in a transition, and a method has one `#[transition]`.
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
    #[transition(L: Off => On, L: Off => Off)]
    pub fn twice(self) -> _ {
        (On, Off)
    }

    #[transition(L: Off => On)]
    #[transition(R: On => Off)]
    pub fn two_attributes(self) -> _ {
        On
    }
}

fn main() {}
