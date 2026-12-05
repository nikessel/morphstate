//! The inputs of the expansion tests: each `#[typestate]` struct and each `#[transitions]` impl
//! of `tests/shared/machines.rs`, the file the run-time tests build in every edition, so that
//! each test here sees every feature those use.

use crate::{transitions, typestate};
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{Attribute, Item, ItemImpl, ItemStruct, Meta, Type};

/// The source of the typestate types of the run-time tests.
#[expect(
    clippy::disallowed_macros,
    reason = "the test reads its own corpus at build time; the macros read nothing"
)]
const MACHINES: &str = include_str!("../../tests/shared/machines.rs");

/// One input of a macro, as the compiler would hand it over.
pub(super) enum Case {
    /// `#[typestate(attr)] item`.
    Typestate {
        name: String,
        attr: TokenStream,
        item: TokenStream,
    },
    /// `#[transitions] item`, given the struct's typestate arguments and its struct, as the
    /// struct's hidden macro hands them to the callback.
    Transitions {
        name: String,
        attr: TokenStream,
        strukt: TokenStream,
        item: TokenStream,
    },
}

impl Case {
    /// A name for the case, for snapshots and messages.
    pub(super) fn name(&self) -> &str {
        match self {
            Case::Typestate { name, .. } | Case::Transitions { name, .. } => name,
        }
    }

    /// The tokens the case gives its macro: the attribute's arguments and the item for
    /// `#[typestate]`, and the callback's input for `#[transitions]`.
    pub(super) fn inputs(&self) -> Vec<TokenStream> {
        match self {
            Case::Typestate { attr, item, .. } => vec![attr.clone(), item.clone()],
            Case::Transitions { .. } => vec![self.callback_input()],
        }
    }

    /// Expand the case with the `diagrams` feature on.
    pub(super) fn expand(&self) -> TokenStream {
        self.expand_diagrams(true)
    }

    /// Expand the case with the `diagrams` feature on or off.
    pub(super) fn expand_diagrams(&self, diagrams: bool) -> TokenStream {
        self.expand_with_diagrams(&self.inputs(), diagrams)
    }

    /// Expand the case with its inputs replaced, in the order of [`Case::inputs`], with the
    /// `diagrams` feature on.
    pub(super) fn expand_with(&self, inputs: &[TokenStream]) -> TokenStream {
        self.expand_with_diagrams(inputs, true)
    }

    fn expand_with_diagrams(&self, inputs: &[TokenStream], diagrams: bool) -> TokenStream {
        match (self, inputs) {
            (Case::Typestate { .. }, [attr, item]) => {
                typestate::expand(attr.clone(), item.clone(), diagrams)
            }
            (Case::Transitions { .. }, [input]) => {
                transitions::expand_with(input.clone(), diagrams)
            }
            _ => TokenStream::new(),
        }
    }

    fn callback_input(&self) -> TokenStream {
        match self {
            Case::Typestate { .. } => TokenStream::new(),
            Case::Transitions {
                attr, strukt, item, ..
            } => quote! { { #attr } { #strukt } #item },
        }
    }
}

/// Every case of the corpus, in the order of the file.
pub(super) fn cases() -> Vec<Case> {
    cases_of(MACHINES)
}

/// Every case of a source file, in the order of the file.
pub(super) fn cases_of(source: &str) -> Vec<Case> {
    let file = syn::parse_file(source).unwrap();
    let mut structs = Vec::new();
    let mut impls = Vec::new();
    collect(&file.items, &mut structs, &mut impls);
    let mut cases: Vec<Case> = structs
        .iter()
        .map(|(attr, item)| Case::Typestate {
            name: format!("typestate_{}", item.ident),
            attr: attr.clone(),
            item: item.to_token_stream(),
        })
        .collect();
    let mut counts: Vec<(String, usize)> = Vec::new();
    for item in impls {
        let Type::Path(path) = &*item.self_ty else {
            panic!("an impl of the corpus names its type by a path");
        };
        let name = path.path.segments.last().unwrap().ident.to_string();
        let (attr, strukt) = structs
            .iter()
            .find(|(_, s)| s.ident == name)
            .unwrap_or_else(|| panic!("no typestate struct `{name}` in the corpus"));
        let count = match counts.iter_mut().find(|(n, _)| *n == name) {
            Some((_, count)) => {
                *count += 1;
                *count
            }
            None => {
                counts.push((name.clone(), 1));
                1
            }
        };
        cases.push(Case::Transitions {
            name: format!("transitions_{name}_{count}"),
            attr: attr.clone(),
            strukt: typestate::callback_copy(strukt).to_token_stream(),
            item: item.to_token_stream(),
        });
    }
    cases
}

/// Gather the structs under `#[typestate]`, with the attribute's arguments, and the impls under
/// `#[transitions]`, each without its attribute, from these items and the modules among them.
fn collect(
    items: &[Item],
    structs: &mut Vec<(TokenStream, ItemStruct)>,
    impls: &mut Vec<ItemImpl>,
) {
    for item in items {
        match item {
            Item::Struct(item) => {
                let mut item = item.clone();
                if let Some(attr) = take(&mut item.attrs, "typestate") {
                    let args = match attr.meta {
                        Meta::List(list) => list.tokens,
                        _ => TokenStream::new(),
                    };
                    structs.push((args, item));
                }
            }
            Item::Impl(item) => {
                let mut item = item.clone();
                if take(&mut item.attrs, "transitions").is_some() {
                    impls.push(item);
                }
            }
            Item::Mod(module) => {
                if let Some((_, items)) = &module.content {
                    collect(items, structs, impls);
                }
            }
            _ => {}
        }
    }
}

/// Remove the attribute whose path ends in `name`, and give it back.
fn take(attrs: &mut Vec<Attribute>, name: &str) -> Option<Attribute> {
    let index = attrs
        .iter()
        .position(|a| a.path().segments.last().is_some_and(|s| s.ident == name))?;
    Some(attrs.remove(index))
}

#[test]
fn the_corpus_holds_every_struct_and_impl() {
    let cases = cases();
    let typestates = cases
        .iter()
        .filter(|c| matches!(c, Case::Typestate { .. }))
        .count();
    assert_eq!(typestates, 9);
    assert_eq!(cases.len() - typestates, 18);
}
