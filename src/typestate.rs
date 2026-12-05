//! `#[typestate]`: the struct, the traits of its state lists, and the hidden macro that hands
//! the struct to each impl.

use crate::diagram;
use crate::machine::{Machine, StateList};
use crate::tokens::{lifetimes, mentions, spell};
use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote};
use syn::{GenericParam, ItemStruct, TypeParamBound, parse_quote};

/// Expand `#[typestate(..)]` on an item; `diagrams` says whether the `diagrams` feature is on.
pub(crate) fn expand(attr: TokenStream, item: TokenStream, diagrams: bool) -> TokenStream {
    let (parsed, machine) = Machine::read(attr.clone(), item.clone(), diagrams);
    match (parsed, machine) {
        (Some(item), Ok(machine)) => generate(&machine, item, &attr),
        (Some(item), Err(error)) => {
            // The struct stays as written, and its hidden macro still exists, so that each impl
            // of it compiles without its transitions and adds no errors of its own.
            let errors = error.to_compile_error();
            let hidden = hidden_macro(&item, None);
            quote! { #errors #item #hidden }
        }
        (None, Err(error)) => {
            let errors = error.to_compile_error();
            quote! { #errors #item }
        }
        (None, Ok(_)) => item,
    }
}

fn generate(machine: &Machine, mut item: ItemStruct, attr: &TokenStream) -> TokenStream {
    let for_callback = callback_copy(&item);

    // Bound each listed state parameter by the trait of its list.
    for param in &machine.params {
        let Some(list) = &param.list else { continue };
        let trait_ident = &list.trait_ident;
        for generic in item.generics.params.iter_mut() {
            if let GenericParam::Type(tp) = generic {
                if tp.ident != param.ident {
                    continue;
                }
                let already = tp.bounds.iter().any(|b| match b {
                    TypeParamBound::Trait(t) => t.path.is_ident(trait_ident),
                    _ => false,
                });
                if !already {
                    if tp.colon_token.is_none() {
                        tp.colon_token = Some(Default::default());
                    }
                    tp.bounds.push(parse_quote!(#trait_ident));
                }
            }
        }
    }

    if machine.diagram {
        let script = diagram::struct_doc(&machine.ident.to_string());
        item.attrs.push(parse_quote!(#[doc = #script]));
    }

    let lists = state_lists(machine, &item);
    let hidden = hidden_macro(&for_callback, Some(attr));
    quote! {
        #item
        #lists
        #hidden
    }
}

/// The struct as the callback reads it: no attributes but the `cfg`s of its fields, so that the
/// hidden macro stays small and no documentation is copied.
pub(crate) fn callback_copy(item: &ItemStruct) -> ItemStruct {
    let mut copy = item.clone();
    copy.attrs.clear();
    for field in copy.fields.iter_mut() {
        field.attrs.retain(|a| a.path().is_ident("cfg"));
    }
    for param in copy.generics.params.iter_mut() {
        match param {
            GenericParam::Type(p) => p.attrs.clear(),
            GenericParam::Const(p) => p.attrs.clear(),
            GenericParam::Lifetime(p) => p.attrs.clear(),
        }
    }
    copy
}

/// The hidden macro, bound under the struct's own name in the macro namespace, through which
/// `#[transitions]` on an impl reaches the struct. Without `attr`, the struct had mistakes, and
/// the macro hands over nothing.
fn hidden_macro(item: &ItemStruct, attr: Option<&TokenStream>) -> TokenStream {
    let name = &item.ident;
    let hidden = format_ident!("__morphstate_{}", name, span = Span::mixed_site());
    let payload = match attr {
        Some(attr) => quote! { { #attr } { #item } },
        None => quote! { {} {} },
    };
    quote! {
        #[doc(hidden)]
        #[allow(unused_macros, non_snake_case)]
        macro_rules! #hidden {
            ($($tokens:tt)*) => {
                ::morphstate::__transitions_with! { #payload $($tokens)* }
            };
        }
        #[doc(hidden)]
        #[allow(unused_imports)]
        pub(crate) use #hidden as #name;
    }
}

/// For each state list: the trait, its sealed supertrait, and an impl of both for each state.
fn state_lists(machine: &Machine, item: &ItemStruct) -> TokenStream {
    let lists: Vec<(&Ident, &StateList)> = machine
        .params
        .iter()
        .filter_map(|p| p.list.as_ref().map(|l| (&p.ident, l)))
        .collect();
    if lists.is_empty() {
        return TokenStream::new();
    }
    let name = &machine.ident;
    let vis = &machine.vis;
    let sealed = format_ident!("__morphstate_sealed_{}", name, span = Span::mixed_site());
    let sealed_traits = lists.iter().map(|(_, list)| {
        let trait_ident = &list.trait_ident;
        quote! { pub trait #trait_ident {} }
    });
    let traits = lists.iter().map(|(param, list)| {
        let trait_ident = &list.trait_ident;
        let names: Vec<String> = list.states.iter().map(spell).collect();
        let joined = names.join(", ");
        let message = escape_format(&format!(
            "`{{Self}}` is not a state of `{name}` that `{param}` lists"
        ));
        let label = escape_format(&format!("not one of the states that `{trait_ident}` lists"));
        let note = escape_format(&format!(
            "the states of `{param}` in `{name}`, which implement `{trait_ident}`, are: {joined}"
        ));
        let generic_note = escape_format(&format!(
            "an impl generic over `{param}` needs the bound `{param}: {trait_ident}`"
        ));
        let doc = format!(
            " The states that `{param}` lists in [`{name}`]: {}.\n\n Generated by \
             `#[typestate]`. Only the crate of `{name}` can add a state to it.",
            names
                .iter()
                .map(|n| format!("`{n}`"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let impls = list.states.iter().map(|state| {
            let generics = impl_generics(state, item);
            quote! {
                impl #generics #sealed::#trait_ident for #state {}
                impl #generics #trait_ident for #state {}
            }
        });
        quote! {
            #[doc = #doc]
            #[diagnostic::on_unimplemented(
                message = #message,
                label = #label,
                note = #note,
                note = #generic_note
            )]
            #vis trait #trait_ident: #sealed::#trait_ident {}
            #(#impls)*
        }
    });
    quote! {
        #[doc(hidden)]
        #[allow(non_snake_case)]
        mod #sealed {
            #(#sealed_traits)*
        }
        #(#traits)*
    }
}

/// The generic parameters an impl for a listed state needs: the struct's lifetimes and type
/// and const parameters that the state names, as in `impl<'a>` for `Borrowed<'a>`.
fn impl_generics(state: &syn::Type, item: &ItemStruct) -> TokenStream {
    let named_lifetimes = lifetimes(state);
    let type_names: Vec<Ident> = item
        .generics
        .params
        .iter()
        .filter_map(|p| match p {
            GenericParam::Type(p) => Some(p.ident.clone()),
            GenericParam::Const(p) => Some(p.ident.clone()),
            GenericParam::Lifetime(_) => None,
        })
        .collect();
    let named_types = mentions(state, &type_names);
    let mut params: Vec<TokenStream> = Vec::new();
    for lifetime in &named_lifetimes {
        params.push(quote!(#lifetime));
    }
    for generic in &item.generics.params {
        match generic {
            GenericParam::Type(p) if named_types.contains(&p.ident) => {
                let ident = &p.ident;
                params.push(quote!(#ident));
            }
            GenericParam::Const(p) if named_types.contains(&p.ident) => {
                let ident = &p.ident;
                let ty = &p.ty;
                params.push(quote!(const #ident: #ty));
            }
            _ => {}
        }
    }
    if params.is_empty() {
        TokenStream::new()
    } else {
        quote!(<#(#params),*>)
    }
}

/// Text for a `diagnostic` attribute, where braces are format placeholders: `{Self}` stays,
/// and every other brace is doubled.
fn escape_format(text: &str) -> String {
    text.replace('{', "{{")
        .replace('}', "}}")
        .replace("{{Self}}", "{Self}")
}
