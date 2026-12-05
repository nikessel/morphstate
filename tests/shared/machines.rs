// Typestate types that use every feature of morphstate, with nothing but `core`. Included by
// the runtime tests and by the `no_std` crates of each edition, so that each builds them all.

/// An order with two independent states, both listed, one with a default; its transitions are
/// in other modules than the struct.
pub mod order {
    use morphstate::typestate;

    #[derive(Debug, PartialEq)]
    pub struct Cart {
        pub items: u32,
    }
    #[derive(Debug, PartialEq)]
    pub struct Placed {
        pub address: &'static str,
        pub items: u32,
    }
    #[derive(Debug, PartialEq)]
    pub struct Shipped {
        pub address: &'static str,
        pub code: u32,
    }
    #[derive(Debug, PartialEq)]
    pub struct Cancelled;
    #[derive(Debug, PartialEq)]
    pub struct Unpaid;
    #[derive(Debug, PartialEq)]
    pub struct Paid {
        pub amount: u32,
    }

    #[derive(Debug, PartialEq)]
    pub enum PayError {
        TooLittle,
    }
    #[derive(Debug, PartialEq)]
    pub struct ShipError(pub u32);

    /// An order.
    #[typestate(S: Stage in [Cart, Placed, Shipped, Cancelled], P: Payment in [Unpaid, Paid])]
    #[derive(Debug)]
    pub struct Order<S, P = Unpaid> {
        pub id: u32,
        pub note: &'static str,
        pub stage: S,
        pub payment: P,
    }

    impl Order<Cart> {
        /// The first value is the author's to build.
        pub fn new(id: u32, items: u32) -> Self {
            Order {
                id,
                note: "new",
                stage: Cart { items },
                payment: Unpaid,
            }
        }
    }

    /// Transitions that name the struct through `use super::..`.
    pub mod placing {
        use super::{Cart, Order, Payment, Placed};
        use morphstate::{transition, transitions};

        #[transitions]
        impl<P: Payment> Order<Cart, P> {
            /// Moves the items out of the old state into the new one.
            #[transition(Cart => Placed)]
            pub fn place(self, address: &'static str) -> _ {
                Placed {
                    address,
                    items: self.stage.items,
                }
            }

            /// Fails with `None` when there is no address.
            #[transition(Cart => Placed)]
            pub fn try_place(self, address: Option<&'static str>) -> Option<_> {
                Some(Placed {
                    address: address?,
                    items: self.stage.items,
                })
            }

            /// Not a transition: stays as written.
            pub fn items(&self) -> u32 {
                self.stage.items
            }
        }
    }

    /// Transitions that name the struct by its full path, and one from the default state.
    pub mod paying {
        use super::{Paid, PayError, Placed, Unpaid};

        #[morphstate::transitions]
        impl crate::machines::order::Order<Placed> {
            /// A failed payment hands the order back, still unpaid; the body only borrows.
            #[morphstate::transition(Unpaid => Paid)]
            pub fn pay(self, amount: u32) -> Result<_, (Self, PayError)> {
                if amount < 10 {
                    return Err(PayError::TooLittle);
                }
                let _still_here = &self.note;
                Ok(Paid { amount })
            }
        }
    }

    /// Transitions through a glob import, two at once, and from any state.
    pub mod shipping {
        use super::*;
        use morphstate::{transition, transitions};

        #[transitions]
        impl Order<Placed, Paid> {
            /// A failed shipment drops the order; `?` and `return` act on the body.
            #[transition(Placed => Shipped)]
            pub fn ship(mut self, code: u32) -> Result<_, ShipError> {
                self.note = "shipping";
                if code == 0 {
                    return Err(ShipError(code));
                }
                let code = checked(code)?;
                Ok(Shipped {
                    address: self.stage.address,
                    code,
                })
            }

            /// The same, async.
            #[transition(Placed => Shipped)]
            pub async fn ship_later(self, code: u32) -> Result<_, ShipError> {
                let code = checked(code)?;
                Ok(Shipped {
                    address: self.stage.address,
                    code,
                })
            }
        }

        fn checked(code: u32) -> Result<u32, ShipError> {
            if code > 1000 {
                Err(ShipError(code))
            } else {
                Ok(code)
            }
        }

        #[transitions]
        impl Order<Cart, Unpaid> {
            /// Changes both state parameters from one tuple.
            #[transition(Cart => Placed, Unpaid => Paid)]
            pub fn checkout(self, address: &'static str, amount: u32) -> _ {
                (
                    Placed {
                        address,
                        items: self.stage.items,
                    },
                    Paid { amount },
                )
            }
        }

        #[transitions]
        impl<S: Stage, P: Payment> Order<S, P> {
            /// A transition from every state of `S`.
            #[transition(S => Cancelled)]
            pub fn cancel(self) -> _ {
                Cancelled
            }
        }
    }
}

/// A transition with an error state, async kinds, and a second typestate type in one module.
pub mod delivery {
    use morphstate::{transition, transitions, typestate};

    #[derive(Debug, PartialEq)]
    pub struct Sent {
        pub to: &'static str,
    }
    #[derive(Debug, PartialEq)]
    pub struct Delivered {
        pub to: &'static str,
    }
    #[derive(Debug, PartialEq)]
    pub struct Lost {
        pub reason: &'static str,
    }

    /// A parcel.
    #[typestate(S: Where in [Sent, Delivered, Lost])]
    pub struct Parcel<S> {
        pub weight: u32,
        pub at: S,
    }

    /// A second typestate type in the same module, with a list of its own.
    #[typestate(S: Light in [Red, Green])]
    pub struct Signal<S> {
        pub at: S,
    }
    #[derive(Debug, PartialEq)]
    pub struct Red;
    #[derive(Debug, PartialEq)]
    pub struct Green;

    #[transitions]
    impl Parcel<Sent> {
        /// On failure the parcel moves to `Lost`, with the error as its data.
        #[transition(Sent => Delivered else Lost)]
        pub fn deliver(self, arrived: bool) -> Result<_, _> {
            if !arrived {
                return Err(Lost { reason: "gone" });
            }
            Ok(Delivered { to: self.at.to })
        }

        /// The same, async.
        #[transition(Sent => Delivered else Lost)]
        pub async fn deliver_later(self, arrived: bool) -> Result<_, _> {
            if arrived {
                Ok(Delivered { to: self.at.to })
            } else {
                Err(Lost { reason: "late" })
            }
        }

        /// Async, dropping the parcel on `None`.
        #[transition(Sent => Delivered)]
        pub async fn try_deliver(self, to: Option<&'static str>) -> Option<_> {
            Some(Delivered { to: to? })
        }

        /// Async, handing the parcel back on failure.
        #[transition(Sent => Delivered)]
        pub async fn deliver_or_keep(self, ok: bool) -> Result<_, (Self, &'static str)> {
            if ok {
                Ok(Delivered { to: self.at.to })
            } else {
                Err("not yet")
            }
        }

        /// Async, dropping the parcel on failure.
        #[transition(Sent => Delivered)]
        pub async fn deliver_or_drop(self, ok: bool) -> Result<_, &'static str> {
            if ok {
                Ok(Delivered { to: self.at.to })
            } else {
                Err("dropped")
            }
        }

        /// Async, with no way to fail.
        #[transition(Sent => Delivered)]
        pub async fn hand_over(self) -> _ {
            Delivered { to: self.at.to }
        }
    }

    #[transitions]
    impl Signal<Red> {
        #[transition(Red => Green)]
        pub fn go(self) -> _ {
            Green
        }
    }

    #[transitions]
    impl Signal<Green> {
        /// The receiver written with its type.
        #[transition(Green => Red)]
        #[expect(
            clippy::needless_arbitrary_self_type,
            reason = "the check covers a receiver written with its type, `self: Self`"
        )]
        pub fn stop(self: Self) -> _ {
            Red
        }
    }
}

/// A tuple struct, a state parameter held only by a marker field, and no diagram.
pub mod shapes {
    use core::marker::PhantomData;
    use morphstate::{transition, transitions, typestate};

    #[derive(Debug, PartialEq)]
    pub struct Low(pub u8);
    #[derive(Debug, PartialEq)]
    pub struct High(pub u8);

    /// A tuple struct: its data field is found by its type.
    #[typestate(S)]
    pub struct Level<S>(pub u32, pub S);

    #[transitions]
    impl Level<Low> {
        #[transition(Low => High)]
        pub fn raise(self) -> _ {
            High(self.1.0 + 1)
        }
    }

    #[derive(Debug, PartialEq)]
    pub struct Open;
    #[derive(Debug, PartialEq)]
    pub struct Closed;

    /// A state parameter with no data field: the marker field is made anew.
    #[typestate(D: DoorState in [Open, Closed])]
    pub struct Door<D> {
        pub name: &'static str,
        pub opened: u32,
        pub state: PhantomData<fn() -> D>,
    }

    impl Door<Closed> {
        pub fn new(name: &'static str) -> Self {
            Door {
                name,
                opened: 0,
                state: PhantomData,
            }
        }
    }

    #[transitions]
    impl Door<Closed> {
        #[transition(Closed => Open)]
        pub fn open(mut self) -> _ {
            self.opened += 1;
            Open
        }
    }

    #[transitions]
    impl Door<Open> {
        #[transition(Open => Closed)]
        pub fn close(self) -> _ {
            Closed
        }
    }
}

/// States of every kind of type, other generic parameters passed through, a state parameter
/// named in a transition, and a default spelled out by the macro.
pub mod kinds {
    use morphstate::{transition, transitions, typestate};

    #[derive(Debug, PartialEq)]
    pub struct Empty;
    #[derive(Debug, PartialEq)]
    pub struct Tagged<T>(pub T);
    #[derive(Debug, PartialEq)]
    pub struct Borrowed<'a>(pub &'a str);
    #[derive(Debug, PartialEq)]
    pub enum Mode {
        Fast,
        Slow,
    }

    /// A struct with a lifetime, a type and a const parameter besides its state, and a state
    /// with a lifetime of its own.
    #[typestate(S: Kind in [Empty, Tagged<u8>, Borrowed<'a>, Mode, for<'x> fn(&'x u8)])]
    pub struct Holder<'a, T, S, const N: usize> {
        pub label: &'a str,
        pub value: T,
        pub stage: S,
        pub raw: [u8; N],
    }

    #[transitions]
    impl<'a, T> Holder<'a, T, Empty, 2> {
        #[transition(Empty => Tagged<u8>)]
        pub fn tag(self, tag: u8) -> _ {
            Tagged(tag)
        }
    }

    #[transitions]
    impl<'a, T> Holder<'a, T, Tagged<u8>, 2> {
        #[transition(Tagged<u8> => Borrowed<'a>)]
        pub fn borrow(self) -> _ {
            Borrowed(self.label)
        }
    }

    #[transitions]
    impl<'a, T> Holder<'a, T, Borrowed<'a>, 2> {
        #[transition(Borrowed<'a> => Mode)]
        pub fn mode(self) -> _ {
            if self.stage.0.is_empty() {
                Mode::Slow
            } else {
                Mode::Fast
            }
        }
    }

    #[transitions]
    impl<T> Holder<'_, T, Empty, 3> {
        /// The impl's type elides its lifetime, which the new type keeps.
        #[transition(Empty => Tagged<u8>)]
        pub fn tag(self, tag: u8) -> _ {
            Tagged(tag)
        }
    }

    #[derive(Debug, PartialEq)]
    pub struct Off;
    #[derive(Debug, PartialEq)]
    pub struct On(pub u8);

    /// Two state parameters that can be in the same state.
    #[typestate(L, R)]
    pub struct Pair<L, R> {
        pub left: L,
        pub right: R,
    }

    #[transitions]
    impl Pair<Off, Off> {
        /// Both are `Off`, so the transition names the one it changes.
        #[transition(R: Off => On)]
        pub fn right_on(self) -> _ {
            On(1)
        }
    }

    /// Both state parameters default, so the impl names neither.
    #[typestate(A, B)]
    #[derive(Debug)]
    pub struct Gate<A = Off, B = Off> {
        pub a: A,
        pub b: B,
    }

    #[transitions]
    impl Gate {
        /// Changing `B` spells out the default of `A`, which the build checks.
        #[transition(B: Off => On)]
        pub fn open_b(self) -> _ {
            On(2)
        }
    }

    /// Defaults that name an earlier parameter of the struct.
    #[typestate(S)]
    #[derive(Debug)]
    pub struct Echo<T, U = T, S = Off> {
        pub first: T,
        pub second: U,
        pub stage: S,
    }

    #[transitions]
    impl Echo<u8> {
        /// `U` is spelled out as the impl's `T`, which is `u8`.
        #[transition(Off => On)]
        pub fn switch(self) -> _ {
            On(self.first)
        }
    }
}
