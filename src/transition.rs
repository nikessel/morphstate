//! One transition: a method with `#[transition(..)]` in an impl with `#[transitions]`.
//!
//! The body runs in a closure, an async closure for an async method, whose return type is the
//! method's with the new state in place of its first placeholder. `return` and `?` therefore
//! act on the closure, as in an ordinary function of that type. The closure's tokens are made
//! here, so they carry this crate's edition, and a body may move data out of the old state
//! while the other fields are moved into the new value after it.

use crate::diagram::{Edge, Start};
use crate::errors::Errors;
use crate::machine::{Machine, Role};
use crate::tokens::{
    arguments, as_ident, bare, fill_placeholders, is_placeholder, last_segment,
    name_elided_lifetimes, names_ident, spell, substitute, type_arguments, without_last_arguments,
};
use crate::transitions::{is_transition, spent};
use proc_macro2::{Ident, Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::{
    Attribute, GenericArgument, GenericParam, ImplItemFn, ItemImpl, LifetimeParam, Meta, Path,
    PathArguments, ReceiverKind, ReturnType, Token, Type, parse_quote,
};

/// What the impl around the transitions gives: its type's arguments and its parameters.
pub(crate) struct Impl<'a> {
    machine: &'a Machine,
    /// The path of the impl's type with no arguments: `Order` for `Order<Cart>`.
    struct_path: Path,
    /// The lifetime arguments of the impl's type.
    lifetimes: Vec<GenericArgument>,
    /// The type and const arguments of the impl's type, in order, with each elided lifetime
    /// named.
    given: Vec<GenericArgument>,
    /// The spelling of each of `given` as the impl writes it, which an old state matches.
    written: Vec<String>,
    /// The type parameters of the impl.
    type_params: Vec<Ident>,
}

impl<'a> Impl<'a> {
    /// Read the impl, and name each lifetime that its type elides, as a parameter of the impl,
    /// so that the types the transitions return can name them too.
    pub(crate) fn new(machine: &'a Machine, item: &mut ItemImpl) -> Self {
        let written: Vec<String> = arguments(&item.self_ty)
            .into_iter()
            .filter(|arg| !matches!(arg, GenericArgument::Lifetime(_)))
            .map(spell)
            .collect();
        let named = name_elided_lifetimes(&mut item.self_ty);
        for lifetime in named.into_iter().rev() {
            item.generics
                .params
                .insert(0, GenericParam::Lifetime(LifetimeParam::new(lifetime)));
        }
        let mut lifetimes = Vec::new();
        let mut given = Vec::new();
        for arg in arguments(&item.self_ty) {
            match arg {
                GenericArgument::Lifetime(_) => lifetimes.push(arg.clone()),
                GenericArgument::Type(_) | GenericArgument::Const(_) => given.push(arg.clone()),
                _ => {}
            }
        }
        let struct_path = match bare(&item.self_ty) {
            Type::Path(path) => without_last_arguments(&path.path),
            _ => {
                let name = &machine.ident;
                parse_quote!(#name)
            }
        };
        let type_params = item
            .generics
            .params
            .iter()
            .filter_map(|p| match p {
                GenericParam::Type(p) => Some(p.ident.clone()),
                _ => None,
            })
            .collect();
        Impl {
            machine,
            struct_path,
            lifetimes,
            given,
            written,
            type_params,
        }
    }

    /// The argument in a slot: the one the impl's type gives, else the struct's default, which
    /// is marked as spelled out by the macro. A default that names an earlier parameter of the
    /// struct, as `P = T` does, names the impl's argument for it instead.
    fn argument(&self, slot: usize) -> Option<(TokenStream, bool)> {
        if let Some(arg) = self.given.get(slot) {
            return Some((arg.to_token_stream(), false));
        }
        let default = self.machine.slots.get(slot)?.default.as_ref()?;
        // A default names only the parameters before its own.
        let with: Vec<(Ident, TokenStream)> = self
            .machine
            .slots
            .iter()
            .take(slot)
            .enumerate()
            .filter(|(_, s)| names_ident(default, &s.ident))
            .filter_map(|(i, s)| Some((s.ident.clone(), self.argument(i)?.0)))
            .collect();
        Some((substitute(default, &with), true))
    }

    /// The spelling of the argument in a slot that an old state is matched against: as the
    /// impl writes it, or the default as [`Impl::argument`] gives it.
    fn written(&self, slot: usize) -> Option<String> {
        match self.written.get(slot) {
            Some(spelling) => Some(spelling.clone()),
            None => self.argument(slot).map(|(tokens, _)| spell(&tokens)),
        }
    }

    /// The impl's type, with each changed slot given its new state. Slots past the impl's own
    /// arguments are left to their defaults where nothing after them changes, and spelled out
    /// where something does; the flag says whether a default was spelled out.
    fn type_with(&self, changes: &[(usize, &Type)]) -> syn::Result<(Type, bool)> {
        let last_changed = changes.iter().map(|(slot, _)| slot + 1).max().unwrap_or(0);
        let count = last_changed.max(self.given.len());
        let mut args: Vec<TokenStream> = Vec::new();
        let mut spelled_default = false;
        for slot in 0..count {
            if let Some((_, to)) = changes.iter().find(|(s, _)| *s == slot) {
                args.push(to.to_token_stream());
                continue;
            }
            match self.argument(slot) {
                Some((tokens, default)) => {
                    spelled_default |= default;
                    args.push(tokens);
                }
                None => {
                    let name = self
                        .machine
                        .slots
                        .get(slot)
                        .map(|s| s.ident.to_string())
                        .unwrap_or_default();
                    return Err(syn::Error::new_spanned(
                        &self.struct_path,
                        format!("the impl's type gives no argument for `{name}`"),
                    ));
                }
            }
        }
        let path = &self.struct_path;
        let lifetimes = &self.lifetimes;
        let ty = if args.is_empty() && lifetimes.is_empty() {
            parse_quote!(#path)
        } else {
            parse_quote!(#path<#(#lifetimes,)* #(#args),*>)
        };
        Ok((ty, spelled_default))
    }

    /// The impl's type as a message spells it, with every default filled in.
    fn spelled(&self) -> String {
        let args: Vec<String> = (0..self.machine.slots.len())
            .map(|slot| self.written(slot).unwrap_or_else(|| "_".to_owned()))
            .collect();
        let lifetimes: Vec<String> = self.lifetimes.iter().map(spell).collect();
        let all: Vec<String> = lifetimes.into_iter().chain(args).collect();
        if all.is_empty() {
            self.machine.ident.to_string()
        } else {
            format!("{}<{}>", self.machine.ident, all.join(", "))
        }
    }
}

/// The arguments of `#[transition(..)]`.
struct Spec {
    changes: Vec<Change>,
    else_state: Option<(Token![else], Type)>,
}

/// One change, as in `Cart => Placed` or `P: Unpaid => Paid`.
struct Change {
    name: Option<Ident>,
    from: Type,
    to: Type,
}

impl Parse for Spec {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut changes = Vec::new();
        let mut else_state = None;
        loop {
            let name =
                if input.peek(syn::Ident) && input.peek2(Token![:]) && !input.peek2(Token![::]) {
                    let name: Ident = input.parse()?;
                    input.parse::<Token![:]>()?;
                    Some(name)
                } else {
                    None
                };
            let from: Type = input.parse()?;
            input.parse::<Token![=>]>().map_err(|e| {
                syn::Error::new(
                    e.span(),
                    "expected `=>` and the new state, as in `#[transition(Cart => Placed)]`",
                )
            })?;
            let to: Type = input.parse()?;
            changes.push(Change { name, from, to });
            if input.peek(Token![else]) {
                let token: Token![else] = input.parse()?;
                let state: Type = input.parse()?;
                else_state = Some((token, state));
                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                }
                if !input.is_empty() {
                    return Err(
                        input.error("`else` and its error state come last, after every change")
                    );
                }
                break;
            }
            if input.is_empty() {
                break;
            }
            input.parse::<Token![,]>()?;
            if input.is_empty() {
                break;
            }
        }
        Ok(Spec {
            changes,
            else_state,
        })
    }
}

/// The kind of a transition, read from its return type.
enum Kind {
    /// `-> _`.
    Plain,
    /// `-> Result<_, E>`: on failure the old value is dropped.
    Fallible,
    /// `-> Result<_, (Self, E)>`: on failure the old value comes back unchanged.
    Recoverable(Box<Type>),
    /// `-> Result<_, _>` with an error state: on failure the value moves to the error state.
    ToErrorState,
    /// `-> Option<_>`: on `None` the old value is dropped.
    Optional,
}

/// A change of one state parameter, resolved against the impl.
struct Resolved {
    param: usize,
    from: Type,
    to: Type,
}

/// A generated transition, and the edges it adds to the diagrams, by state parameter.
pub(crate) struct Generated {
    pub(crate) method: ImplItemFn,
    pub(crate) edges: Vec<(usize, Edge)>,
}

/// Generate one transition.
pub(crate) fn expand(cx: &Impl<'_>, mut method: ImplItemFn) -> syn::Result<Generated> {
    let mut errors = Errors::default();
    let attrs: Vec<Attribute> = method
        .attrs
        .iter()
        .filter(|a| is_transition(a))
        .cloned()
        .collect();
    method.attrs.retain(|a| !is_transition(a));
    for extra in attrs.iter().skip(1) {
        errors.at(
            extra,
            "a method has one `#[transition]`; to change several state parameters at once, list \
             the changes in one, as in `#[transition(Cart => Placed, Unpaid => Paid)]`",
        );
    }
    let spec = attrs.first().and_then(|attr| match &attr.meta {
        Meta::List(_) => errors.take(attr.parse_args_with(Spec::parse)),
        _ => {
            errors.at(
                attr,
                "`#[transition]` names its change, as in `#[transition(Cart => Placed)]`",
            );
            None
        }
    });

    let receiver = method
        .sig
        .receiver()
        .map(|r| (r.self_token, r.kind.clone()));
    let self_token = match &receiver {
        Some((token, ReceiverKind::Value)) => Some(*token),
        Some((token, ReceiverKind::Typed(_, ty))) if as_ident(ty).is_some_and(|i| i == "Self") => {
            Some(*token)
        }
        Some((token, _)) => {
            errors.at(
                method.sig.inputs.first(),
                "a transition takes `self` or `mut self`: it changes the type of the value, \
                 which needs the value itself",
            );
            Some(*token)
        }
        None => {
            errors.at(
                &method.sig.ident,
                "a transition takes `self` or `mut self` as its first parameter: it changes \
                 the type of the value, which needs the value itself",
            );
            None
        }
    };
    if let Some(token) = &method.sig.constness {
        errors.at(
            token,
            "a transition cannot be `const`: its body runs in a closure, which a `const fn` \
             cannot call",
        );
    }

    let Some(spec) = spec else {
        // The return type is still checked, as the change would have it if it had parsed.
        let has_else = attrs.first().is_some_and(|attr| match &attr.meta {
            Meta::List(list) => list
                .tokens
                .clone()
                .into_iter()
                .any(|t| matches!(t, proc_macro2::TokenTree::Ident(ident) if ident == "else")),
            _ => false,
        });
        errors.take(kind_of(&method, has_else));
        return Err(errors.or_at(&method.sig.ident, UNREAD));
    };
    let has_else = spec.else_state.is_some();
    let kind = errors.take(kind_of(&method, has_else));
    if let Some((token, _)) = &spec.else_state {
        if spec.changes.len() > 1 {
            errors.at(
                token,
                "an error state goes with one change; split this transition, or leave out \
                 `else`",
            );
        }
    }
    let resolved = resolve(cx, &spec, &mut errors);
    let (Some(kind), Some(self_token), true) = (kind, self_token, errors.is_empty()) else {
        return Err(errors.or_at(&method.sig.ident, UNREAD));
    };

    let changes: Vec<(usize, &Type)> = resolved
        .iter()
        .filter_map(|r| cx.machine.params.get(r.param).map(|p| (p.slot, &r.to)))
        .collect();
    let (new_type, mut spelled_default) = cx.type_with(&changes)?;
    let else_target = match (&spec.else_state, resolved.first()) {
        (Some((_, state)), Some(first)) => {
            let slot = cx
                .machine
                .params
                .get(first.param)
                .map(|p| p.slot)
                .unwrap_or(0);
            let (ty, spelled) = cx.type_with(&[(slot, state)])?;
            spelled_default |= spelled;
            Some((state.clone(), ty))
        }
        _ => None,
    };

    let edges = edges(
        cx,
        &method,
        &resolved,
        spec.else_state.as_ref().map(|(_, s)| s),
    );
    let target = Target {
        new_type,
        else_target,
        spelled_default,
    };
    method = build(cx, method, &kind, &resolved, target, self_token);
    if let Some(attr) = attrs.first() {
        method.attrs.push(spent(attr));
    }
    Ok(Generated { method, edges })
}

/// What a transition that could not be read reports when no mistake says why.
const UNREAD: &str = "the transition could not be read";

/// The kind of a transition, from its return type.
fn kind_of(method: &ImplItemFn, has_else: bool) -> syn::Result<Kind> {
    let forms = "a transition returns `_`, `Result<_, E>`, `Result<_, (Self, E)>`, \
                 `Result<_, _>` with an error state, or `Option<_>`, where `_` stands for the \
                 value in its new state";
    let ty = match &method.sig.output {
        ReturnType::Default => {
            return Err(syn::Error::new_spanned(
                &method.sig.ident,
                format!("{forms}; this method returns nothing"),
            ));
        }
        ReturnType::Type(_, ty) => &**ty,
    };
    if is_placeholder(ty) {
        if has_else {
            return Err(syn::Error::new_spanned(
                ty,
                "a transition with an error state returns `Result<_, _>`",
            ));
        }
        return Ok(Kind::Plain);
    }
    let shape = last_segment(ty).and_then(|s| Some((s.ident.to_string(), type_arguments(s)?)));
    match shape {
        Some((name, args)) if name == "Result" => match args.as_slice() {
            [value] if is_placeholder(value) => {
                if has_else {
                    return Err(syn::Error::new_spanned(
                        ty,
                        "a transition with an error state returns `Result<_, _>`",
                    ));
                }
                Ok(Kind::Fallible)
            }
            [value, error] if is_placeholder(value) => {
                if has_else {
                    return if is_placeholder(error) {
                        Ok(Kind::ToErrorState)
                    } else {
                        Err(syn::Error::new_spanned(
                            error,
                            "with an error state, failure gives the value in the error state, \
                             so write `Result<_, _>`",
                        ))
                    };
                }
                if is_placeholder(error) {
                    return Err(syn::Error::new_spanned(
                        error,
                        "`Result<_, _>` needs an error state, as in \
                         `#[transition(Placed => Shipped else Lost)]`; otherwise name the \
                         error type",
                    ));
                }
                if let Type::Tuple(tuple) = bare(error) {
                    let elems: Vec<&Type> = tuple.elems.iter().collect();
                    if let [first, second] = elems.as_slice() {
                        if as_ident(first).is_some_and(|i| i == "Self") {
                            return Ok(Kind::Recoverable(Box::new((*second).clone())));
                        }
                    }
                }
                Ok(Kind::Fallible)
            }
            _ => Err(syn::Error::new_spanned(
                ty,
                format!("{forms}; `{}` is none of them", spell(ty)),
            )),
        },
        Some((name, args)) if name == "Option" && !has_else => match args.as_slice() {
            [value] if is_placeholder(value) => Ok(Kind::Optional),
            _ => Err(syn::Error::new_spanned(
                ty,
                format!("{forms}; `{}` is none of them", spell(ty)),
            )),
        },
        _ if has_else => Err(syn::Error::new_spanned(
            ty,
            "a transition with an error state returns `Result<_, _>`",
        )),
        _ => Err(syn::Error::new_spanned(
            ty,
            format!("{forms}; `{}` is none of them", spell(ty)),
        )),
    }
}

/// Find the state parameter each change changes.
fn resolve(cx: &Impl<'_>, spec: &Spec, errors: &mut Errors) -> Vec<Resolved> {
    let machine = cx.machine;
    let mut resolved: Vec<Resolved> = Vec::new();
    for change in &spec.changes {
        let from = spell(&change.from);
        let param = match &change.name {
            Some(name) => {
                let Some(param) = machine.param(name) else {
                    errors.at(
                        name,
                        format!(
                            "`{name}` is not a state parameter of `{}`; its state parameters \
                             are {}",
                            machine.ident,
                            machine.param_names()
                        ),
                    );
                    continue;
                };
                let slot = machine.params.get(param).map(|p| p.slot).unwrap_or(0);
                match cx.written(slot) {
                    Some(arg) if arg == from => {}
                    Some(arg) => {
                        errors.at(
                            &change.from,
                            format!(
                                "`{name}` is `{arg}` in this impl's type `{}`, not `{from}`",
                                cx.spelled()
                            ),
                        );
                        continue;
                    }
                    None => {
                        errors.at(
                            &change.from,
                            format!("the impl's type gives no argument for `{name}`"),
                        );
                        continue;
                    }
                }
                param
            }
            None => {
                let matching: Vec<usize> = machine
                    .params
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| cx.written(p.slot).is_some_and(|arg| arg == from))
                    .map(|(i, _)| i)
                    .collect();
                match matching.as_slice() {
                    [param] => *param,
                    [] => {
                        errors.at(
                            &change.from,
                            format!(
                                "`{from}` is not the state of any state parameter in this \
                                 impl's type `{}`; write the old state as the impl's type \
                                 spells it",
                                cx.spelled()
                            ),
                        );
                        continue;
                    }
                    several => {
                        let names: Vec<String> = several
                            .iter()
                            .filter_map(|i| machine.params.get(*i))
                            .map(|p| format!("`{}`", p.ident))
                            .collect();
                        let first = names.first().cloned().unwrap_or_default();
                        errors.at(
                            &change.from,
                            format!(
                                "`{from}` is the state of {} in this impl's type `{}`; name \
                                 the one to change, as in `#[transition({}: {from} => ..)]`",
                                names.join(" and "),
                                cx.spelled(),
                                first.trim_matches('`')
                            ),
                        );
                        continue;
                    }
                }
            }
        };
        if resolved.iter().any(|r| r.param == param) {
            let name = machine
                .params
                .get(param)
                .map(|p| p.ident.to_string())
                .unwrap_or_default();
            errors.at(
                &change.from,
                format!("`{name}` changes twice in this transition; give each state parameter one change"),
            );
            continue;
        }
        resolved.push(Resolved {
            param,
            from: change.from.clone(),
            to: change.to.clone(),
        });
    }
    resolved
}

/// The diagram edges of a transition, by state parameter.
fn edges(
    cx: &Impl<'_>,
    method: &ImplItemFn,
    resolved: &[Resolved],
    else_state: Option<&Type>,
) -> Vec<(usize, Edge)> {
    let label = method.sig.ident.to_string();
    let mut out = Vec::new();
    for change in resolved {
        let starts: Vec<Start> = match as_ident(&change.from) {
            Some(ident) if cx.type_params.contains(ident) => {
                match cx
                    .machine
                    .params
                    .get(change.param)
                    .and_then(|p| p.list.as_ref())
                {
                    Some(list) => list.states.iter().map(|s| Start::State(spell(s))).collect(),
                    None => vec![Start::Any],
                }
            }
            _ => vec![Start::State(spell(&change.from))],
        };
        for start in starts {
            out.push((
                change.param,
                Edge {
                    from: start.clone(),
                    to: spell(&change.to),
                    label: label.clone(),
                },
            ));
            if let Some(state) = else_state {
                out.push((
                    change.param,
                    Edge {
                        from: start,
                        to: spell(state),
                        label: format!("{label} fails"),
                    },
                ));
            }
        }
    }
    out
}

/// The types a transition returns into.
struct Target {
    /// The type of the value after the change.
    new_type: Type,
    /// The error state and the type of the value in it, for a transition with `else`.
    else_target: Option<(Type, Type)>,
    /// Whether a slot left to its default was spelled out in one of the types.
    spelled_default: bool,
}

/// Write the generated method: its full return type and its body.
fn build(
    cx: &Impl<'_>,
    mut method: ImplItemFn,
    kind: &Kind,
    resolved: &[Resolved],
    target: Target,
    self_token: Token![self],
) -> ImplItemFn {
    let Target {
        new_type,
        else_target,
        spelled_default,
    } = target;
    let local = |name: &str| Ident::new(name, Span::mixed_site());
    let result = local("__morphstate_result");
    let error = local("__morphstate_error");
    let data_vars: Vec<Ident> = (0..resolved.len())
        .map(|i| local(&format!("__morphstate_data{i}")))
        .collect();

    // The new data: one state, or a tuple of them for several state parameters.
    let new_states: Vec<&Type> = resolved.iter().map(|r| &r.to).collect();
    let data_type: Type = match new_states.as_slice() {
        [one] => (*one).clone(),
        several => parse_quote!((#(#several),*)),
    };
    // The pattern that takes the new data apart; `_` for a state parameter with no data field.
    let has_field = |param: usize| {
        cx.machine
            .params
            .get(param)
            .and_then(|p| p.data_field)
            .is_some()
    };
    let data_pattern = {
        let parts: Vec<TokenStream> = resolved
            .iter()
            .zip(&data_vars)
            .map(|(r, var)| {
                if has_field(r.param) {
                    quote!(#var)
                } else {
                    quote!(_)
                }
            })
            .collect();
        match parts.as_slice() {
            [one] => one.clone(),
            several => quote!((#(#several),*)),
        }
    };
    let new_data: Vec<(usize, TokenStream)> = resolved
        .iter()
        .zip(&data_vars)
        .map(|(r, var)| (r.param, quote!(#var)))
        .collect();
    let changed: Vec<usize> = resolved.iter().map(|r| r.param).collect();
    let new_value = literal(cx, &new_data, &changed, &self_token);

    let declared = match &method.sig.output {
        ReturnType::Type(_, ty) => (**ty).clone(),
        ReturnType::Default => parse_quote!(_),
    };
    let ok = quote!(::core::result::Result::Ok);
    let err = quote!(::core::result::Result::Err);
    let some = quote!(::core::option::Option::Some);
    let none = quote!(::core::option::Option::None);

    let (closure_type, method_type, finish): (Type, Type, TokenStream) = match kind {
        Kind::Plain => (
            data_type.clone(),
            new_type.clone(),
            quote! {
                let #data_pattern = #result;
                #new_value
            },
        ),
        Kind::Fallible => (
            fill_placeholders(&declared, std::slice::from_ref(&data_type)),
            fill_placeholders(&declared, std::slice::from_ref(&new_type)),
            quote! {
                match #result {
                    #ok(#data_pattern) => #ok(#new_value),
                    #err(#error) => #err(#error),
                }
            },
        ),
        Kind::Recoverable(error_type) => (
            with_arguments(&declared, &[data_type.clone(), (**error_type).clone()]),
            fill_placeholders(&declared, std::slice::from_ref(&new_type)),
            quote! {
                match #result {
                    #ok(#data_pattern) => #ok(#new_value),
                    #err(#error) => #err((#self_token, #error)),
                }
            },
        ),
        Kind::ToErrorState => {
            let (state, target) = match else_target {
                Some(pair) => pair,
                None => (data_type.clone(), new_type.clone()),
            };
            let error_pattern = match resolved.first() {
                Some(r) if has_field(r.param) => quote!(#error),
                _ => quote!(_),
            };
            let failed: Vec<(usize, TokenStream)> =
                resolved.iter().map(|r| (r.param, quote!(#error))).collect();
            let failed_value = literal(cx, &failed, &changed, &self_token);
            (
                fill_placeholders(&declared, &[data_type.clone(), state]),
                fill_placeholders(&declared, &[new_type.clone(), target]),
                quote! {
                    match #result {
                        #ok(#data_pattern) => #ok(#new_value),
                        #err(#error_pattern) => #err(#failed_value),
                    }
                },
            )
        }
        Kind::Optional => (
            fill_placeholders(&declared, std::slice::from_ref(&data_type)),
            fill_placeholders(&declared, std::slice::from_ref(&new_type)),
            quote! {
                match #result {
                    #some(#data_pattern) => #some(#new_value),
                    #none => #none,
                }
            },
        ),
    };

    // A default that the generated type spells out, or that an old state was matched against,
    // resolves where the impl is, which may name another type than where the struct is. The
    // impl's type, with those defaults and old states written where the impl is, must be `Self`,
    // so this fails to compile unless they agree; it also uses the old state's name, which the
    // attribute alone does not.
    let from_default = resolved.iter().any(|r| {
        cx.machine
            .params
            .get(r.param)
            .is_some_and(|p| p.slot >= cx.given.len())
    });
    let default_check = if spelled_default || from_default {
        let old_states: Vec<(usize, &Type)> = resolved
            .iter()
            .filter_map(|r| cx.machine.params.get(r.param).map(|p| (p.slot, &r.from)))
            .collect();
        // A mismatch is reported at the old state matched against a default, or else at the
        // method's name.
        let span = resolved
            .iter()
            .find(|r| {
                cx.machine
                    .params
                    .get(r.param)
                    .is_some_and(|p| p.slot >= cx.given.len())
            })
            .map_or_else(|| method.sig.ident.span(), |r| r.from.span());
        match cx.spelled_through(&old_states) {
            Some(old) => quote_spanned! {span=>
                let _: ::core::marker::PhantomData<Self> = ::core::marker::PhantomData::<#old>;
            },
            None => TokenStream::new(),
        }
    } else {
        TokenStream::new()
    };

    let body = &method.block;
    let call = if method.sig.asyncness.is_some() {
        quote! { (async || -> #closure_type #body)().await }
    } else {
        quote! { (|| -> #closure_type #body)() }
    };
    let block: syn::Block = parse_quote! {{
        #default_check
        let #result = #call;
        #finish
    }};
    method.block = block;
    method.sig.output = parse_quote!(-> #method_type);
    if matches!(kind, Kind::Plain) && !method.attrs.iter().any(|a| a.path().is_ident("must_use")) {
        method.attrs.push(parse_quote!(#[must_use]));
    }
    method
}

impl Impl<'_> {
    /// The impl's type with every argument through the last of `old_states` spelled out,
    /// defaults included, and each slot of `old_states` given its old state as written.
    fn spelled_through(&self, old_states: &[(usize, &Type)]) -> Option<Type> {
        let last = old_states
            .iter()
            .map(|(slot, _)| slot + 1)
            .max()
            .unwrap_or(0);
        let mut args = Vec::new();
        for slot in 0..last.max(self.given.len()) {
            match old_states.iter().find(|(s, _)| *s == slot) {
                Some((_, from)) => args.push(from.to_token_stream()),
                None => args.push(self.argument(slot)?.0),
            }
        }
        let path = &self.struct_path;
        let lifetimes = &self.lifetimes;
        Some(parse_quote!(#path<#(#lifetimes,)* #(#args),*>))
    }
}

/// The struct expression of the new value: the new data in the data fields of the changed state
/// parameters, a new `PhantomData` in each marker field that names one of them, and every
/// other field moved from `self`.
fn literal(
    cx: &Impl<'_>,
    data: &[(usize, TokenStream)],
    changed: &[usize],
    self_token: &Token![self],
) -> TokenStream {
    let fields = cx.machine.fields.iter().map(|field| {
        let member = &field.member;
        let cfgs = &field.cfgs;
        let value = match &field.role {
            Role::Data(param) => match data.iter().find(|(p, _)| p == param) {
                Some((_, value)) => value.clone(),
                None => quote!(#self_token.#member),
            },
            Role::Marker(params) if params.iter().any(|p| changed.contains(p)) => {
                quote!(::core::marker::PhantomData)
            }
            Role::Marker(_) | Role::Plain => quote!(#self_token.#member),
        };
        quote!(#(#cfgs)* #member: #value)
    });
    let path = &cx.struct_path;
    quote!(#path { #(#fields),* })
}

/// The type with the arguments of its last segment replaced: `Result<D, E>` from
/// `Result<_, (Self, E)>`.
fn with_arguments(ty: &Type, args: &[Type]) -> Type {
    let mut ty = bare(ty).clone();
    if let Type::Path(path) = &mut ty {
        if let Some(last) = path.path.segments.last_mut() {
            last.arguments = PathArguments::AngleBracketed(parse_quote!(<#(#args),*>));
        }
    }
    ty
}
