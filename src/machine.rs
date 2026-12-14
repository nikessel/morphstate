//! The typestate type as both macros read it: the typestate attribute and the struct under it.
//!
//! `#[typestate]` reads it to generate the struct's items, and the callback behind
//! `#[transitions]` reads the same tokens again, handed over by the struct's hidden macro, to
//! learn the fields, the defaults and the state lists that a transition needs.

use crate::errors::Errors;
use crate::tokens::{as_ident, bare, last_segment, mentions, spell};
use proc_macro2::{Ident, Span, TokenStream, TokenTree};
use syn::parse::{Parse, ParseStream, Parser};
use syn::punctuated::Punctuated;
use syn::{
    Attribute, Expr, Fields, GenericParam, Item, ItemStruct, LitBool, Member, Token, Type,
    Visibility, bracketed,
};

/// A typestate type, read from its attribute and its struct.
pub(crate) struct Machine {
    /// The name of the struct.
    pub(crate) ident: Ident,
    /// The visibility of the struct.
    pub(crate) vis: Visibility,
    /// The state parameters, in the order the attribute names them.
    pub(crate) params: Vec<StateParam>,
    /// The type and const parameters of the struct, in order; lifetimes are not among them.
    pub(crate) slots: Vec<Slot>,
    /// The fields, in order.
    pub(crate) fields: Vec<Field>,
    /// Whether the documentation gets state diagrams: the `diagrams` feature is on and the
    /// attribute does not set `diagram = false`.
    pub(crate) diagram: bool,
}

/// A state parameter, named in the typestate attribute.
pub(crate) struct StateParam {
    /// Its name, as the struct spells it.
    pub(crate) ident: Ident,
    /// Its state list, if it has one.
    pub(crate) list: Option<StateList>,
    /// The position of its slot among the struct's type and const parameters.
    pub(crate) slot: usize,
    /// The index of its data field, if it has one.
    pub(crate) data_field: Option<usize>,
}

/// A state list, as in `S: Stage in [Cart, Placed]`.
pub(crate) struct StateList {
    /// The name of the trait the list generates.
    pub(crate) trait_ident: Ident,
    /// The listed states, in order.
    pub(crate) states: Vec<Type>,
}

/// A type or const parameter of the struct: a place for one argument of the type.
pub(crate) struct Slot {
    /// Its name.
    pub(crate) ident: Ident,
    /// Its default, as the struct spells it, written so that it can stand as an argument.
    pub(crate) default: Option<TokenStream>,
}

/// A field of the struct.
pub(crate) struct Field {
    /// How the field is named in a struct expression: its name, or its index.
    pub(crate) member: Member,
    /// The `cfg` attributes of the field, which its value in a struct expression keeps too.
    pub(crate) cfgs: Vec<Attribute>,
    /// What a change of state does to it.
    pub(crate) role: Role,
}

/// What a change of state does to a field.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Role {
    /// It names no state parameter, and moves unchanged.
    Plain,
    /// Its whole type is the state parameter at this index, so it holds that parameter's data.
    Data(usize),
    /// It is a `PhantomData` naming the state parameters at these indices, and is made anew
    /// when one of them changes.
    Marker(Vec<usize>),
}

/// The typestate attribute's arguments, as written.
struct Args {
    entries: Vec<Entry>,
    diagram: Option<LitBool>,
}

/// One state parameter, as the attribute names it.
struct Entry {
    ident: Ident,
    list: Option<StateList>,
}

impl Args {
    /// Parse the arguments; `diagrams` says whether the `diagrams` feature is on, without which
    /// the attribute takes no option.
    fn parse(input: ParseStream, diagrams: bool) -> syn::Result<Self> {
        let mut entries = Vec::new();
        let mut diagram: Option<LitBool> = None;
        while !input.is_empty() {
            let ident: Ident = input.parse()?;
            if input.peek(Token![=]) && !input.peek(Token![=>]) {
                input.parse::<Token![=]>()?;
                if ident == "diagram" && !diagrams {
                    return Err(syn::Error::new(
                        ident.span(),
                        "`diagram` is an option of the `diagrams` feature of morphstate, which is \
                         off; turn it on where the crate depends on morphstate, as in \
                         `morphstate = { version = \"0.1\", features = [\"diagrams\"] }`, or \
                         remove the option",
                    ));
                }
                if ident != "diagram" {
                    return Err(syn::Error::new(
                        ident.span(),
                        format!(
                            "`{ident}` is not an option of `#[typestate]`. A default for a state \
                             parameter goes on the struct, as in `struct Order<S = Cart>`"
                        ),
                    ));
                }
                let value: LitBool = input.parse()?;
                if diagram.is_some() {
                    return Err(syn::Error::new(
                        ident.span(),
                        "`diagram` is given twice; give it once",
                    ));
                }
                diagram = Some(value);
            } else {
                let list = if input.peek(Token![:]) && !input.peek(Token![::]) {
                    input.parse::<Token![:]>()?;
                    let trait_ident: Ident = input.parse()?;
                    input.parse::<Token![in]>().map_err(|e| {
                        syn::Error::new(
                            e.span(),
                            format!(
                                "expected `in` and the list of states, as in \
                                 `{ident}: {trait_ident} in [Cart, Placed]`"
                            ),
                        )
                    })?;
                    let content;
                    let brackets = bracketed!(content in input);
                    let states: Punctuated<Type, Token![,]> =
                        content.parse_terminated(Type::parse, Token![,])?;
                    if states.is_empty() {
                        return Err(syn::Error::new(
                            brackets.span.join(),
                            "a state list needs at least one state",
                        ));
                    }
                    Some(StateList {
                        trait_ident,
                        states: states.into_iter().collect(),
                    })
                } else {
                    None
                };
                entries.push(Entry { ident, list });
            }
            if !input.is_empty() {
                input.parse::<Token![,]>()?;
            }
        }
        Ok(Args { entries, diagram })
    }

    /// The arguments of an attribute that does not parse, as far as they can be read: the
    /// first name of each comma-separated part that is not an option, with no state list.
    fn names_only(attr: TokenStream) -> Args {
        let mut entries = Vec::new();
        let mut at_start = true;
        let mut tokens = attr.into_iter().peekable();
        while let Some(token) = tokens.next() {
            match token {
                TokenTree::Punct(punct) if punct.as_char() == ',' => at_start = true,
                TokenTree::Ident(ident) if at_start => {
                    at_start = false;
                    let option = matches!(
                        tokens.peek(),
                        Some(TokenTree::Punct(p)) if p.as_char() == '='
                    );
                    let known =
                        ident == "diagram" || entries.iter().any(|e: &Entry| e.ident == ident);
                    if !option && !known {
                        entries.push(Entry { ident, list: None });
                    }
                }
                _ => at_start = false,
            }
        }
        Args {
            entries,
            diagram: None,
        }
    }
}

/// The mistake of a typestate attribute that names no state parameter, reported whatever the
/// item is: at its name, or at the whole item when it is no struct, enum or union.
const UNNAMED: &str = "`#[typestate]` names the struct's state parameters, as in \
                       `#[typestate(S)]` for `struct Order<S>`";

impl Machine {
    /// Read a typestate type from the typestate attribute's arguments and the item under it.
    ///
    /// Every mistake found is reported, together. The struct is given back as parsed, whether
    /// or not it has mistakes, when the item is a struct at all. `diagrams` says whether the
    /// `diagrams` feature is on.
    pub(crate) fn read(
        attr: TokenStream,
        item: TokenStream,
        diagrams: bool,
    ) -> (Option<ItemStruct>, syn::Result<Machine>) {
        let mut errors = Errors::default();
        let parser = |input: ParseStream| Args::parse(input, diagrams);
        // Whether the arguments, read without mistakes, name no state parameter.
        let mut unnamed = false;
        let args = match parser.parse2(attr.clone()) {
            Ok(args) => {
                unnamed = args.entries.is_empty();
                args
            }
            Err(error) => {
                // The names it starts with still let the struct be checked.
                errors.push(error);
                Args::names_only(attr)
            }
        };
        let item = match syn::parse2::<Item>(item) {
            Ok(item) => item,
            Err(error) => return (None, Err(errors.ending_with(error))),
        };
        let item = match item {
            Item::Struct(item) => item,
            Item::Enum(item) => {
                if unnamed {
                    errors.at(&item.ident, UNNAMED);
                }
                let error = syn::Error::new_spanned(
                    item.enum_token,
                    "an enum cannot be a typestate type, since its variants are a state at run \
                     time already; make it a struct, or use the enum as a state",
                );
                return (None, Err(errors.ending_with(error)));
            }
            Item::Union(item) => {
                if unnamed {
                    errors.at(&item.ident, UNNAMED);
                }
                let error = syn::Error::new_spanned(
                    item.union_token,
                    "a union cannot be a typestate type, since moving out of its fields needs \
                     unsafe code; make it a struct",
                );
                return (None, Err(errors.ending_with(error)));
            }
            other => {
                if unnamed {
                    errors.at(&other, UNNAMED);
                }
                let error = syn::Error::new_spanned(
                    other,
                    "`#[typestate]` goes on a struct with fields, as in \
                     `#[typestate(S)] struct Order<S> { stage: S }`",
                );
                return (None, Err(errors.ending_with(error)));
            }
        };
        if unnamed {
            errors.at(&item.ident, UNNAMED);
        }
        if let Fields::Unit = item.fields {
            errors.at(
                &item.ident,
                "a unit struct cannot be a typestate type, since it has no field to hold a \
                 state; add a field, as in `struct Order<S> { stage: S }`",
            );
        }
        let machine = Self::read_struct(&item, args, diagrams, &mut errors);
        match errors.finish() {
            Ok(()) => (Some(item), Ok(machine)),
            Err(error) => (Some(item), Err(error)),
        }
    }

    fn read_struct(item: &ItemStruct, args: Args, diagrams: bool, errors: &mut Errors) -> Machine {
        let mut slots = Vec::new();
        for param in &item.generics.params {
            match param {
                GenericParam::Type(param) => slots.push(Slot {
                    ident: param.ident.clone(),
                    default: param.default.as_ref().map(|(_, ty)| quote::quote!(#ty)),
                }),
                GenericParam::Const(param) => slots.push(Slot {
                    ident: param.ident.clone(),
                    default: param.default.as_ref().map(const_argument),
                }),
                GenericParam::Lifetime(_) => {}
            }
        }

        let mut params: Vec<StateParam> = Vec::new();
        for entry in args.entries {
            if params.iter().any(|p| p.ident == entry.ident) {
                errors.at(
                    &entry.ident,
                    format!(
                        "`{}` is named twice; name each state parameter once",
                        entry.ident
                    ),
                );
                continue;
            }
            let found = item.generics.params.iter().find_map(|param| match param {
                GenericParam::Type(p) if p.ident == entry.ident => Some(true),
                GenericParam::Const(p) if p.ident == entry.ident => Some(false),
                _ => None,
            });
            match found {
                Some(true) => {}
                Some(false) => {
                    errors.at(
                        &entry.ident,
                        format!(
                            "`{}` is a const parameter; a state parameter is a type parameter \
                             of the struct",
                            entry.ident
                        ),
                    );
                    continue;
                }
                None => {
                    errors.at(
                        &entry.ident,
                        format!(
                            "`{}` is not a type parameter of `{}`; a state parameter is a type \
                             parameter of the struct, as the `S` in `struct {}<S>`",
                            entry.ident, item.ident, item.ident
                        ),
                    );
                    continue;
                }
            }
            let slot = slots
                .iter()
                .position(|s| s.ident == entry.ident)
                .unwrap_or_default();
            // The struct's spelling of the name, so that spans point at the struct.
            let ident = slots
                .get(slot)
                .map(|s| s.ident.clone())
                .unwrap_or_else(|| entry.ident.clone());
            params.push(StateParam {
                ident,
                list: entry.list,
                slot,
                data_field: None,
            });
        }

        let names: Vec<Ident> = params.iter().map(|p| p.ident.clone()).collect();
        let mut fields = Vec::new();
        // `number` counts in the type a tuple field's member takes, so no conversion can fail.
        for ((index, field), number) in item.fields.iter().enumerate().zip(0_u32..) {
            let member = match &field.ident {
                Some(ident) => {
                    let mut ident = ident.clone();
                    ident.set_span(Span::call_site());
                    Member::Named(ident)
                }
                None => Member::Unnamed(syn::Index {
                    index: number,
                    span: Span::call_site(),
                }),
            };
            let cfgs = field
                .attrs
                .iter()
                .filter(|a| a.path().is_ident("cfg"))
                .cloned()
                .collect();
            let role = field_role(&field.ty, &names);
            match &role {
                Role::Data(p) => {
                    if let Some(param) = params.get_mut(*p) {
                        if let Some(first) = param.data_field {
                            let first = name_of_field(item, first);
                            errors.at(
                                &field.ty,
                                format!(
                                    "`{}` already has its data field `{first}`; a state \
                                     parameter has one data field, and other fields name it \
                                     only inside `PhantomData`",
                                    param.ident
                                ),
                            );
                        } else {
                            param.data_field = Some(index);
                        }
                    }
                }
                Role::Marker(_) | Role::Plain => {}
            }
            if let Some(mentioned) = rejected_mention(&field.ty, &names) {
                errors.at(
                    &field.ty,
                    format!(
                        "a field may hold the state parameter `{mentioned}` only as its whole \
                         type, as in `stage: {mentioned}`, or inside `PhantomData`; a change of \
                         state cannot rebuild `{}`. To hold optional or several values, put \
                         the `Option` or the collection inside the state type",
                        spell(&field.ty)
                    ),
                );
            }
            fields.push(Field { member, cfgs, role });
        }

        Machine {
            ident: item.ident.clone(),
            vis: item.vis.clone(),
            params,
            slots,
            fields,
            diagram: diagrams && args.diagram.is_none_or(|lit| lit.value),
        }
    }

    /// The state parameter of this name.
    pub(crate) fn param(&self, ident: &Ident) -> Option<usize> {
        self.params.iter().position(|p| p.ident == *ident)
    }

    /// The names of the state parameters, joined for a message: "S, P".
    pub(crate) fn param_names(&self) -> String {
        self.params
            .iter()
            .map(|p| p.ident.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// The role of a field whose type is `ty`, given the names of the state parameters; a field
/// that names one in another way gets [`Role::Plain`] here and an error from
/// [`rejected_mention`].
fn field_role(ty: &Type, names: &[Ident]) -> Role {
    let mentioned = mentions(ty, names);
    if mentioned.is_empty() {
        return Role::Plain;
    }
    if let Some(ident) = as_ident(ty) {
        if let Some(index) = names.iter().position(|n| n == ident) {
            return Role::Data(index);
        }
    }
    if is_phantom(ty) {
        let indices = mentioned
            .iter()
            .filter_map(|m| names.iter().position(|n| n == m))
            .collect();
        return Role::Marker(indices);
    }
    Role::Plain
}

/// The first state parameter a field names in a way that has no role.
fn rejected_mention(ty: &Type, names: &[Ident]) -> Option<Ident> {
    let mentioned = mentions(ty, names);
    let first = mentioned.first()?;
    let is_data = as_ident(ty).is_some_and(|i| names.contains(i));
    if is_data || is_phantom(ty) {
        None
    } else {
        Some(first.clone())
    }
}

/// Whether a type is spelled as a `PhantomData` with arguments. The generated code names
/// `::core::marker::PhantomData` itself, so a type of the same name from elsewhere fails to
/// compile there.
fn is_phantom(ty: &Type) -> bool {
    last_segment(bare(ty)).is_some_and(|s| {
        s.ident == "PhantomData" && matches!(s.arguments, syn::PathArguments::AngleBracketed(_))
    })
}

/// A const parameter's default, written so that it can stand as a generic argument.
fn const_argument((_, expr): &(Token![=], Expr)) -> TokenStream {
    match expr {
        Expr::Lit(_) | Expr::Block(_) => quote::quote!(#expr),
        Expr::Path(path) if path.path.get_ident().is_some() => quote::quote!(#expr),
        other => quote::quote!({ #other }),
    }
}

fn name_of_field(item: &ItemStruct, index: usize) -> String {
    item.fields
        .iter()
        .nth(index)
        .and_then(|f| f.ident.as_ref().map(ToString::to_string))
        .unwrap_or_else(|| index.to_string())
}
