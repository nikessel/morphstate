//! Typestate structs whose states hold their data, with the transitions between them
//! generated.
//!
//! A typestate type is a struct with a type parameter for its state, such as `Order<Cart>` and
//! `Order<Placed>`. Each state is a type of its own, and the value of that type is the data the
//! order has in that state. A transition is a method that takes the value in one state and
//! returns it in another, so a call that the current state does not allow does not compile.
//!
//! ```
//! use morphstate::{transition, transitions, typestate};
//!
//! pub struct Cart {
//!     pub items: u32,
//! }
//! pub struct Placed {
//!     pub address: String,
//!     pub items: u32,
//! }
//! pub struct Shipped {
//!     pub tracking: u64,
//! }
//!
//! #[typestate(S: Stage in [Cart, Placed, Shipped])]
//! pub struct Order<S> {
//!     pub id: u32,
//!     pub stage: S,
//! }
//!
//! #[transitions]
//! impl Order<Cart> {
//!     /// The body returns the data of the new state; `id` moves over unchanged.
//!     #[transition(Cart => Placed)]
//!     pub fn place(self, address: String) -> _ {
//!         Placed { address, items: self.stage.items }
//!     }
//! }
//!
//! #[transitions]
//! impl Order<Placed> {
//!     /// A failed shipment hands the order back, still placed.
//!     #[transition(Placed => Shipped)]
//!     pub fn ship(self, tracking: u64) -> Result<_, (Self, &'static str)> {
//!         if tracking == 0 {
//!             return Err("no tracking number");
//!         }
//!         Ok(Shipped { tracking })
//!     }
//! }
//!
//! let order = Order { id: 1, stage: Cart { items: 3 } };
//! let order: Order<Placed> = order.place("1 Main St".to_owned());
//! let (order, _why) = order.ship(0).err().unwrap();
//! let order: Order<Shipped> = order.ship(42).ok().unwrap();
//! assert_eq!((order.id, order.stage.tracking), (1, 42));
//! ```
//!
//! A call that the state does not allow is a compile error:
//!
//! ```compile_fail,E0599
//! # use morphstate::{transition, transitions, typestate};
//! # pub struct Cart;
//! # pub struct Shipped;
//! # #[typestate(S)]
//! # pub struct Order<S> { pub stage: S }
//! # #[transitions]
//! # impl Order<Cart> {
//! #     #[transition(Cart => Shipped)]
//! #     pub fn ship(self) -> _ { Shipped }
//! # }
//! let shipped = Order { stage: Cart }.ship();
//! shipped.ship(); // `ship` exists only on `Order<Cart>`
//! ```
//!
//! With the [`diagrams` feature](#state-diagrams) on, the documentation of `Order` draws its
//! states and the transitions between them:
//!
#![doc = include_str!("example_diagram.md")]
//!
//! # Depending on morphstate
//!
//! The macros work only where the crate depends on morphstate by the name `morphstate`. The
//! code that `#[typestate]` generates calls `::morphstate::__transitions_with!`, so a crate that
//! renames the dependency in its `Cargo.toml` gets an error that this path does not resolve.
//!
//! Import `transition` along with the other macros, as above, or write
//! `#[morphstate::transition(..)]`: each generated method keeps the attribute, under the path
//! it was written with. `#[transitions]` finds the attribute by these two names, written on the
//! method itself; it does not see one written through `cfg_attr`, or imported under another
//! name, as `use morphstate::transition as tr`.
//!
//! # The typestate type
//!
//! [`#[typestate]`](macro@typestate) goes on a struct with named fields or on a tuple struct, and
//! names its state parameters: the type parameters that hold a state, as the `S` and `P` of
//! `#[typestate(S, P)] struct Order<S, P>`. Every other generic parameter, a lifetime, a type or
//! a const, passes through as written. Any type can be a state: a struct, an enum, a unit
//! struct, `u8`, `Tagged<u8>` or `Borrowed<'a>`.
//!
//! Each field has one of three roles:
//!
//! - its type is exactly a state parameter, as `stage: S`: it is the **data field** of `S`, and
//!   holds the data of the current state. A state parameter has at most one data field.
//! - its type is a `PhantomData` that names state parameters, as `state: PhantomData<fn() -> S>`:
//!   it is a **marker field**, made anew when one of them changes. A state parameter with no
//!   data field is held by a marker field alone, and its states hold no data.
//! - it names no state parameter: it is a **plain field**, and moves into the new value
//!   unchanged.
//!
//! A field that names a state parameter in any other way, as `Option<S>` or `[S; 2]`, is
//! rejected, since a change of state could not rebuild it. Put the `Option` or the collection
//! inside the state type.
//!
//! ## State lists
//!
//! `#[typestate(S: Stage in [Cart, Placed])]` lists the states of `S`. The macro generates a
//! trait `Stage`, implemented by each listed state, with the visibility of the struct, and adds
//! the bound `S: Stage` to the struct. A type outside the list is then a compile error that names
//! the list and the trait. The trait is sealed, so only the crate of the struct can add a state
//! to the list; an impl generic over `S` needs the bound `S: Stage` too.
//!
//! ## Defaults
//!
//! A default for a state parameter goes on the struct, as in `struct Order<S, P = Unpaid>`, and
//! an impl may leave it out: `impl Order<Placed>` is an impl of `Order<Placed, Unpaid>`, and its
//! transitions may change `P` from `Unpaid`. Where a transition's type has to spell out a default,
//! it spells it as the struct does, and the build checks that the spelling names the same type
//! where the impl is.
//!
//! ## No constructor
//!
//! morphstate generates no constructor and has no start state: the author builds the first value,
//! with a struct expression or a function of their own, and controls who may build it through
//! the visibility of the fields.
//!
//! # Transitions
//!
//! [`#[transitions]`](macro@transitions) goes on an inherent impl of a typestate type, in any
//! module of the crate, and [`#[transition(Old => New)]`](macro@transition) on each method that
//! changes the state. A transition takes `self`, `mut self` or `self: Self`, and its body returns
//! the data of the new state; morphstate builds the new value from it, moving every other field
//! from `self`. Methods without `#[transition]` stay as written.
//!
//! The new value is built with a struct expression, so the fields must be visible where the impl
//! is. Private fields are visible in the struct's module and the modules inside it; an impl
//! anywhere else needs fields visible there, as `pub(crate)` fields are.
//!
//! The return type names the new value with `_`, and the generated method spells it out:
//!
//! | Return type | The body returns | On failure, the method returns |
//! |---|---|---|
//! | `_` | the new data | (cannot fail) |
//! | `Result<_, E>` | `Result<New, E>` | `Err(E)`; the value is dropped |
//! | `Result<_, (Self, E)>` | `Result<New, E>` | `Err((value, E))`, the value unchanged |
//! | `Result<_, _>` with `else Lost` | `Result<New, Lost>` | `Err(value in Lost)` |
//! | `Option<_>` | `Option<New>` | `None`; the value is dropped |
//!
//! An error state is written after the change: `#[transition(Sent => Delivered else Lost)]`.
//! A transition of the first kind is `#[must_use]`, since the value has moved into its result.
//!
//! ## The body
//!
//! The body runs in a closure whose return type is the one in the table, an async closure for an
//! `async fn`. `return` and `?` in the body therefore act on that closure: they return the data,
//! or its `Result` or `Option`, not the method's value. The body may read and move the data of
//! the old state through `self`, as `self.stage.items`, and change plain fields through
//! `mut self`; the fields it does not move are moved into the new value after it.
//!
//! For a state parameter held only by a marker field, the body still returns a value of the new
//! state, which is dropped.
//!
//! ## Which state parameter changes
//!
//! The old state is matched by its spelling against the arguments of the impl's type, defaults
//! included, so it is written as the impl's type writes it. Where two state parameters are in
//! that state, the change names its parameter: `#[transition(R: Off => On)]`. A transition can
//! change several state parameters at once; its body then returns a tuple of their new data:
//!
//! ```
//! # use morphstate::{transition, transitions, typestate};
//! # pub struct Cart; pub struct Placed; pub struct Unpaid; pub struct Paid(pub u32);
//! #[typestate(S, P)]
//! pub struct Order<S, P> {
//!     pub stage: S,
//!     pub payment: P,
//! }
//!
//! #[transitions]
//! impl Order<Cart, Unpaid> {
//!     #[transition(Cart => Placed, Unpaid => Paid)]
//!     pub fn checkout(self, amount: u32) -> _ {
//!         (Placed, Paid(amount))
//!     }
//! }
//! # let _: Order<Placed, Paid> = Order { stage: Cart, payment: Unpaid }.checkout(5);
//! ```
//!
//! The old state may be a type parameter of the impl, for a transition from every state:
//!
//! ```
//! # use morphstate::{transition, transitions, typestate};
//! # pub struct Cart; pub struct Placed; pub struct Cancelled;
//! #[typestate(S: Stage in [Cart, Placed, Cancelled])]
//! pub struct Order<S> {
//!     pub stage: S,
//! }
//!
//! #[transitions]
//! impl<S: Stage> Order<S> {
//!     #[transition(S => Cancelled)]
//!     pub fn cancel(self) -> _ {
//!         Cancelled
//!     }
//! }
//! # let _: Order<Cancelled> = Order { stage: Placed }.cancel();
//! ```
//!
//! # State diagrams
//!
//! With the `diagrams` feature on, the documentation of each `#[transitions]` impl gets a
//! Mermaid state diagram of its transitions, one for each state parameter it changes. Each edge
//! carries the name of its transition, and an edge to an error state reads "fails". The
//! documentation of the struct gets a script that joins the diagrams of all its impls into one
//! diagram for each state parameter, and draws them with Mermaid, loaded from a pinned release
//! on jsDelivr with its integrity hash. Where scripts do not run, the diagrams show as text that
//! still lists every edge. The diagram of `Order` at the top of this page is one.
//!
//! The feature is off by default, so the documentation of a crate gets no diagram and loads no
//! script unless a crate of its build asks for the diagrams. To draw them everywhere, turn the
//! feature on where the crate depends on morphstate:
//!
//! ```toml
//! [dependencies]
//! morphstate = { git = "https://github.com/nikessel/morphstate", features = ["diagrams"] }
//! ```
//!
//! To draw them only on docs.rs, forward the feature from one of the crate's own, and name that
//! one in the crate's docs.rs metadata; `cargo doc --features diagrams` then draws them locally:
//!
//! ```toml
//! [features]
//! diagrams = ["morphstate/diagrams"]
//!
//! [package.metadata.docs.rs]
//! features = ["diagrams"]
//! ```
//!
//! Cargo turns a feature on for the whole build, so once one crate of a build asks for the
//! diagrams, every typestate type of that build gets them. With the feature on,
//! `#[typestate(S, diagram = false)]` keeps them off for one struct. Without it the option does
//! not exist and is a compile error, so a crate that writes it turns the feature on itself.
//!
//! # Feature flags
//!
//! - `diagrams` (off by default): Mermaid state diagrams in the documentation of each typestate
//!   type and each `#[transitions]` impl, as [State diagrams](#state-diagrams) describes.
//!
//! # Guarantees
//!
//! - The generated code needs only `core`, so it works in `no_std` crates.
//! - morphstate holds no unsafe code, and the code it generates holds no `unsafe` that its input
//!   does not.
//! - Crates of edition 2021 and 2024 are supported, from Rust 1.85.
//! - A mistake in the input is a compile error at the tokens that are wrong, and every mistake
//!   of one input is reported in the same build.
#![forbid(unsafe_code)]
// Every lint of the shared dev-lints library, one line each so that the DEV spec anchors each
// one; lints/run.sh runs them (see lints/shared/README.md).
#![cfg_attr(dylint_lib = "dev_lints", deny(bogus_allow_reason))]
#![cfg_attr(dylint_lib = "dev_lints", deny(silent_error_fallback))]
#![cfg_attr(dylint_lib = "dev_lints", deny(string_error))]
#![cfg_attr(dylint_lib = "dev_lints", deny(lossy_as_conversion))]
#![cfg_attr(dylint_lib = "dev_lints", deny(ignored_test_without_reason))]
#![cfg_attr(dylint_lib = "dev_lints", deny(test_without_assertion))]
#![cfg_attr(dylint_lib = "dev_lints", deny(branch_in_test))]
#![cfg_attr(dylint_lib = "dev_lints", deny(unsafe_in_quote))]
#![cfg_attr(dylint_lib = "dev_lints", deny(non_absolute_path_in_quote))]
#![cfg_attr(dylint_lib = "dev_lints", deny(call_site_error))]
#![cfg_attr(dylint_lib = "dev_lints", deny(call_site_ident))]
#![cfg_attr(dylint_lib = "dev_lints", deny(public_newtype_field))]
#![cfg_attr(dylint_lib = "dev_lints", deny(deser_bypasses_constructor))]
#![cfg_attr(dylint_lib = "dev_lints", deny(emptiness_refused_at_runtime))]
#![cfg_attr(dylint_lib = "dev_lints", deny(error_message_branch))]
#![cfg_attr(dylint_lib = "dev_lints", deny(real_sleep_in_test))]
#![cfg_attr(dylint_lib = "dev_lints", deny(restricted_use))]
#![cfg_attr(dylint_lib = "dev_lints", deny(unordered_in_output))]

mod diagram;
mod errors;
mod machine;
mod tokens;
mod transition;
mod transitions;
mod typestate;

#[cfg(test)]
mod tests;

/// The examples of the README, run as documentation tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

use proc_macro::TokenStream;

/// Whether the `diagrams` feature is on, which adds the state diagrams to the documentation.
const DIAGRAMS: bool = cfg!(feature = "diagrams");

/// Make a struct a typestate type.
///
/// The arguments name the state parameters, each with an optional state list:
///
/// ```text
/// #[typestate(S)]
/// #[typestate(S, P)]
/// #[typestate(S: Stage in [Cart, Placed], P)]
/// ```
///
/// With the `diagrams` feature on, the option `diagram = false` keeps the
/// [state diagrams](crate#state-diagrams) off for this struct, as in
/// `#[typestate(S, diagram = false)]`; `diagram = true` is the default. Without the feature the
/// attribute takes no option, and `diagram` is a compile error.
///
/// Besides the struct, it generates the trait of each state list, and a hidden macro of the
/// struct's name through which [`#[transitions]`](macro@transitions) reaches the struct. See the
/// [crate documentation](crate#the-typestate-type).
#[proc_macro_attribute]
pub fn typestate(attr: TokenStream, item: TokenStream) -> TokenStream {
    typestate::expand(attr.into(), item.into(), DIAGRAMS).into()
}

/// Generate the transitions of an impl of a typestate type.
///
/// It goes on an inherent impl, as in `#[transitions] impl Order<Cart> { .. }`, and takes no
/// arguments. It generates each method that has [`#[transition]`](macro@transition), leaves the
/// other items as written, and, with the `diagrams` feature on, adds the impl's state diagram
/// to its documentation. See the
/// [crate documentation](crate#transitions).
#[proc_macro_attribute]
pub fn transitions(attr: TokenStream, item: TokenStream) -> TokenStream {
    transitions::expand(attr.into(), item.into()).into()
}

/// Mark a method of a `#[transitions]` impl as a transition.
///
/// The arguments list the changes, each `Old => New` or `Param: Old => New`, and an optional
/// error state after the last:
///
/// ```text
/// #[transition(Cart => Placed)]
/// #[transition(P: Unpaid => Paid)]
/// #[transition(Cart => Placed, Unpaid => Paid)]
/// #[transition(Sent => Delivered else Lost)]
/// ```
///
/// [`#[transitions]`](macro@transitions) on the impl reads this attribute; anywhere else it is
/// an error. See the [crate documentation](crate#transitions).
#[proc_macro_attribute]
pub fn transition(attr: TokenStream, item: TokenStream) -> TokenStream {
    transitions::expand_outside(attr.into(), item.into()).into()
}

/// The callback of the hidden macro that `#[typestate]` writes for each struct.
#[doc(hidden)]
#[proc_macro]
pub fn __transitions_with(input: TokenStream) -> TokenStream {
    transitions::expand_with(input.into(), DIAGRAMS).into()
}
