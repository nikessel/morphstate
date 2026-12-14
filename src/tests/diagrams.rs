//! The state diagrams in the documentation that the corpus generates.

use super::corpus::{Case, cases, cases_of};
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
    assert!(
        !docs.contains(": items"),
        "a method that is no transition has no edge"
    );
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
    let strukt: syn::ItemStruct = syn::parse_quote!(
        pub struct Task<S> {
            pub stage: S,
        }
    );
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

/// A struct that keeps the diagrams off, with an impl of transitions.
const DIAGRAM_FALSE: &str = "
    #[typestate(D: DoorState in [Open, Closed], diagram = false)]
    pub struct Door<D> {
        pub state: D,
    }

    #[transitions]
    impl Door<Closed> {
        #[transition(Closed => Open)]
        pub fn open(self) -> _ {
            Open
        }
    }
";

#[test]
fn diagram_false_turns_off_the_diagrams_and_the_script() {
    let cases = cases_of(DIAGRAM_FALSE);
    assert_eq!(cases.len(), 2);
    for case in cases {
        let docs = docs(case.expand());
        assert!(!docs.contains("mermaid"), "{}", case.name());
        assert!(!docs.contains("<script>"), "{}", case.name());
    }
}

#[test]
fn without_the_feature_the_diagram_option_is_an_error() {
    for value in ["false", "true"] {
        let attr: TokenStream = format!("S, diagram = {value}").parse().unwrap();
        let item: TokenStream = "pub struct Order<S> { pub stage: S }".parse().unwrap();
        let off = crate::typestate::expand(attr.clone(), item.clone(), false).to_string();
        assert!(off.contains("compile_error"), "{off}");
        assert!(
            off.contains("`diagram` is an option of the `diagrams` feature"),
            "{off}"
        );
        let on = crate::typestate::expand(attr, item, true).to_string();
        assert!(!on.contains("compile_error"), "{on}");
    }
}

#[test]
fn an_unknown_option_reads_the_same_with_the_feature_on_or_off() {
    let attr: TokenStream = "S, colour = 1".parse().unwrap();
    let item: TokenStream = "pub struct Order<S> { pub stage: S }".parse().unwrap();
    let off = crate::typestate::expand(attr.clone(), item.clone(), false).to_string();
    let on = crate::typestate::expand(attr, item, true).to_string();
    assert!(
        off.contains("`colour` is not an option of `#[typestate]`"),
        "{off}"
    );
    assert!(!off.contains("diagram"), "{off}");
    assert_eq!(off, on);
}

#[test]
fn without_the_feature_no_case_gets_a_diagram_or_the_script() {
    for case in cases() {
        let docs = docs(case.expand_diagrams(false));
        assert!(!docs.contains("mermaid"), "{}", case.name());
        assert!(!docs.contains("<script>"), "{}", case.name());
    }
}

/// The manifest, whose features say what is on by default.
#[expect(
    clippy::disallowed_macros,
    reason = "the test reads the manifest at build time; the macros read nothing"
)]
const MANIFEST: &str = include_str!("../../Cargo.toml");

#[test]
fn the_feature_is_off_by_default() {
    let features = MANIFEST
        .split("\n[features]\n")
        .nth(1)
        .and_then(|rest| rest.split("\n[").next());
    let features = features.unwrap_or_default();
    assert!(
        features.lines().any(|l| l.starts_with("diagrams = []")),
        "{features}"
    );
    let on = on_by_default(features);
    assert!(!on.iter().any(|name| name.contains("diagrams")), "{on:?}");
}

/// The features `default` turns on, followed through every feature each one turns on, given the
/// `[features]` table of a manifest.
fn on_by_default(features: &str) -> Vec<String> {
    let turns_on = |name: &str| -> Vec<String> {
        let line = features
            .lines()
            .find(|l| l.split('=').next().unwrap().trim() == name);
        let list = line
            .and_then(|l| l.split_once('='))
            .map_or("", |(_, list)| list);
        list.split('"')
            .skip(1)
            .step_by(2)
            .map(String::from)
            .collect()
    };
    let (mut on, mut next) = (Vec::new(), turns_on("default"));
    while let Some(name) = next.pop() {
        if !on.contains(&name) {
            next.extend(turns_on(&name));
            on.push(name);
        }
    }
    on
}

#[test]
fn the_macros_take_the_feature_from_cargo() {
    assert_eq!(crate::DIAGRAMS, cfg!(feature = "diagrams"));
    for call in [
        "const DIAGRAMS: bool = cfg!(feature = \"diagrams\");",
        "typestate::expand(attr.into(), item.into(), DIAGRAMS)",
        "transitions::expand_with(input.into(), DIAGRAMS)",
    ] {
        assert_eq!(LIB.matches(call).count(), 1, "{call}");
    }
}

/// The crate documentation, whose first example the documentation draws.
#[expect(
    clippy::disallowed_macros,
    reason = "the test reads the crate documentation at build time; the macros read nothing"
)]
const LIB: &str = include_str!("../lib.rs");

/// The README, the front page of the crate on crates.io.
#[expect(
    clippy::disallowed_macros,
    reason = "the test reads the README at build time; the macros read nothing"
)]
const README: &str = include_str!("../../README.md");

/// The diagram that the crate documentation shows.
#[expect(
    clippy::disallowed_macros,
    reason = "the test reads the crate documentation at build time; the macros read nothing"
)]
const EXAMPLE_DIAGRAM: &str = include_str!("../example_diagram.md");

/// The items of the first example of the crate documentation, as source.
fn first_example() -> String {
    let code: Vec<&str> = LIB
        .lines()
        .filter_map(|l| l.strip_prefix("//! ").or_else(|| l.strip_prefix("//!")))
        .skip_while(|l| *l != "```")
        .skip(1)
        .take_while(|l| *l != "```")
        .collect();
    let body: syn::Block = syn::parse_str(&format!("{{ {} }}", code.join("\n"))).unwrap();
    body.stmts
        .iter()
        .filter_map(|stmt| match stmt {
            syn::Stmt::Item(item) => Some(quote::ToTokens::to_token_stream(item).to_string()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The blocks of one state parameter joined into one, as the script joins them: each line
/// once, in the order first seen.
fn joined(docs: &[String], type_name: &str, param: &str) -> String {
    let marker = format!("%% morphstate {type_name} {param}");
    let mut lines: Vec<&str> = Vec::new();
    for doc in docs {
        for block in doc.split("```mermaid\n").skip(1) {
            let block = block.split("```").next().unwrap_or_default();
            if !block.contains(&marker) {
                continue;
            }
            for line in block.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed == "stateDiagram-v2" || trimmed.starts_with("%%") {
                    continue;
                }
                if !lines.contains(&line) {
                    lines.push(line);
                }
            }
        }
    }
    format!(
        "```mermaid\nstateDiagram-v2\n    {marker}\n{}\n```\n",
        lines.join("\n")
    )
}

#[test]
fn the_crate_documentation_draws_the_diagram_of_its_first_example() {
    let docs: Vec<String> = cases_of(&first_example())
        .iter()
        .map(|case| docs(case.expand()))
        .collect();
    let expected = format!(
        "{}\n{}",
        joined(&docs, "Order", "S"),
        crate::diagram::script_doc().trim_start()
    );
    assert!(
        expected.contains("s_Cart --> s_Placed: place"),
        "{expected}"
    );
    assert!(
        EXAMPLE_DIAGRAM == expected,
        "src/example_diagram.md is out of date; it should read:\n=====\n{expected}=====\n"
    );
}

#[test]
fn the_readme_draws_the_diagram_of_the_same_first_example() {
    let readme: Vec<&str> = README
        .lines()
        .skip_while(|l| *l != "```rust")
        .skip(1)
        .take_while(|l| *l != "```")
        .collect();
    let lib: Vec<&str> = LIB
        .lines()
        .filter_map(|l| l.strip_prefix("//! ").or_else(|| l.strip_prefix("//!")))
        .skip_while(|l| *l != "```")
        .skip(1)
        .take_while(|l| *l != "```")
        .collect();
    assert_eq!(
        readme, lib,
        "the README starts with the first example of the crate documentation"
    );
    let docs: Vec<String> = cases_of(&first_example())
        .iter()
        .map(|case| docs(case.expand()))
        .collect();
    let expected = joined(&docs, "Order", "S");
    assert!(
        README.contains(&expected),
        "README.md should draw the first example as:\n=====\n{expected}=====\n"
    );
}
