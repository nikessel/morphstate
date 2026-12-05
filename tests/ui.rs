//! Compile-fail and compile-pass tests of the macros, through trybuild.
#[test]
fn ui() {
    let t = trybuild::TestCases::new();
    t.pass("tests/ui/pass/*.rs");
    t.compile_fail("tests/ui/fail/*.rs");
    // The `diagram` option exists only with the `diagrams` feature.
    #[cfg(feature = "diagrams")]
    t.pass("tests/ui/diagrams_on/*.rs");
    #[cfg(not(feature = "diagrams"))]
    t.compile_fail("tests/ui/diagrams_off/*.rs");
}
