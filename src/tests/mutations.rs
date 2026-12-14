//! The mutation corpus: each input of the corpus with one token tree deleted, at any depth.
//! Each must expand to code or to errors, and never panic, since a panic in a macro shows as
//! an internal error that points at nothing.

use super::corpus::cases;
use crate::transitions;
use proc_macro2::{Group, TokenStream, TokenTree};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Each stream that `stream` gives with one of its token trees deleted, inside groups too.
fn deletions(stream: &TokenStream) -> Vec<TokenStream> {
    let trees: Vec<TokenTree> = stream.clone().into_iter().collect();
    let mut out = Vec::new();
    for (index, tree) in trees.iter().enumerate() {
        let before = trees.iter().take(index).cloned();
        let after = trees.iter().skip(index + 1).cloned();
        out.push(before.clone().chain(after.clone()).collect());
        if let TokenTree::Group(group) = tree {
            for inner in deletions(&group.stream()) {
                let mut changed = Group::new(group.delimiter(), inner);
                changed.set_span(group.span());
                out.push(
                    before
                        .clone()
                        .chain(std::iter::once(TokenTree::Group(changed)))
                        .chain(after.clone())
                        .collect(),
                );
            }
        }
    }
    out
}

#[test]
fn deletions_reach_every_depth() {
    let stream: TokenStream = quote::quote!(a(b[c]));
    let spelled: Vec<String> = deletions(&stream)
        .iter()
        .map(|s| s.to_string().replace(' ', ""))
        .collect();
    assert_eq!(spelled, ["(b[c])", "a", "a([c])", "a(b)", "a(b[])"]);
}

#[test]
fn no_deletion_panics() {
    let (tried, panicked) = expand_every_deletion();
    assert!(tried > 1000, "only {tried} mutations were tried");
    assert!(
        panicked.is_empty(),
        "these inputs panicked:\n{}",
        panicked.join("\n")
    );
}

/// Expands every deletion of every corpus input: how many it tried, and the ones that panicked.
fn expand_every_deletion() -> (usize, Vec<String>) {
    let mut panicked: Vec<String> = Vec::new();
    let mut tried = 0_usize;
    for case in cases() {
        let inputs = case.inputs();
        for (position, input) in inputs.iter().enumerate() {
            for mutated in deletions(input) {
                let mut changed = inputs.clone();
                if let Some(slot) = changed.get_mut(position) {
                    *slot = mutated.clone();
                }
                tried += 1;
                if catch_unwind(AssertUnwindSafe(|| case.expand_with(&changed))).is_err() {
                    panicked.push(format!("{}: {mutated}", case.name()));
                }
            }
        }
        // The impl as `#[transitions]` itself reads it, before the struct's hidden macro.
        if let super::corpus::Case::Transitions { item, .. } = &case {
            for mutated in deletions(item) {
                tried += 1;
                let expand = || transitions::expand(TokenStream::new(), mutated.clone());
                if catch_unwind(AssertUnwindSafe(expand)).is_err() {
                    panicked.push(format!("{} (routing): {mutated}", case.name()));
                }
            }
        }
    }
    (tried, panicked)
}
