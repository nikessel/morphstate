//! The expansion adds no `unsafe`: every `unsafe` token in the output of a case starts where an
//! `unsafe` token of its input does. rustc does not lint the output of another crate's macro
//! for unsafe code, so `#![forbid(unsafe_code)]` in a user crate cannot show this.

use super::corpus::{Case, cases};
use crate::typestate;
use proc_macro2::{LineColumn, Span, TokenStream, TokenTree};
use quote::ToTokens;

/// Where each `unsafe` token of the stream starts, at any depth.
fn unsafe_starts(stream: TokenStream, out: &mut Vec<LineColumn>) {
    for tree in stream {
        match tree {
            TokenTree::Ident(ident) if ident == "unsafe" => out.push(ident.span().start()),
            TokenTree::Group(group) => unsafe_starts(group.stream(), out),
            _ => {}
        }
    }
}

/// Inputs that hold `unsafe` themselves, in a field type, a method and a transition's body,
/// parsed from text so that each token knows where it starts.
fn unsafe_cases() -> Vec<Case> {
    let strukt: syn::ItemStruct = syn::parse_str(
        "pub struct Task<S> {
            pub run: unsafe fn(),
            pub stage: S,
        }",
    )
    .unwrap();
    let attr: TokenStream = syn::parse_str("S: Step in [Ready, Done]").unwrap();
    let item: syn::ItemImpl = syn::parse_str(
        "impl Task<Ready> {
            pub unsafe fn raw(&self) {}
            #[transition(Ready => Done)]
            pub fn finish(self) -> _ {
                unsafe { (self.run)() };
                Done
            }
        }",
    )
    .unwrap();
    vec![
        Case::Typestate {
            name: "typestate_Task".to_owned(),
            attr: attr.clone(),
            item: strukt.to_token_stream(),
        },
        Case::Transitions {
            name: "transitions_Task".to_owned(),
            attr,
            strukt: typestate::callback_copy(&strukt).to_token_stream(),
            item: item.to_token_stream(),
        },
    ]
}

#[test]
fn the_expansion_adds_no_unsafe() {
    let generated = Span::call_site().start();
    let mut seen_unsafe = 0;
    for case in cases().into_iter().chain(unsafe_cases()) {
        let mut allowed = Vec::new();
        for input in case.inputs() {
            unsafe_starts(input, &mut allowed);
        }
        assert!(
            !allowed.contains(&generated),
            "{}: an input token starts where generated tokens do, so they cannot be told apart",
            case.name()
        );
        let mut found = Vec::new();
        unsafe_starts(case.expand(), &mut found);
        seen_unsafe += found.len();
        for start in found {
            assert!(
                allowed.contains(&start),
                "{}: the output holds an `unsafe` at {}:{} that its input does not",
                case.name(),
                start.line,
                start.column
            );
        }
    }
    // The cases with `unsafe` in their input keep it, so the check above has tokens to see.
    assert!(
        seen_unsafe >= 3,
        "only {seen_unsafe} `unsafe` tokens were seen"
    );
}
