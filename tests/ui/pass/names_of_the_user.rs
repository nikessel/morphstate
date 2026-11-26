// The generated code names what it needs by absolute path and its own names at the macro's
// site, so the names of the user's code change nothing: a module `core`, types named
// `Result`, `Option` and `PhantomData`, raw identifiers, and locals named as the macro's.
#![deny(unused_imports)]
use morphstate::{transition, transitions, typestate};

mod core {}
#[allow(dead_code)]
struct PhantomData;
#[allow(dead_code)]
type Option = ();

pub struct Cart;
pub struct Placed(pub u32);

#[typestate(S)]
pub struct Order<S> {
    pub r#type: u32,
    pub stage: S,
}

#[transitions]
impl Order<Cart> {
    #[transition(Cart => Placed)]
    pub fn place(self) -> _ {
        let __morphstate_result = 1;
        let __morphstate_data0 = 2;
        Placed(__morphstate_result + __morphstate_data0 + self.r#type)
    }

    #[transition(Cart => Placed)]
    pub fn try_place(self, ok: bool) -> ::core::result::Result<_, ()> {
        struct Result;
        let _ = Result;
        if ok { Ok(Placed(self.r#type)) } else { Err(()) }
    }
}

fn main() {
    let order = Order { r#type: 1, stage: Cart }.place();
    assert_eq!(order.stage.0, 4);
    let _ = Order { r#type: 1, stage: Cart }.try_place(true);
}
