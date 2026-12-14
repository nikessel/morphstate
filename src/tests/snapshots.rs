//! Snapshots of the code each macro generates for each case of the corpus, formatted, so that a
//! change to the generated code shows in review.

use super::corpus::cases;

/// The generated code of every case, one snapshot each.
#[test]
#[expect(
    clippy::disallowed_macros,
    reason = "insta reads the environment of the test run, not of a macro expansion"
)]
fn expansions() {
    for case in cases() {
        let output = case.expand();
        let file: syn::File = syn::parse2(output)
            .unwrap_or_else(|e| panic!("{}: the output is not a list of items: {e}", case.name()));
        insta::assert_snapshot!(case.name(), prettyplease::unparse(&file));
    }
}
