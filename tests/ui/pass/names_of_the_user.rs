// The generated code names what it needs by absolute path and its own names at the macro's
// site, so the names of the user's code change nothing: a module `core`, types named
// `Result`, `Option` and `PhantomData`, values named `Some`, `None`, `Ok` and `Err`, raw
// identifiers, and locals named as the macro's.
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

/// The names of the prelude's `Option`, `Result` and their variants, and of `PhantomData`, all
/// taken, around an `Option` transition, a marker field and a default the macro spells out.
#[allow(dead_code, non_upper_case_globals)]
mod shadowed {
    use morphstate::{transition, transitions, typestate};

    struct Option;
    struct Result;
    struct PhantomData;
    const Some: () = ();
    const None: () = ();
    const Ok: () = ();
    const Err: () = ();

    pub struct Off;
    pub struct On;

    #[typestate(S, D)]
    pub struct Lamp<S, D = Off> {
        pub state: S,
        pub dimmer: ::core::marker::PhantomData<D>,
    }

    #[transitions]
    impl Lamp<Off> {
        #[transition(S: Off => On)]
        pub fn try_on(self, ok: bool) -> ::core::option::Option<_> {
            if ok {
                ::core::option::Option::Some(On)
            } else {
                ::core::option::Option::None
            }
        }

        #[transition(D: Off => On)]
        pub fn dim(self) -> ::core::result::Result<_, ()> {
            ::core::result::Result::Ok(On)
        }
    }

    pub fn run() {
        let lamp = Lamp {
            state: Off,
            dimmer: ::core::marker::PhantomData,
        };
        let lamp: Lamp<Off, On> = match lamp.dim() {
            ::core::result::Result::Ok(lamp) => lamp,
            ::core::result::Result::Err(()) => return,
        };
        let lamp = Lamp {
            state: lamp.state,
            dimmer: ::core::marker::PhantomData::<Off>,
        };
        assert!(lamp.try_on(true).is_some());
    }
}

fn main() {
    let order = Order { r#type: 1, stage: Cart }.place();
    assert_eq!(order.stage.0, 4);
    let _ = Order { r#type: 1, stage: Cart }.try_place(true);
    shadowed::run();
}
