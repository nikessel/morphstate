//! Reading types as tokens: how a type is spelled, which names it mentions, and its shape.

use proc_macro2::{Delimiter, Ident, Spacing, TokenStream, TokenTree};
use quote::ToTokens;
use syn::visit::Visit;
use syn::visit_mut::VisitMut;
use syn::{GenericArgument, GenericParam, Item, Path, PathArguments, PathSegment, Type};

/// Where a mistake about a whole item points: the item's name, or the item when it has none.
pub(crate) fn name_of_item(item: &TokenStream) -> TokenStream {
    let name = match syn::parse2::<Item>(item.clone()) {
        Ok(Item::Fn(item)) => Some(item.sig.ident),
        Ok(Item::Struct(item)) => Some(item.ident),
        Ok(Item::Enum(item)) => Some(item.ident),
        Ok(Item::Union(item)) => Some(item.ident),
        Ok(Item::Trait(item)) => Some(item.ident),
        Ok(Item::Type(item)) => Some(item.ident),
        Ok(Item::Mod(item)) => Some(item.ident),
        Ok(Item::Const(item)) => Some(item.ident),
        Ok(Item::Static(item)) => Some(item.ident),
        Ok(_) | Err(_) => None,
    };
    name.map_or_else(|| item.clone(), |name| name.to_token_stream())
}

/// The spelling of tokens: one string per spelling, with spaces only where they read well.
///
/// Two types are the same state when their spellings are equal, so `Cart` and `crate::Cart`
/// differ while `Tagged<u8>` and `Tagged < u8 >` do not.
pub(crate) fn spell(tokens: &impl ToTokens) -> String {
    let mut out = String::new();
    spell_into(tokens.to_token_stream(), &mut out);
    out
}

fn spell_into(stream: TokenStream, out: &mut String) {
    // Whether the last token pushed was a word (an identifier or a literal), and whether it was
    // a punctuation that wants a space after it.
    let mut last_word = false;
    let mut space_next = false;
    // Whether the last token pushed was a `>` that closes generics, as in `for<'x> fn`, after
    // which a word wants a space.
    let mut after_angle = false;
    let mut tokens = stream.into_iter().peekable();
    while let Some(token) = tokens.next() {
        match token {
            TokenTree::Ident(ident) => {
                if last_word || space_next || after_angle {
                    out.push(' ');
                }
                out.push_str(&ident.to_string());
                last_word = true;
                space_next = false;
                after_angle = false;
            }
            TokenTree::Literal(literal) => {
                if last_word || space_next || after_angle {
                    out.push(' ');
                }
                out.push_str(&literal.to_string());
                last_word = true;
                space_next = false;
                after_angle = false;
            }
            TokenTree::Punct(punct) => {
                let c = punct.as_char();
                let joint = punct.spacing() == Spacing::Joint;
                // `->`, `=>`, `=` and `+` read with a space on each side; `,` and `;` with one
                // after.
                let next_is_gt = joint
                    && matches!(tokens.peek(), Some(TokenTree::Punct(p)) if p.as_char() == '>');
                let spaced = matches!(c, '=' | '+') || (c == '-' && next_is_gt);
                if (spaced || space_next) && !out.is_empty() && !out.ends_with(' ') {
                    out.push(' ');
                }
                out.push(c);
                if spaced && next_is_gt {
                    if let Some(TokenTree::Punct(p)) = tokens.next() {
                        out.push(p.as_char());
                    }
                }
                space_next = spaced || matches!(c, ',' | ';');
                after_angle = c == '>' && !spaced;
                // A lifetime's tick joins the name after it.
                last_word = false;
                if c == '\'' {
                    space_next = false;
                }
            }
            TokenTree::Group(group) => {
                let (open, close) = match group.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::Brace => ("{ ", " }"),
                    Delimiter::None => ("", ""),
                };
                if (last_word && group.delimiter() == Delimiter::Brace) || space_next {
                    out.push(' ');
                }
                out.push_str(open);
                spell_into(group.stream(), out);
                out.push_str(close);
                last_word = group.delimiter() == Delimiter::None;
                space_next = false;
                after_angle = false;
            }
        }
    }
}

/// The type inside any parentheses and invisible groups around it.
pub(crate) fn bare(ty: &Type) -> &Type {
    match ty {
        Type::Paren(inner) => bare(&inner.elem),
        Type::Group(inner) => bare(&inner.elem),
        other => other,
    }
}

/// Whether the type is the placeholder `_`.
pub(crate) fn is_placeholder(ty: &Type) -> bool {
    matches!(bare(ty), Type::Infer(_))
}

/// The identifier a type is, when it is one plain identifier such as `S` or `Self`.
pub(crate) fn as_ident(ty: &Type) -> Option<&Ident> {
    match bare(ty) {
        Type::Path(path) if path.qself.is_none() => path.path.get_ident(),
        _ => None,
    }
}

/// The last segment of a type's path, when the type is a path.
pub(crate) fn last_segment(ty: &Type) -> Option<&PathSegment> {
    match bare(ty) {
        Type::Path(path) if path.qself.is_none() => path.path.segments.last(),
        _ => None,
    }
}

/// The generic arguments of the last segment of a type's path, as in the `'a, T, 2` of
/// `Holder<'a, T, 2>`.
pub(crate) fn arguments(ty: &Type) -> Vec<&GenericArgument> {
    match last_segment(ty).map(|s| &s.arguments) {
        Some(PathArguments::AngleBracketed(args)) => args.args.iter().collect(),
        _ => Vec::new(),
    }
}

/// Whether tokens hold an identifier anywhere, inside groups too.
pub(crate) fn names_ident(tokens: &TokenStream, ident: &Ident) -> bool {
    tokens.clone().into_iter().any(|token| match token {
        TokenTree::Ident(found) => found == *ident,
        TokenTree::Group(group) => names_ident(&group.stream(), ident),
        _ => false,
    })
}

/// The type arguments of a path segment, as in the `A, B` of `Result<A, B>`; `None` when the
/// segment has other arguments than types.
pub(crate) fn type_arguments(segment: &PathSegment) -> Option<Vec<&Type>> {
    match &segment.arguments {
        PathArguments::AngleBracketed(args) => args
            .args
            .iter()
            .map(|arg| match arg {
                GenericArgument::Type(ty) => Some(ty),
                _ => None,
            })
            .collect(),
        _ => None,
    }
}

/// The names among `names` that a type mentions as the first segment of a path, such as the
/// `S` in `Option<S>`, `S::Data` or `fn() -> S`.
pub(crate) fn mentions(ty: &Type, names: &[Ident]) -> Vec<Ident> {
    struct Finder<'a> {
        names: &'a [Ident],
        found: Vec<Ident>,
    }
    impl Finder<'_> {
        fn note(&mut self, ident: &Ident) {
            if self.names.contains(ident) && !self.found.contains(ident) {
                self.found.push(ident.clone());
            }
        }
        fn note_tokens(&mut self, tokens: TokenStream) {
            for token in tokens {
                match token {
                    TokenTree::Ident(ident) => self.note(&ident),
                    TokenTree::Group(group) => self.note_tokens(group.stream()),
                    _ => {}
                }
            }
        }
    }
    impl<'ast> Visit<'ast> for Finder<'_> {
        fn visit_type_path(&mut self, node: &'ast syn::TypePath) {
            if node.path.leading_colon.is_none() {
                if let Some(first) = node.path.segments.first() {
                    self.note(&first.ident);
                }
            }
            syn::visit::visit_type_path(self, node);
        }
        fn visit_macro(&mut self, node: &'ast syn::Macro) {
            self.note_tokens(node.tokens.clone());
        }
        fn visit_type(&mut self, node: &'ast Type) {
            if let Type::Verbatim(tokens) = node {
                self.note_tokens(tokens.clone());
            }
            syn::visit::visit_type(self, node);
        }
    }
    let mut finder = Finder {
        names,
        found: Vec::new(),
    };
    finder.visit_type(ty);
    finder.found
}

/// The lifetimes a type names, such as the `'a` of `Borrowed<'a>`, without `'static`, `'_` and
/// the lifetimes that a `for<..>` inside the type binds.
pub(crate) fn lifetimes(ty: &Type) -> Vec<syn::Lifetime> {
    struct Finder {
        found: Vec<syn::Lifetime>,
        bound: Vec<syn::Lifetime>,
    }
    impl Finder {
        fn binding(
            &mut self,
            lifetimes: Option<&syn::BoundLifetimes>,
            visit: impl FnOnce(&mut Self),
        ) {
            let before = self.bound.len();
            if let Some(lifetimes) = lifetimes {
                for param in &lifetimes.lifetimes {
                    if let GenericParam::Lifetime(param) = param {
                        self.bound.push(param.lifetime.clone());
                    }
                }
            }
            visit(self);
            self.bound.truncate(before);
        }
    }
    impl<'ast> Visit<'ast> for Finder {
        fn visit_lifetime(&mut self, node: &'ast syn::Lifetime) {
            let name = node.ident.to_string();
            if name != "static"
                && name != "_"
                && !self.bound.contains(node)
                && !self.found.contains(node)
            {
                self.found.push(node.clone());
            }
        }
        // The `for<'x>` itself names no lifetime of the struct; what it binds is skipped where
        // it is in scope.
        fn visit_bound_lifetimes(&mut self, _: &'ast syn::BoundLifetimes) {}
        fn visit_type_fn_ptr(&mut self, node: &'ast syn::TypeFnPtr) {
            self.binding(node.lifetimes.as_ref(), |finder| {
                syn::visit::visit_type_fn_ptr(finder, node);
            });
        }
        fn visit_trait_bound(&mut self, node: &'ast syn::TraitBound) {
            self.binding(node.lifetimes.as_ref(), |finder| {
                syn::visit::visit_trait_bound(finder, node);
            });
        }
    }
    let mut finder = Finder {
        found: Vec::new(),
        bound: Vec::new(),
    };
    finder.visit_type(ty);
    finder.found
}

/// Name each lifetime that a type elides, each `'_` and each reference with no lifetime, and
/// give the new names in order. Function pointers and `Fn` arguments elide by their own rules,
/// so what is inside them stays.
///
/// An impl's type may elide its lifetimes, as in `impl Holder<'_, T>`, but a method's return
/// type with no reference among its inputs may not, so the type a transition returns needs
/// them named.
pub(crate) fn name_elided_lifetimes(ty: &mut Type) -> Vec<syn::Lifetime> {
    struct Namer(Vec<syn::Lifetime>);
    impl Namer {
        fn fresh(&mut self) -> syn::Lifetime {
            let lifetime = syn::Lifetime::new(
                &format!("'__morphstate_{}", self.0.len()),
                proc_macro2::Span::call_site(),
            );
            self.0.push(lifetime.clone());
            lifetime
        }
    }
    impl VisitMut for Namer {
        fn visit_lifetime_mut(&mut self, node: &mut syn::Lifetime) {
            if node.ident == "_" {
                *node = self.fresh();
            }
        }
        fn visit_type_reference_mut(&mut self, node: &mut syn::TypeReference) {
            if node.lifetime.is_none() {
                node.lifetime = Some(self.fresh());
            }
            syn::visit_mut::visit_type_reference_mut(self, node);
        }
        fn visit_type_fn_ptr_mut(&mut self, _: &mut syn::TypeFnPtr) {}
        fn visit_parenthesized_generic_arguments_mut(
            &mut self,
            _: &mut syn::ParenthesizedGenericArguments,
        ) {
        }
    }
    let mut namer = Namer(Vec::new());
    namer.visit_type_mut(ty);
    namer.0
}

/// A generic argument with each generic parameter of `with` that it names, as a type or as a
/// value, replaced by the argument given for it: `Vec<u8>` from `Vec<T>` with `T` as `u8`.
pub(crate) fn substitute(arg: &TokenStream, with: &[(Ident, TokenStream)]) -> TokenStream {
    struct Substitute<'a>(&'a [(Ident, TokenStream)]);
    impl Substitute<'_> {
        fn replacement(&self, path: &Path) -> Option<TokenStream> {
            let ident = path.get_ident()?;
            self.0
                .iter()
                .find(|(name, _)| name == ident)
                .map(|(_, tokens)| tokens.clone())
        }
    }
    impl VisitMut for Substitute<'_> {
        fn visit_type_mut(&mut self, node: &mut Type) {
            if let Type::Path(path) = node {
                if path.qself.is_none() {
                    if let Some(tokens) = self.replacement(&path.path) {
                        *node = Type::Verbatim(tokens);
                        return;
                    }
                }
            }
            syn::visit_mut::visit_type_mut(self, node);
        }
        fn visit_expr_mut(&mut self, node: &mut syn::Expr) {
            if let syn::Expr::Path(path) = node {
                if path.qself.is_none() {
                    if let Some(tokens) = self.replacement(&path.path) {
                        *node = syn::Expr::Verbatim(tokens);
                        return;
                    }
                }
            }
            syn::visit_mut::visit_expr_mut(self, node);
        }
    }
    match syn::parse2::<GenericArgument>(arg.clone()) {
        Ok(mut parsed) => {
            Substitute(with).visit_generic_argument_mut(&mut parsed);
            parsed.to_token_stream()
        }
        Err(_) => arg.clone(),
    }
}

/// The type with each placeholder `_` replaced in turn by the next of `with`, outermost and
/// leftmost first; a placeholder past the end of `with` is left as it is.
pub(crate) fn fill_placeholders(ty: &Type, with: &[Type]) -> Type {
    struct Filler<'a> {
        with: std::slice::Iter<'a, Type>,
    }
    impl VisitMut for Filler<'_> {
        fn visit_type_mut(&mut self, node: &mut Type) {
            if let Type::Infer(_) = node {
                if let Some(next) = self.with.next() {
                    *node = next.clone();
                }
                return;
            }
            syn::visit_mut::visit_type_mut(self, node);
        }
    }
    let mut ty = ty.clone();
    Filler { with: with.iter() }.visit_type_mut(&mut ty);
    ty
}

/// The path with no arguments on its last segment: `crate::m::Order` for `crate::m::Order<S>`.
pub(crate) fn without_last_arguments(path: &Path) -> Path {
    let mut path = path.clone();
    if let Some(last) = path.segments.last_mut() {
        last.arguments = PathArguments::None;
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    #[test]
    fn spellings_read_like_code() {
        let cases: Vec<(Type, &str)> = vec![
            (parse_quote!(Cart), "Cart"),
            (parse_quote!(crate::Cart), "crate::Cart"),
            (parse_quote!(Tagged<u8>), "Tagged<u8>"),
            (parse_quote!((A, B)), "(A, B)"),
            (parse_quote!(&'a mut str), "&'a mut str"),
            (
                parse_quote!(dyn Fn(u8) -> u8 + Send),
                "dyn Fn(u8) -> u8 + Send",
            ),
            (parse_quote!([u8; 4]), "[u8; 4]"),
            (parse_quote!(Iter<Item = S>), "Iter<Item = S>"),
            (parse_quote!(Big<{ N + 1 }>), "Big<{ N + 1 }>"),
            (parse_quote!(X<'a, A, &B, ::C>), "X<'a, A, &B, ::C>"),
            (parse_quote!(for<'x> fn(&'x u8)), "for<'x> fn(&'x u8)"),
            (parse_quote!(Vec<Vec<u8>>), "Vec<Vec<u8>>"),
            (parse_quote!(<T as Tr>::X), "<T as Tr>::X"),
        ];
        for (ty, spelled) in cases {
            assert_eq!(spell(&ty), spelled);
        }
    }

    #[test]
    fn mentions_find_first_segments_only() {
        let names: Vec<Ident> = vec![parse_quote!(S), parse_quote!(P)];
        let found = |ty: Type| -> Vec<String> {
            mentions(&ty, &names)
                .iter()
                .map(|i| i.to_string())
                .collect()
        };
        assert_eq!(found(parse_quote!(S)), ["S"]);
        assert_eq!(found(parse_quote!(Option<S>)), ["S"]);
        assert_eq!(found(parse_quote!(fn() -> (P, S))), ["P", "S"]);
        assert_eq!(found(parse_quote!(S::Data)), ["S"]);
        assert!(found(parse_quote!(m::S)).is_empty());
        assert!(found(parse_quote!(::S)).is_empty());
        assert!(found(parse_quote!(&'S u8)).is_empty());
        assert_eq!(found(parse_quote!(ty!(S))), ["S"]);
    }

    #[test]
    fn lifetimes_bound_inside_the_type_are_not_the_structs() {
        let found = |ty: Type| -> Vec<String> { lifetimes(&ty).iter().map(spell).collect() };
        assert_eq!(found(parse_quote!(Borrowed<'a>)), ["'a"]);
        assert!(found(parse_quote!(for<'x> fn(&'x u8))).is_empty());
        assert_eq!(found(parse_quote!(for<'x> fn(&'x u8, &'a u8))), ["'a"]);
        assert!(found(parse_quote!(Box<dyn for<'x> Fn(&'x u8)>)).is_empty());
        assert_eq!(found(parse_quote!((for<'x> fn(&'x u8), &'x u8))), ["'x"]);
    }

    #[test]
    fn elided_lifetimes_get_names() {
        let mut ty: Type = parse_quote!(Holder<'_, &u8, &'a str, fn(&u8), Borrowed<'_>>);
        let named = name_elided_lifetimes(&mut ty);
        assert_eq!(named.len(), 3);
        assert_eq!(
            spell(&ty),
            "Holder<'__morphstate_0, &'__morphstate_1 u8, &'a str, fn(&u8), \
             Borrowed<'__morphstate_2>>"
        );
    }

    #[test]
    fn defaults_name_the_given_arguments() {
        let with: Vec<(Ident, TokenStream)> = vec![
            (parse_quote!(T), quote::quote!(u8)),
            (parse_quote!(N), quote::quote!(2)),
        ];
        let substituted = |arg: TokenStream| spell(&substitute(&arg, &with));
        assert_eq!(substituted(quote::quote!(T)), "u8");
        assert_eq!(substituted(quote::quote!(Vec<T>)), "Vec<u8>");
        assert_eq!(substituted(quote::quote!([T; N])), "[u8; 2]");
        assert_eq!(substituted(quote::quote!(N)), "2");
        assert_eq!(substituted(quote::quote!({ N + 1 })), "{ 2 + 1 }");
        assert_eq!(substituted(quote::quote!(m::T)), "m::T");
    }

    #[test]
    fn placeholders_fill_in_order() {
        let ty: Type = parse_quote!(Result<_, _>);
        let with: Vec<Type> = vec![parse_quote!(A), parse_quote!(B)];
        assert_eq!(spell(&fill_placeholders(&ty, &with)), "Result<A, B>");
        let ty: Type = parse_quote!(Option<_>);
        assert_eq!(spell(&fill_placeholders(&ty, &with)), "Option<A>");
    }
}
