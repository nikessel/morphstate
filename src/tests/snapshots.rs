//! Snapshots of the code each macro generates for each case of the corpus, formatted, so that a
//! change to the generated code shows in review.

use super::corpus::cases;
use syn::visit_mut::VisitMut;
use syn::{Expr, Lit, LitStr, Meta};

/// The generated code of every case, one snapshot each.
#[test]
#[expect(
    clippy::disallowed_macros,
    reason = "insta reads the environment of the test run, not of a macro expansion"
)]
fn expansions() {
    for case in cases() {
        let output = case.expand();
        let mut file: syn::File = syn::parse2(output)
            .unwrap_or_else(|e| panic!("{}: the output is not a list of items: {e}", case.name()));
        ShortScripts.visit_file_mut(&mut file);
        insta::assert_snapshot!(case.name(), prettyplease::unparse(&file));
    }
}

/// Writes the diagram script of a struct's documentation as `..`: it is the same in every
/// expansion, and the diagram tests check it.
struct ShortScripts;

impl VisitMut for ShortScripts {
    fn visit_attribute_mut(&mut self, attr: &mut syn::Attribute) {
        let Meta::NameValue(meta) = &mut attr.meta else {
            return;
        };
        let Expr::Lit(lit) = &mut meta.value else {
            return;
        };
        let Lit::Str(text) = &lit.lit else {
            return;
        };
        let value = text.value();
        if let (Some(start), Some(end)) = (value.find("<script>"), value.find("</script>")) {
            let short = format!(
                "{}<script>..{}",
                value.get(..start).unwrap_or_default(),
                value.get(end..).unwrap_or_default()
            );
            lit.lit = Lit::Str(LitStr::new(&short, text.span()));
        }
    }
}
