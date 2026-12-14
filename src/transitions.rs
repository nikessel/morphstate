//! `#[transitions]` on an impl, routed through the struct's hidden macro to the callback that
//! sees both the struct and the impl.

use crate::diagram::{self, Edge};
use crate::errors::Errors;
use crate::machine::Machine;
use crate::tokens::{bare, name_of_item, spell, without_last_arguments};
use crate::transition::{self, Impl};
use proc_macro2::{Ident, Span, TokenStream, TokenTree};
use quote::quote;
use syn::{Attribute, ImplItem, Item, ItemImpl, Path, Type};

/// Expand `#[transitions]` on an item: call the hidden macro that the struct's name names in
/// the macro namespace, which calls back [`expand_with`] with the struct.
pub(crate) fn expand(attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut errors = Errors::default();
    if !attr.is_empty() {
        errors.at(
            &attr,
            "`#[transitions]` takes no arguments; each method names its change, as in \
             `#[transition(Cart => Placed)]`",
        );
    }
    let item = match syn::parse2::<Item>(item.clone()) {
        Ok(Item::Impl(item)) => item,
        Ok(_) | Err(_) => {
            errors.at(
                name_of_item(&item),
                "`#[transitions]` goes on an impl of a typestate type, as in \
                 `#[transitions] impl Order<Cart> { .. }`",
            );
            let errors = errors.to_compile_errors();
            return quote! { #errors #item };
        }
    };
    if let Some((path, _)) = &item.trait_ {
        errors.at(
            path,
            "`#[transitions]` goes on an inherent impl, not a trait impl: a transition changes \
             the type of `self`, which no trait method declares",
        );
        let errors = errors.to_compile_errors();
        let item = without_transition_attributes(item);
        return quote! { #errors #item };
    }
    let path = match bare(&item.self_ty) {
        Type::Path(path) if path.qself.is_none() => without_last_arguments(&path.path),
        other => {
            errors.at(
                other,
                "`#[transitions]` needs the typestate type named by its path, as in \
                 `impl Order<Cart>`",
            );
            let errors = errors.to_compile_errors();
            let item = without_transitions(item);
            return quote! { #errors #item };
        }
    };
    let errors = errors.to_compile_errors();
    quote! {
        #errors
        #path! { #item }
    }
}

/// The arguments of a `#[transition]` that `#[transitions]` has generated already.
const SPENT: &str = "__morphstate_spent";

/// The attribute as a generated method keeps it: its path as written, so that an import of
/// `transition` counts as used, and arguments that make it hand the method back unchanged.
pub(crate) fn spent(attr: &Attribute) -> Attribute {
    let path = attr.path();
    let spent = Ident::new(SPENT, Span::mixed_site());
    syn::parse_quote!(#[#path(#spent)])
}

/// Expand `#[transition]`: hand back a method that `#[transitions]` generated, and reject it
/// anywhere else, where `#[transitions]` did not take it: on a method of an impl without
/// `#[transitions]`, or on another item.
pub(crate) fn expand_outside(attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut tokens = attr.into_iter();
    if let (Some(TokenTree::Ident(ident)), None) = (tokens.next(), tokens.next()) {
        if ident == SPENT {
            return item;
        }
    }
    let error = syn::Error::new_spanned(
        name_of_item(&item),
        "`#[transition]` works only on a method of an impl with `#[transitions]`; add \
         `#[transitions]` to the impl",
    )
    .to_compile_error();
    quote! { #error #item }
}

/// Expand the callback: `{ <typestate arguments> } { <struct> } <impl>`, as the struct's
/// hidden macro writes it. Empty braces stand for a struct that had mistakes. `diagrams` says
/// whether the `diagrams` feature is on.
pub(crate) fn expand_with(input: TokenStream, diagrams: bool) -> TokenStream {
    let mut tokens = input.clone().into_iter();
    let (Some(TokenTree::Group(attr)), Some(TokenTree::Group(strukt))) =
        (tokens.next(), tokens.next())
    else {
        return syn::Error::new_spanned(
            input,
            "`__transitions_with!` is morphstate's own; write `#[transitions]` on the impl",
        )
        .to_compile_error();
    };
    let rest: TokenStream = tokens.collect();
    let item = match syn::parse2::<ItemImpl>(rest.clone()) {
        Ok(item) => item,
        Err(error) => {
            let error = error.to_compile_error();
            return quote! { #error #rest };
        }
    };
    if strukt.stream().is_empty() {
        // The struct's own errors stand for this impl's too.
        return without_transitions(item);
    }
    let machine = match Machine::read(attr.stream(), strukt.stream(), diagrams) {
        (_, Ok(machine)) => machine,
        (_, Err(_)) => return without_transitions(item),
    };
    expand_impl(&machine, item)
}

/// The impl with each transition generated, and its diagram in its documentation.
fn expand_impl(machine: &Machine, mut item: ItemImpl) -> TokenStream {
    let mut errors = Errors::default();
    let context = Impl::new(machine, &mut item);
    let mut edges: Vec<Vec<Edge>> = machine.params.iter().map(|_| Vec::new()).collect();
    let mut items = Vec::new();
    let mut failed = Vec::new();
    for impl_item in std::mem::take(&mut item.items) {
        match impl_item {
            ImplItem::Fn(method) if method.attrs.iter().any(is_transition) => {
                match transition::expand(&context, method.clone()) {
                    Ok(generated) => {
                        for (param, edge) in generated.edges {
                            if let Some(list) = edges.get_mut(param) {
                                list.push(edge);
                            }
                        }
                        items.push(ImplItem::Fn(generated.method));
                    }
                    Err(error) => {
                        errors.push(error);
                        failed.extend(method.attrs.into_iter().filter(is_transition));
                    }
                }
            }
            mut other => {
                if let Some(attrs) = attributes_mut(&mut other) {
                    if let Some(attr) = attrs.iter().find(|a| is_transition(a)) {
                        errors.at(
                            attr,
                            "`#[transition]` goes on a method that takes `self`, not on \
                             another item of the impl",
                        );
                        failed.extend(attrs.iter().filter(|a| is_transition(a)).cloned());
                        attrs.retain(|a| !is_transition(a));
                    }
                }
                items.push(other);
            }
        }
    }
    item.items = items;
    if machine.diagram {
        let type_name = machine.ident.to_string();
        for (param, edges) in machine.params.iter().zip(&edges) {
            if edges.is_empty() {
                continue;
            }
            let block = diagram::impl_block(&type_name, &param.ident.to_string(), edges);
            item.attrs.push(syn::parse_quote!(#[doc = #block]));
        }
    }
    let errors = errors.to_compile_errors();
    let used = keep_imports_used(&failed);
    quote! { #errors #item #used }
}

/// Whether an attribute is `#[transition(..)]`, written bare or as `morphstate::transition`.
pub(crate) fn is_transition(attr: &Attribute) -> bool {
    let path = attr.path();
    let segments: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    match segments.as_slice() {
        [last] => last == "transition" && path.leading_colon.is_none(),
        [first, last] => first == "morphstate" && last == "transition",
        _ => false,
    }
}

/// The impl with its transitions taken out, for when they cannot be generated: the other
/// methods still compile, and only the mistake that stopped the transitions is reported.
fn without_transitions(mut item: ItemImpl) -> TokenStream {
    let mut taken = Vec::new();
    item.items.retain(|impl_item| match impl_item {
        ImplItem::Fn(method) if method.attrs.iter().any(is_transition) => {
            taken.extend(method.attrs.iter().filter(|a| is_transition(a)).cloned());
            false
        }
        _ => true,
    });
    let rest = without_transition_attributes(item);
    let used = keep_imports_used(&taken);
    quote! { #rest #used }
}

/// The impl with every `#[transition]` attribute taken out and its items kept as written, for
/// an impl that cannot hold transitions but whose methods may compile, such as a trait impl.
fn without_transition_attributes(mut item: ItemImpl) -> TokenStream {
    let mut taken = Vec::new();
    for impl_item in item.items.iter_mut() {
        if let Some(attrs) = attributes_mut(impl_item) {
            taken.extend(attrs.iter().filter(|a| is_transition(a)).cloned());
            attrs.retain(|a| !is_transition(a));
        }
    }
    let used = keep_imports_used(&taken);
    quote! { #item #used }
}

/// A use of the path of each of these `#[transition]` attributes, whose methods are not
/// generated, so that an import of `transition` is not reported unused beside the mistake
/// that stopped them.
fn keep_imports_used(attrs: &[Attribute]) -> TokenStream {
    let mut paths: Vec<&Path> = Vec::new();
    for attr in attrs {
        let path = attr.path();
        if !paths.iter().any(|p| spell(p) == spell(path)) {
            paths.push(path);
        }
    }
    if paths.is_empty() {
        return TokenStream::new();
    }
    quote! {
        const _: () = {
            #(#[allow(unused_imports)] use #paths as _;)*
        };
    }
}

fn attributes_mut(item: &mut ImplItem) -> Option<&mut Vec<Attribute>> {
    match item {
        ImplItem::Const(i) => Some(&mut i.attrs),
        ImplItem::Fn(i) => Some(&mut i.attrs),
        ImplItem::Type(i) => Some(&mut i.attrs),
        ImplItem::Macro(i) => Some(&mut i.attrs),
        _ => None,
    }
}
