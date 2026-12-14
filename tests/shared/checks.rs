// Run-time checks of the typestate types in `machines.rs`, with nothing but `core`. Included by
// the runtime tests and by the `no_std` crates of each edition.

use crate::machines::delivery::*;
use crate::machines::kinds::*;
use crate::machines::order::*;
use crate::machines::shapes::*;
use core::future::Future;
use core::marker::PhantomData;
use core::pin::pin;
use core::task::{Context, Poll, Waker};

/// Run a future that never waits to its end.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

fn placed_order() -> Order<Placed> {
    Order::new(7, 3).place("1 Main St")
}

#[test]
fn a_transition_returns_the_value_in_its_new_state() {
    let order: Order<Placed, Unpaid> = placed_order();
    assert_eq!(order.stage.address, "1 Main St");
}

#[test]
fn plain_fields_move_unchanged() {
    let order = placed_order();
    assert_eq!((order.id, order.note), (7, "new"));
}

#[test]
fn the_new_data_goes_into_the_data_field() {
    let order = placed_order();
    assert_eq!(
        order.stage,
        Placed {
            address: "1 Main St",
            items: 3
        }
    );
}

#[test]
fn the_body_moves_the_old_data() {
    // `place` moves the items out of `Cart` into `Placed`.
    assert_eq!(placed_order().stage.items, 3);
}

#[test]
fn a_state_parameter_not_named_keeps_its_state() {
    let order = placed_order();
    assert_eq!(order.payment, Unpaid);
    let order = order.pay(20).ok().unwrap();
    let shipped: Order<Shipped, Paid> = order.ship(5).ok().unwrap();
    assert_eq!(shipped.payment, Paid { amount: 20 });
}

#[test]
fn return_and_question_mark_act_on_the_body() {
    let paid = || placed_order().pay(20).ok().unwrap();
    // `return Err(..)` in the body.
    assert_eq!(paid().ship(0).err(), Some(ShipError(0)));
    // `?` in the body.
    assert_eq!(paid().ship(5000).err(), Some(ShipError(5000)));
    let shipped = paid().ship(5).ok().unwrap();
    assert_eq!(
        shipped.stage,
        Shipped {
            address: "1 Main St",
            code: 5
        }
    );
    // The body's change to a field through `mut self` is kept.
    assert_eq!(shipped.note, "shipping");
}

#[test]
fn a_failed_result_transition_returns_the_error_alone() {
    let error: ShipError = placed_order().pay(20).ok().unwrap().ship(0).err().unwrap();
    assert_eq!(error, ShipError(0));
}

#[test]
fn a_failed_transition_hands_back_the_old_value() {
    let (order, error): (Order<Placed, Unpaid>, PayError) = placed_order().pay(1).err().unwrap();
    assert_eq!(error, PayError::TooLittle);
    assert_eq!(
        (order.id, order.stage.items, &order.payment),
        (7, 3, &Unpaid)
    );
    // The value handed back can try again.
    assert!(order.pay(10).is_ok());
}

#[test]
fn a_failed_transition_goes_to_its_error_state() {
    let parcel = Parcel {
        weight: 4,
        at: Sent { to: "Ada" },
    };
    let lost: Parcel<Lost> = parcel.deliver(false).err().unwrap();
    assert_eq!((lost.weight, lost.at), (4, Lost { reason: "gone" }));
    let parcel = Parcel {
        weight: 5,
        at: Sent { to: "Ada" },
    };
    let delivered: Parcel<Delivered> = parcel.deliver(true).ok().unwrap();
    assert_eq!(
        (delivered.weight, delivered.at),
        (5, Delivered { to: "Ada" })
    );
}

#[test]
fn a_failed_option_transition_returns_none() {
    assert!(Order::new(1, 1).try_place(None).is_none());
    let order = Order::new(1, 2).try_place(Some("Here")).unwrap();
    assert_eq!(order.stage.items, 2);
}

#[test]
fn async_transitions_of_each_kind() {
    let sent = || Parcel {
        weight: 1,
        at: Sent { to: "Bo" },
    };
    assert_eq!(block_on(sent().hand_over()).at, Delivered { to: "Bo" });
    assert_eq!(
        block_on(sent().deliver_or_drop(false)).err(),
        Some("dropped")
    );
    assert_eq!(
        block_on(sent().deliver_or_drop(true)).ok().unwrap().at.to,
        "Bo"
    );
    let (kept, why) = block_on(sent().deliver_or_keep(false)).err().unwrap();
    assert_eq!((kept.at, why), (Sent { to: "Bo" }, "not yet"));
    assert!(block_on(sent().deliver_or_keep(true)).is_ok());
    assert_eq!(
        block_on(sent().deliver_later(false))
            .err()
            .unwrap()
            .at
            .reason,
        "late"
    );
    assert_eq!(
        block_on(sent().deliver_later(true)).ok().unwrap().at.to,
        "Bo"
    );
    assert!(block_on(sent().try_deliver(None)).is_none());
    assert_eq!(
        block_on(sent().try_deliver(Some("Cy"))).unwrap().at.to,
        "Cy"
    );
    let paid = placed_order().pay(20).ok().unwrap();
    let shipped = block_on(paid.ship_later(9)).ok().unwrap();
    assert_eq!(shipped.stage.address, "1 Main St");
}

#[test]
fn several_state_parameters_change_from_one_tuple() {
    let order: Order<Placed, Paid> = Order::new(2, 5).checkout("Elm St", 30);
    assert_eq!(order.stage.items, 5);
    assert_eq!(order.payment, Paid { amount: 30 });
}

#[test]
fn a_transition_from_any_state() {
    let from_cart: Order<Cancelled> = Order::new(1, 1).cancel();
    let from_placed: Order<Cancelled> = placed_order().cancel();
    let from_paid: Order<Cancelled, Paid> = placed_order().pay(10).ok().unwrap().cancel();
    assert_eq!((from_cart.id, from_placed.id, from_paid.id), (1, 7, 7));
}

#[test]
fn a_transition_from_a_default_state() {
    // `Order<Placed>` leaves `P` to its default `Unpaid`, and `pay` changes it.
    let order: Order<Placed> = placed_order();
    let paid: Order<Placed, Paid> = order.pay(15).ok().unwrap();
    assert_eq!(paid.payment.amount, 15);
}

#[test]
fn a_transition_names_its_state_parameter() {
    let pair = Pair {
        left: Off,
        right: Off,
    };
    let pair: Pair<Off, On> = pair.right_on();
    assert_eq!((pair.left, pair.right), (Off, On(1)));
}

#[test]
fn a_spelled_default_is_the_default() {
    let gate: Gate = Gate { a: Off, b: Off };
    let gate: Gate<Off, On> = gate.open_b();
    assert_eq!((gate.a, gate.b), (Off, On(2)));
}

#[test]
fn other_methods_stay_unchanged() {
    assert_eq!(Order::new(1, 9).items(), 9);
}

#[test]
fn tuple_structs() {
    let level: Level<High> = Level(3, Low(1)).raise();
    assert_eq!((level.0, level.1), (3, High(2)));
}

#[test]
fn marker_fields_are_made_anew() {
    let door: Door<Open> = Door::new("front").open();
    let door: Door<Closed> = door.close();
    let door: Door<Open> = door.open();
    let _: PhantomData<fn() -> Open> = door.state;
    assert_eq!((door.name, door.opened), ("front", 2));
}

#[test]
fn states_of_any_type() {
    let holder = Holder {
        label: "x",
        value: 1.5_f32,
        stage: Empty,
        raw: [1, 2],
    };
    let holder: Holder<'_, f32, Tagged<u8>, 2> = holder.tag(9);
    assert_eq!(holder.stage, Tagged(9));
    let holder: Holder<'_, f32, Borrowed<'_>, 2> = holder.borrow();
    assert_eq!(holder.stage, Borrowed("x"));
    let holder: Holder<'_, f32, Mode, 2> = holder.mode();
    assert_eq!(
        (holder.stage, holder.value, holder.raw),
        (Mode::Fast, 1.5, [1, 2])
    );
}

#[test]
fn an_impl_may_elide_its_lifetimes() {
    let label = "y";
    let holder = Holder {
        label,
        value: (),
        stage: Empty,
        raw: [0; 3],
    };
    let holder: Holder<'_, (), Tagged<u8>, 3> = holder.tag(4);
    assert_eq!((holder.label, holder.stage), ("y", Tagged(4)));
}

#[test]
fn a_state_may_bind_lifetimes_of_its_own() {
    fn is_kind<K: Kind>(_: &K) {}
    fn ignore(_: &u8) {}
    let stage: for<'x> fn(&'x u8) = ignore;
    let holder: Holder<'_, (), for<'x> fn(&'x u8), 0> = Holder {
        label: "f",
        value: (),
        stage,
        raw: [],
    };
    is_kind(&holder.stage);
    assert_eq!((holder.label, holder.raw), ("f", []));
}

#[test]
fn a_default_names_the_impls_arguments() {
    let echo: Echo<u8> = Echo {
        first: 5,
        second: 6,
        stage: Off,
    };
    let echo: Echo<u8, u8, On> = echo.switch();
    assert_eq!((echo.second, echo.stage), (6, On(5)));
}

#[test]
fn several_typestate_types_in_one_module() {
    let signal: Signal<Green> = Signal { at: Red }.go();
    assert_eq!(signal.at, Green);
}

#[test]
fn a_receiver_may_be_written_with_its_type() {
    let signal: Signal<Red> = Signal { at: Green }.stop();
    assert_eq!(signal.at, Red);
}
