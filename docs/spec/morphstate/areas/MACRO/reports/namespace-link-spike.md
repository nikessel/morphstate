# Spike: linking an impl to its struct through the macro namespace

Run on 2026-11-26 by claude (claude-opus-5-5) for nikessel, in a scratch workspace outside this
repository (`/root/spikes/ns2` in the ai-dev container). The full macro source is below, so the
spike can be rebuilt from this report alone.

## Question

An attribute macro sees only the item it is on. `#[transitions]` on an impl cannot see the
struct's fields, its state parameters, its defaults or its state lists, which the old crate worked
around with positional helpers (session-2 briefing, smell 8). Can the struct macro hand its own
tokens to every impl of the struct, wherever the impl is, without reading files and without a
public macro at the crate root?

## The mechanism tried

1. `#[typestate]` emits the struct unchanged, then a hidden `macro_rules! __morphstate_Order`
   that carries the struct's tokens, then `#[doc(hidden)] pub(crate) use __morphstate_Order as
   Order;`. That `use` binds the name `Order` in the macro namespace, beside the struct of the
   same name in the type namespace.
2. `#[transitions]` on `impl Order<Cart> { .. }` takes the self type's path, drops its generic
   arguments and emits `Order! { impl Order<Cart> { .. } }`. Name resolution finds the macro by
   the same path by which the impl found the struct.
3. The `macro_rules` calls back `::pm::__transitions_with! { { <struct tokens> } <impl tokens> }`,
   a hidden function-like proc macro that now sees both items.

```rust
#[proc_macro_attribute]
pub fn typestate(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let s: syn::ItemStruct = syn::parse(item).unwrap();
    let name = &s.ident;
    let hidden = format_ident!("__morphstate_{}", name);
    quote! {
        #s
        #[doc(hidden)]
        macro_rules! #hidden {
            ($($rest:tt)*) => { ::pm::__transitions_with! { { #s } $($rest)* } };
        }
        #[doc(hidden)]
        #[allow(unused_imports)]
        pub(crate) use #hidden as #name;
    }
    .into()
}

#[proc_macro_attribute]
pub fn transitions(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let i: syn::ItemImpl = syn::parse(item).unwrap();
    let syn::Type::Path(p) = &*i.self_ty else { panic!() };
    let mut path = p.path.clone();
    path.segments.last_mut().unwrap().arguments = syn::PathArguments::None;
    quote! { #path! { #i } }.into()
}

#[doc(hidden)]
#[proc_macro]
pub fn __transitions_with(input: TokenStream) -> TokenStream {
    let input = proc_macro2::TokenStream::from(input);
    let mut it = input.into_iter();
    let proc_macro2::TokenTree::Group(g) = it.next().unwrap() else { panic!() };
    let s: syn::ItemStruct = syn::parse2(g.stream()).unwrap();
    let rest: proc_macro2::TokenStream = it.collect();
    let i: syn::ItemImpl = syn::parse2(rest).unwrap();
    let n = s.fields.len();
    let name = format!("{}", s.ident);
    quote! { #i const _: () = { let _ = (#n, #name); }; }.into()
}
```

The spike's proc-macro crate used syn 2, edition 2024. The user crate was edition 2021,
`#![no_std]` and `#![forbid(unsafe_code)]`.

## What worked

Each case below compiled, and the callback saw the struct's fields:

- an impl in another module that imports the struct with `use crate::model::Order`;
- an impl that names the struct by a full path, `impl crate::model::Order<Placed>`;
- an impl in a module that imports the struct by a glob, `use crate::model::*`;
- an impl reached through `super::`;
- a struct and its impl inside a function body;
- `pub use model::Order;` at the crate root, re-exporting a `pub` struct: the hidden macro stays
  `pub(crate)` and rustc gives no warning about the private macro behind the public name;
- a second crate (`other`) that uses the re-exported struct and calls its methods;
- Rust 1.85.0 (`cargo remote +1.85.0 check`), as well as the current stable release.

`cargo clippy -- -D warnings` was clean on the user crate. `cargo doc` did not show the hidden
macro.

## What failed, and how

- An impl on a struct that has no `#[typestate]`:

  ```text
  error: cannot find macro `Plain` in this scope
  note: `Plain` is in scope, but it is a struct, not a macro
  ```

- An impl through a type alias (`type Alias = Order<u8>; #[transitions] impl Alias {..}`): the
  same message, ending "it is a type alias, not a macro".

Both errors point at the impl's self type, which is the right place, but they say nothing of
morphstate.

## Limits found

- The generated `macro_rules` calls the callback by an absolute path to the proc-macro crate. A
  user who renames the dependency in `Cargo.toml` breaks that path. In the real crate the path is
  `::morphstate::..`, so the dependency must keep the name `morphstate`.
- The name `Order` in the macro namespace is taken in the struct's module. A user macro of the
  same name in that module would clash.

## Not tried

- rust-analyzer's behaviour on the macro chain (it expands each impl through the callback, which
  is expected to work, since the chain is ordinary macro expansion).
- Edition 2018 user crates.
