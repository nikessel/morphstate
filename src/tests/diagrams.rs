//! The state diagrams in the documentation that the corpus generates.

use super::corpus::{Case, cases};
use proc_macro2::TokenStream;
use syn::visit::Visit;
use syn::{Expr, Lit, Meta};

/// The documentation text that an expansion holds, every doc attribute joined.
fn docs(output: TokenStream) -> String {
    struct Docs(String);
    impl<'ast> Visit<'ast> for Docs {
        fn visit_attribute(&mut self, attr: &'ast syn::Attribute) {
            if let Meta::NameValue(meta) = &attr.meta {
                if let Expr::Lit(lit) = &meta.value {
                    if let Lit::Str(text) = &lit.lit {
                        self.0.push_str(&text.value());
                        self.0.push('\n');
                    }
                }
            }
        }
    }
    let file: syn::File = syn::parse2(output).unwrap();
    let mut docs = Docs(String::new());
    docs.visit_file(&file);
    docs.0
}

/// The documentation of the case of this name.
fn docs_of(name: &str) -> String {
    let case = cases().into_iter().find(|c| c.name() == name).unwrap();
    docs(case.expand())
}

#[test]
fn each_transitions_impl_gets_a_diagram_for_each_parameter_it_changes() {
    let docs = docs_of("transitions_Order_4");
    assert!(docs.contains("```mermaid\nstateDiagram-v2\n    %% morphstate Order S\n"));
    assert!(docs.contains("```mermaid\nstateDiagram-v2\n    %% morphstate Order P\n"));
    assert!(docs.contains("    s_Cart --> s_Placed: checkout\n"));
    assert!(docs.contains("    s_Unpaid --> s_Paid: checkout\n"));
}

#[test]
fn edges_carry_the_name_of_their_transition() {
    let docs = docs_of("transitions_Order_1");
    assert!(docs.contains("    state \"Cart\" as s_Cart\n"));
    assert!(docs.contains("    s_Cart --> s_Placed: place\n"));
    assert!(docs.contains("    s_Cart --> s_Placed: try_place\n"));
    assert!(!docs.contains(": items"), "a method that is no transition has no edge");
}

#[test]
fn edges_to_an_error_state_are_marked_as_failures() {
    let docs = docs_of("transitions_Parcel_1");
    assert!(docs.contains("    s_Sent --> s_Delivered: deliver\n"));
    assert!(docs.contains("    s_Sent --> s_Lost: deliver fails\n"));
}

#[test]
fn a_transition_from_a_listed_parameter_starts_at_each_listed_state() {
    let docs = docs_of("transitions_Order_5");
    for state in ["Cart", "Placed", "Shipped", "Cancelled"] {
        assert!(docs.contains(&format!("    s_{state} --> s_Cancelled: cancel\n")));
    }
    assert!(!docs.contains("any state"));
}

#[test]
fn a_transition_from_a_parameter_without_a_list_starts_at_any_state() {
    let strukt: syn::ItemStruct = syn::parse_quote!(pub struct Task<S> { pub stage: S });
    let item: syn::ItemImpl = syn::parse_quote! {
        impl<S> Task<S> {
            #[transition(S => Done)]
            pub fn finish(self) -> _ { Done }
        }
    };
    let case = Case::Transitions {
        name: "any".to_owned(),
        attr: quote::quote!(S),
        strukt: quote::ToTokens::to_token_stream(&strukt),
        item: quote::ToTokens::to_token_stream(&item),
    };
    let docs = docs(case.expand());
    assert!(docs.contains("    state \"any state\" as any\n"));
    assert!(docs.contains("    any --> s_Done: finish\n"));
}

#[test]
fn states_of_any_spelling_get_node_ids_of_their_own() {
    let docs = docs_of("transitions_Holder_2");
    assert!(docs.contains("    state \"Tagged<u8>\" as s_Tagged_3c_u8_3e_\n"));
    assert!(docs.contains("    state \"Borrowed<'a>\" as s_Borrowed_3c__27_a_3e_\n"));
}

#[test]
fn the_struct_gets_the_script_that_joins_the_diagrams() {
    let docs = docs_of("typestate_Order");
    assert!(docs.contains("<div class=\"morphstate-diagrams\" data-type=\"Order\"></div>"));
    assert!(docs.contains("<script>"));
    assert!(docs.contains("integrity = \"sha384-"));
}

#[test]
fn diagram_false_turns_off_the_diagrams_and_the_script() {
    assert!(!docs_of("typestate_Door").contains("<script>"));
    assert!(!docs_of("transitions_Door_1").contains("mermaid"));
    assert!(!docs_of("transitions_Door_2").contains("mermaid"));
}
