# DEV: Development practices

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

How morphstate's own source is written and checked: the practices its developer follows, and the lints that hold each rule of them. What the macros do for an author belongs to the other areas; DEV holds only the rules for the code that does it.

- **Risk:** low
- **May depend on:** [CRATE](../areas/CRATE.md) The crate, [DIAG](../areas/DIAG.md) Compile errors, [MACRO](../areas/MACRO.md) How the macros read code and meet
- **Autonomy:** ceiling autonomous

## Requirements

### <a id="dev-r001"></a>DEV-R001 Lints are turned off only with expect

> morphstate SHALL turn a lint off in its code only with an `#[expect]` attribute, never with `#[allow]`.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-013](../needs.md#need-013) Exceptions say why
- **Cites:** [DEV-D001](../areas/DEV.md#dev-d001) How the code turns a lint off at one place
- **Terms:** `attribute`, `code`, `lint`
- **Implemented in:** `Cargo.toml::lints::clippy::allow_attributes` (autonomous)
- **Enforced in:** analysis: `Cargo.toml::lints::clippy::allow_attributes` (autonomous)

**Summary.**

Clippy's `allow_attributes` flags each `#[allow]`, so an exception that no longer fires shows itself as an unfulfilled `#[expect]`.

### <a id="dev-r002"></a>DEV-R002 Each exception has a reason

> morphstate SHALL give a `reason` in each attribute of its code that turns a lint off.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-013](../needs.md#need-013) Exceptions say why
- **Cites:** [DEV-D001](../areas/DEV.md#dev-d001) How the code turns a lint off at one place
- **Terms:** `attribute`, `code`, `lint`
- **Implemented in:** `Cargo.toml::lints::clippy::allow_attributes_without_reason` (autonomous)
- **Enforced in:** analysis: `Cargo.toml::lints::clippy::allow_attributes_without_reason` (autonomous)

**Summary.**

Clippy's `allow_attributes_without_reason` flags an `#[expect]` or `#[allow]` with no `reason = ".."`.

### <a id="dev-r003"></a>DEV-R003 A reason says something

> morphstate SHALL give no lint exception a reason that is empty, on the list of `bogus_allow_reason`, or the name of a lint it turns off.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-013](../needs.md#need-013) Exceptions say why
- **Cites:** [DEV-D001](../areas/DEV.md#dev-d001) How the code turns a lint off at one place
- **Terms:** `lint`
- **Implemented in:** `src/lib.rs::lints::dev_lints::bogus_allow_reason` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::bogus_allow_reason` (autonomous)

**Summary.**

A reason that says nothing lets an exception pass review unjudged. The shared lint `bogus_allow_reason` flags such reasons; morphstate adds no placeholder to its list.

**Overview.**

The shared lint `bogus_allow_reason` flags a reason that is empty or blank; or, trimmed, lowercased and stripped of end punctuation, is one of `todo`, `fixme`, `tbd`, `n/a`, `na`, `none`, `needed`, `required`, `necessary`, `false positive`, `allowed`, `temporary`, `temp`, `hack`, `ok`, `fine`, `intentional`, `on purpose`, `reason`, `because`; or names one of the attribute's own lints. morphstate adds no word to that list (no `extra_placeholders`). It reads `cfg_attr` at any depth.

### <a id="dev-r004"></a>DEV-R004 An ignored test says why

> morphstate SHALL give each `#[ignore]` on a test a reason that is not blank.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-013](../needs.md#need-013) Exceptions say why
- **Cites:** [DEV-D001](../areas/DEV.md#dev-d001) How the code turns a lint off at one place
- **Implemented in:** `src/lib.rs::lints::dev_lints::ignored_test_without_reason` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::ignored_test_without_reason` (autonomous)

**Summary.**

The shared lint `ignored_test_without_reason` flags a bare `#[ignore]`, or `#[ignore = ".."]` with an empty or blank string, on a function with `#[test]`, `#[<path>::test]`, `#[rstest]` or `#[test_case(..)]`. morphstate has no ignored test.

### <a id="dev-r005"></a>DEV-R005 No error turned into a fallback

> morphstate SHALL turn no `Result` error into a fallback value with `unwrap_or`, `unwrap_or_default` or `unwrap_or_else(\|_\| ..)`, nor with `ok` just before `unwrap_or`, `unwrap_or_default` or `unwrap_or_else`.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-012](../needs.md#need-012) Failures stay visible
- **Cites:** [DEV-D002](../areas/DEV.md#dev-d002) What the code does with an error it does not pass on
- **Implemented in:** `src/lib.rs::lints::dev_lints::silent_error_fallback` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::silent_error_fallback` (autonomous)

**Summary.**

An error swapped for a default hides the failure from the code that should handle it. The shared lint `silent_error_fallback` flags these calls on a `Result`.

**Overview.**

The shared lint `silent_error_fallback` flags `Result::unwrap_or(..)`, `Result::unwrap_or_default()`, `Result::unwrap_or_else(\|_\| ..)` whose closure parameter is `_` or starts with `_`, and `Result::ok()` whose `Option` goes straight into `unwrap_or`, `unwrap_or_default` or `unwrap_or_else`. Nothing on an `Option` is flagged, nor `.ok()` into `?`, `map` or `and_then`.

### <a id="dev-r006"></a>DEV-R006 No must_use value dropped

> morphstate SHALL drop no must_use value with `let _ =`.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-012](../needs.md#need-012) Failures stay visible
- **Cites:** [DEV-D002](../areas/DEV.md#dev-d002) What the code does with an error it does not pass on
- **Terms:** `must_use`
- **Implemented in:** `Cargo.toml::lints::clippy::let_underscore_must_use` (autonomous)
- **Enforced in:** analysis: `Cargo.toml::lints::clippy::let_underscore_must_use` (autonomous)

**Summary.**

Clippy's `let_underscore_must_use` flags `let _ = e;` where `e` has a `#[must_use]` type or comes from a `#[must_use]` function.

### <a id="dev-r007"></a>DEV-R007 No error that is only text

> morphstate SHALL have no function that returns `Result<_, String>` and no variant of an exported error enum whose only field is a `String`.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-012](../needs.md#need-012) Failures stay visible
- **Cites:** [DEV-D003](../areas/DEV.md#dev-d003) The type of an error in the code
- **Terms:** `enum`
- **Implemented in:** `src/lib.rs::lints::dev_lints::string_error` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::string_error` (autonomous)

**Summary.**

An error that is only text cannot be matched, so the caller can only print it. The shared lint `string_error` flags such returns and variants; morphstate exempts no function.

**Overview.**

The shared lint `string_error` flags a function or method whose signature returns `Result<_, String>`, an alias included (trait-impl methods are left to the trait, closures are not checked), and a variant whose only field is a `String` in an exported enum that implements `std::error::Error`. morphstate exempts no function (`exempt_fns` is not set).

### <a id="dev-r008"></a>DEV-R008 No cast that can lose part of a number

> morphstate SHALL use no `as` cast that narrows a number, changes its sign, or turns it between integer and float.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-012](../needs.md#need-012) Failures stay visible
- **Cites:** [DEV-D004](../areas/DEV.md#dev-d004) How the code converts numbers
- **Implemented in:** `src/lib.rs::lints::dev_lints::lossy_as_conversion` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::lossy_as_conversion` (autonomous)

**Summary.**

A cast that narrows, flips sign or crosses between integer and float can change the number without a word. The shared lint `lossy_as_conversion` flags each such `as`.

**Overview.**

The shared lint `lossy_as_conversion`, Clippy's `as_conversions` narrowed, flags each `as` cast but pure coercions, `dyn` targets, widening that keeps the sign on 32- and 64-bit targets, and a fieldless `#[repr(int)]` enum to an integer wide enough for it.

### <a id="dev-r009"></a>DEV-R009 Each test asserts

> morphstate SHALL give each test an assert macro, a call whose name starts with `assert_` or `check_`, an `assert` method, a `trybuild` case, or `#[should_panic]`.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-011](../needs.md#need-011) Tests that can fail
- **Cites:** [DEV-D005](../areas/DEV.md#dev-d005) What a test must do to count as a check
- **Implemented in:** `src/lib.rs::lints::dev_lints::test_without_assertion` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::test_without_assertion` (autonomous)

**Summary.**

A test that asserts nothing passes whatever the code does. The shared lint `test_without_assertion` flags a test with no assertion it can see; morphstate keeps its default prefixes.

**Overview.**

The shared lint `test_without_assertion` flags a test (`#[test]`, `#[<path>::test]`, `#[rstest]`, `#[test_case(..)]`) whose body, closures included and nested items left out, has no macro whose name starts with `assert` or `debug_assert` (also inside another macro), no call to a function or method whose name starts with `assert_` or `check_` (the default `extra_assertion_prefixes`, which morphstate keeps), no `.assert()`, and no `trybuild` `TestCases::new()` with `.pass` or `.compile_fail`. A test with `#[should_panic]` is not flagged; `.unwrap()` and a final `Ok(())` do not count.

### <a id="dev-r010"></a>DEV-R010 A test takes one path

> morphstate SHALL write no `if`, `match` or `let .. else` in the body of a test outside its closures, unless every path but one panics.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-011](../needs.md#need-011) Tests that can fail
- **Cites:** [DEV-D005](../areas/DEV.md#dev-d005) What a test must do to count as a check
- **Terms:** `body`, `closure`, `panic`, `path`
- **Implemented in:** `src/lib.rs::lints::dev_lints::branch_in_test` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::branch_in_test` (autonomous)

**Summary.**

A branch in a test lets one run check less than another, so a pass may skip the claim. The shared lint `branch_in_test` flags branches in a test body.

**Overview.**

The shared lint `branch_in_test` flags an `if`, `if let`, `match` or `let .. else` in a test body, nested blocks included; an `else if` chain once. It leaves closures, nested items such as a helper `fn`, code inside macro calls such as `assert!`, `#[rstest]` case tables, and shapes where every path but one ends in `panic!` or `unreachable!`.

### <a id="dev-r011"></a>DEV-R011 No unsafe token written in a quote

> morphstate SHALL write no `unsafe` token in the input of `quote!`, `quote_spanned!`, `parse_quote!` or `parse_quote_spanned!`.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [CRATE-R003](../areas/CRATE.md#crate-r003) No unsafe code generated
- **Cites:** [DEV-D006](../areas/DEV.md#dev-d006) Where the rules on generated code are checked
- **Terms:** `token`
- **Implemented in:** `src/lib.rs::lints::dev_lints::unsafe_in_quote` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::unsafe_in_quote` (autonomous)

**Summary.**

`unsafe` written in a quote reaches the user's crate unseen, against CRATE-R003. The shared lint `unsafe_in_quote` flags it; the test of CRATE-R003 still checks interpolated tokens.

**Overview.**

The shared lint `unsafe_in_quote` flags each `unsafe` keyword written in the input of those macros, called bare or by a `quote::` or `syn::` path. Interpolations (`#x`) are the caller's tokens and are not checked; nor is the span expression of the `_spanned` forms, `unsafe` in a string, or `r#unsafe`. The test of CRATE-R003 still checks what comes in through interpolation.

### <a id="dev-r012"></a>DEV-R012 Standard library paths in a quote start at ::core

> morphstate SHALL start each path to the standard library that it writes in the input of a quote macro outside test code at `::core`.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [MACRO-R002](../areas/MACRO.md#macro-r002) Generated code names items by absolute path
- **Cites:** [DEV-D006](../areas/DEV.md#dev-d006) Where the rules on generated code are checked
- **Terms:** `code`, `path`, `standard library`
- **Implemented in:** `src/lib.rs::lints::dev_lints::non_absolute_path_in_quote` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::non_absolute_path_in_quote` (autonomous)

**Summary.**

A path to the standard library that does not start at `::core` can resolve to something in the user's crate (MACRO-R002). The shared lint `non_absolute_path_in_quote` flags it.

**Overview.**

The shared lint `non_absolute_path_in_quote` flags, in the input of `quote!`, `quote_spanned!`, `parse_quote!` or `parse_quote_spanned!`, a path whose first segment is `std`, `alloc` or `core` with or without a leading `::`, unless it starts at an allowed root; `dylint.toml` sets `allowed_roots = ["::core"]`. It skips test builds, test functions and items under `#[cfg(test)]`, interpolations, and a quote inside another macro's input.

### <a id="dev-r013"></a>DEV-R013 No bare prelude name in a quote

> morphstate SHALL start no path that it writes in the input of a quote macro outside test code at a bare prelude name.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [MACRO-R002](../areas/MACRO.md#macro-r002) Generated code names items by absolute path
- **Cites:** [DEV-D006](../areas/DEV.md#dev-d006) Where the rules on generated code are checked
- **Terms:** `code`, `path`
- **Implemented in:** `src/lib.rs::lints::dev_lints::non_absolute_path_in_quote` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::non_absolute_path_in_quote` (autonomous)

**Summary.**

A bare prelude name in generated code means the user's item when the user's crate declares one by that name (MACRO-R002). The same lint flags it outside test code.

**Overview.**

The same shared lint `non_absolute_path_in_quote` flags a path whose first segment is a bare prelude name from its list (`Result`, `Ok`, `Err`, `Option`, `Some`, `None`, `Vec`, `String`, `Box`, `Clone`, `Default`, `Iterator`, `PhantomData` and the rest), as a type, bound, constructor, pattern or derive. Only the first segment counts; `self::`, `super::`, `crate::`, `Self`, other crates and the name an item declares are left alone. It skips test code and a quote inside another macro's input.

### <a id="dev-r014"></a>DEV-R014 No error at the call site

> morphstate SHALL pass no direct `Span::call_site()` call as the span of `syn::Error::new`.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [DIAG-R001](../areas/DIAG.md#diag-r001) Errors point at the wrong tokens
- **Cites:** [DEV-D007](../areas/DEV.md#dev-d007) The span of errors and of names the macros make up
- **Terms:** `span`
- **Implemented in:** `src/lib.rs::lints::dev_lints::call_site_error` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::call_site_error` (autonomous)

**Summary.**

An error at the call site points at the macro call, not at the user's tokens that are wrong (DIAG-R001). The shared lint `call_site_error` flags a direct `Span::call_site()`.

**Overview.**

The shared lint `call_site_error` flags `syn::Error::new` whose first argument is written as a direct call to `proc_macro2::Span::call_site()`, or to `proc_macro::Span::call_site()` converted in place. A span in a variable and `Error::new_spanned` are left alone, so the UI tests of DIAG-R001 still check where each error points.

### <a id="dev-r015"></a>DEV-R015 Names the macros make up are mixed-site

> morphstate SHALL pass no direct `Span::call_site()` call as the span of `Ident::new` or as the `span` of `format_ident!`.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 reviewed at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** medium; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [MACRO-R002](../areas/MACRO.md#macro-r002) Generated code names items by absolute path
- **Cites:** [DEV-D007](../areas/DEV.md#dev-d007) The span of errors and of names the macros make up
- **Terms:** `span`
- **Implemented in:** `src/lib.rs::lints::dev_lints::call_site_ident` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::call_site_ident` (autonomous)

**Summary.**

A made-up name at the call site can clash with a user's name and change what generated code means (MACRO-R002). The shared lint `call_site_ident` flags it.

**Overview.**

The shared lint `call_site_ident` flags `proc_macro2::Ident::new` or `proc_macro::Ident::new` whose span argument is a direct `Span::call_site()` call, and `quote::format_ident!(.., span = Span::call_site())`. A name the user calls takes an `#[expect]` that names it. Like MACRO-R002, it keeps generated code from meaning something else in the user's crate: there through a path, here through a name of the macro that clashes with the user's.

### <a id="dev-r016"></a>DEV-R016 Each public item has a doc comment

> morphstate SHALL give each public item a doc comment.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-014](../needs.md#need-014) Documented where declared
- **Cites:** [DEV-D009](../areas/DEV.md#dev-d009) Where public items are documented
- **Terms:** `doc comment`
- **Implemented in:** `Cargo.toml::lints::rust::missing_docs` (autonomous)
- **Enforced in:** analysis: `Cargo.toml::lints::rust::missing_docs` (autonomous)

**Summary.**

The compiler's `missing_docs`, set to deny in `Cargo.toml`, flags each public item with no documentation.

### <a id="dev-r017"></a>DEV-R017 A public function says when it fails

> morphstate SHALL give each public function that returns a `Result` an `# Errors` section in its doc comment.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-014](../needs.md#need-014) Documented where declared
- **Cites:** [DEV-D009](../areas/DEV.md#dev-d009) Where public items are documented
- **Terms:** `doc comment`
- **Implemented in:** `Cargo.toml::lints::clippy::missing_errors_doc` (autonomous)
- **Enforced in:** analysis: `Cargo.toml::lints::clippy::missing_errors_doc` (autonomous)

**Summary.**

Clippy's `missing_errors_doc` flags a public function returning a `Result` with no `# Errors` heading. morphstate's public functions are macros, which return no `Result`.

**Overview.**

Each of morphstate's macros returns a `TokenStream`, so none needs an `# Errors` section today; the lint guards the day a public function returns a `Result`.

### <a id="dev-r018"></a>DEV-R018 A public function says when it panics

> morphstate SHALL give each public function whose body calls `unwrap`, `expect`, `panic!`, `assert!`, `assert_eq!` or `assert_ne!` a `# Panics` section in its doc comment.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-014](../needs.md#need-014) Documented where declared
- **Cites:** [DEV-D009](../areas/DEV.md#dev-d009) Where public items are documented
- **Terms:** `body`, `doc comment`
- **Implemented in:** `Cargo.toml::lints::clippy::missing_panics_doc` (autonomous)
- **Enforced in:** analysis: `Cargo.toml::lints::clippy::missing_panics_doc` (autonomous)

**Summary.**

Clippy's `missing_panics_doc` flags a public function that can panic and has no `# Panics` heading. DIAG-R003 already keeps the macros from panicking.

**Overview.**

Clippy counts `unwrap` and `expect` on an `Option` or a `Result`, and the macros `panic!`, `assert!`, `assert_eq!` and `assert_ne!`; it leaves out code that always runs at compile time, such as a `const` item.

### <a id="dev-r019"></a>DEV-R019 No public field in a newtype

> morphstate SHALL make no field `pub` in an exported struct whose only field is a `String`, a `&str`, an integer or a float.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-08 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-012](../needs.md#need-012) Failures stay visible
- **Cites:** [DEV-D008](../areas/DEV.md#dev-d008) How the code checks its input
- **Terms:** `struct`
- **Implemented in:** `src/lib.rs::lints::dev_lints::public_newtype_field` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::public_newtype_field` (autonomous)

**Summary.**

A newtype says its value is more than any string or number. A public field lets any code build one without its check; the shared lint `public_newtype_field` flags it.

**Overview.**

The lint flags the `pub` field of an exported struct whose only field is a `String`, a `&str`, an integer or a float, as a tuple struct or with a named field; a `pub(crate)` field is left alone. The library exports only its three macros, so it has no such struct. The sample machines that `tests/runtime.rs` and the test crates share have state structs that stand in for a user's plain data, where every value of the field's type is a valid state; those modules `expect` the lint with that reason (DEV-D001).

**Record.**

Added on 2026-12-05 by an agent's autonomous ruling that every shared lint run here holds a requirement.

### <a id="dev-r020"></a>DEV-R020 Deserializing goes through the constructor

> morphstate SHALL derive `Deserialize` on no type that has a constructor returning `Result<Self, _>` or `Option<Self>`, unless the type takes the `serde` attribute `try_from` or `from`.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-08 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-012](../needs.md#need-012) Failures stay visible
- **Cites:** [DEV-D008](../areas/DEV.md#dev-d008) How the code checks its input
- **Terms:** `attribute`
- **Implemented in:** `src/lib.rs::lints::dev_lints::deser_bypasses_constructor` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::deser_bypasses_constructor` (autonomous)

**Summary.**

A derived `Deserialize` fills the fields straight from the input and skips the constructor that checks them. The shared lint `deser_bypasses_constructor` flags that pairing.

**Overview.**

The lint flags a struct or enum that derives `serde::Deserialize` and has an associated function without `self` that returns `Result<Self, E>` (with `E` not `Infallible`) or `Option<Self>`, unless the type carries `#[serde(try_from = "..")]` or `#[serde(from = "..")]`. A written `Deserialize` impl is left alone. morphstate does not depend on serde today, so nothing derives `Deserialize`.

**Record.**

Added on 2026-12-05 by an agent's autonomous ruling that every shared lint run here holds a requirement.

### <a id="dev-r021"></a>DEV-R021 No empty input refused at run time

> IF `dylint.toml` names a type that is never empty, THEN morphstate SHALL refuse no empty `String`, `str`, `Vec` or slice by `is_empty` at run time.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-08 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-012](../needs.md#need-012) Failures stay visible
- **Cites:** [DEV-D008](../areas/DEV.md#dev-d008) How the code checks its input
- **Implemented in:** `src/lib.rs::lints::dev_lints::emptiness_refused_at_runtime` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::emptiness_refused_at_runtime` (autonomous)

**Summary.**

Where a type exists that is never empty, taking it moves the check to where the value is built. The shared lint `emptiness_refused_at_runtime` flags a check repeated later.

**Overview.**

When `non_empty_types` in `dylint.toml` names a type, the lint flags an `if x.is_empty()` on a `String`, `str`, `Vec` or slice whose block holds `return Err(..)`, `return None` or `panic!`. With no type named it flags nothing, and `dylint.toml` names none: morphstate has no such type. The one list that is never empty, a state list, is refused when empty where the attribute is parsed, which is the boundary the lint allows.

**Record.**

Added on 2026-12-05 by an agent's autonomous ruling that every shared lint run here holds a requirement.

### <a id="dev-r022"></a>DEV-R022 No branch on an error message

> morphstate SHALL compare no error message outside test code, by `==`, `!=`, a string method such as `contains`, or a `match` with a string arm.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-08 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-012](../needs.md#need-012) Failures stay visible
- **Cites:** [DEV-D003](../areas/DEV.md#dev-d003) The type of an error in the code
- **Terms:** `code`
- **Implemented in:** `src/lib.rs::lints::dev_lints::error_message_branch` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::error_message_branch` (autonomous)

**Summary.**

A message is for people and changes freely, so code that branches on one breaks when it is reworded. The shared lint `error_message_branch` flags such comparisons.

**Overview.**

Outside test code, the lint flags `==` or `!=` with an error message on either side, `contains`, `starts_with`, `ends_with`, `matches`, `eq` or `ne` called on one, and a `match` on one with a string arm. A message is `e.to_string()`, `e.description()`, `e.message()` or a `format!` that shows `e`, where `e` implements `std::error::Error`. morphstate gathers its `syn::Error` values and reports them (DIAG-D001); it never compares them.

**Record.**

Added on 2026-12-05 by an agent's autonomous ruling that every shared lint run here holds a requirement.

### <a id="dev-r023"></a>DEV-R023 Tests neither sleep nor read the clock

> morphstate SHALL call or name no `std::thread::sleep`, `tokio::time::sleep`, `Instant::now` or `SystemTime::now` in test code.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-08 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [NEED-011](../needs.md#need-011) Tests that can fail
- **Cites:** [DEV-D005](../areas/DEV.md#dev-d005) What a test must do to count as a check
- **Terms:** `code`
- **Implemented in:** `src/lib.rs::lints::dev_lints::real_sleep_in_test` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::real_sleep_in_test` (autonomous)

**Summary.**

A test that sleeps is slow and can fail by chance, and one that reads the clock gets new input on each run. The shared lint `real_sleep_in_test` flags both.

**Overview.**

The lint flags a call to, or a use as a value of, `std::thread::sleep`, `tokio::time::sleep`, `std::time::Instant::now` or `std::time::SystemTime::now` in a `#[test]` function, a `#[cfg(test)]` module or an integration test file. Clippy's `disallowed_methods` list already refuses the two `now` functions in all of morphstate's code (MACRO-R003); this lint adds the sleeps.

**Record.**

Added on 2026-12-05 by an agent's autonomous ruling that every shared lint run here holds a requirement.

### <a id="dev-r024"></a>DEV-R024 Restricted paths stay in their modules

> morphstate SHALL use each path that a rule of `restricted_use` in `dylint.toml` names only inside the modules that the rule allows.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-08 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [MACRO-R003](../areas/MACRO.md#macro-r003) Macros read only their input
- **Cites:** [MACRO-D003](../areas/MACRO.md#macro-d003) What holds the rule that the macros read only their input
- **Terms:** `module`, `path`
- **Implemented in:** `src/lib.rs::lints::dev_lints::restricted_use` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::restricted_use` (autonomous)

**Summary.**

Some paths belong in one module only. The shared lint `restricted_use` applies the rules of `[restricted_use]` in `dylint.toml`, where Clippy's lists cannot allow a module.

**Overview.**

Each rule names paths (a function, a type, or a module with `*`) and the modules that may use them; a use anywhere else is flagged, and so is an allowed module where the rule never fires. `dylint.toml` holds no rule today, so the lint flags nothing: MACRO-D003 refuses files, the environment and the clock in all of morphstate through Clippy, with no module allowed, and calls for a lint of this kind only where Clippy cannot hold a rule.

**Record.**

Added on 2026-12-05 by an agent's autonomous ruling that every shared lint run here holds a requirement.

### <a id="dev-r025"></a>DEV-R025 No hash order in written output

> morphstate SHALL hold no `HashMap` or `HashSet` in a field of a type that implements `Serialize` or `Display`.

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-08 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** patch
- **Lock:** not locked
- **Enforced by:** analysis (no type can keep a shape out of the source code, so a lint finds it in every build)
- **Refines:** [MACRO-R003](../areas/MACRO.md#macro-r003) Macros read only their input
- **Cites:** [MACRO-D003](../areas/MACRO.md#macro-d003) What holds the rule that the macros read only their input
- **Implemented in:** `src/lib.rs::lints::dev_lints::unordered_in_output` (autonomous)
- **Enforced in:** analysis: `src/lib.rs::lints::dev_lints::unordered_in_output` (autonomous)

**Summary.**

A hash container iterates in a new order on each run, so a value written from one differs each time. The shared lint `unordered_in_output` flags it in written types.

**Overview.**

The lint flags a field that holds a `HashMap` or `HashSet`, also inside another type's generic arguments, in a struct or enum that implements `serde::Serialize` or `std::fmt::Display`; for `Serialize` alone a skipped field or one with its own `serialize_with` is left alone. Clippy's `disallowed_types` list already refuses `HashMap`, `HashSet` and `RandomState` in all of morphstate's code, since a macro's output is the same on every run (MACRO-D003); the lint keeps the rule for written types if that list changes.

**Record.**

Added on 2026-12-05 by an agent's autonomous ruling that every shared lint run here holds a requirement.

## Decisions

### <a id="dev-d001"></a>DEV-D001 How the code turns a lint off at one place

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 status at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Terms:** `code`, `lint`

**Summary.**

Every lint of morphstate is deny, so code that breaks one does not build. This decision says how the code makes an exception at one place, and what it must say there (NEED-013).

**Overview.**

Rust has two attributes that turn a lint off: `#[allow]`, which stays whether or not the lint fires, and `#[expect]` (stable since 1.81), which fails the build once the lint stops firing. Either may carry a `reason`. Clippy can deny `allow` itself (`allow_attributes`) and an exception without a reason (`allow_attributes_without_reason`); the shared dev-lints add a check that the reason says something (`bogus_allow_reason`) and that an ignored test says why (`ignored_test_without_reason`). The requirements under this decision state what each of those flags.

**Record.**

Written with the DEV area on 2026-12-05. nikessel's instruction for the three repos that share the lints: every lint is deny, every hit is fixed, and an expect carries a reason. Commit 02426a1 turned morphstate's 15 `allow`s into `expect`s with reasons.

**Question.** How does morphstate's code turn a lint off at one place, and what must it say there?

- **Option** `allow-free`: `#[allow(..)]` where a lint is wrong, with a reason when the writer chooses to give one, as the code had before the shared lints.
  - **Gains:** No friction: an exception is one line and never breaks a later build.
  - **Costs:** An exception without a reason passes review unseen, and it stays after the code that needed it is gone, turning the lint off for code written later.
  - **Shape** (summary):

    ```rust
    #[allow(clippy::too_many_arguments)]
    ```

- **Option** `central-config`: Turn a lint off for the whole crate in `Cargo.toml` or `clippy.toml`, with a comment there, and never at a place in the code.
  - **Gains:** One file lists every exception, so a reviewer sees them all at once.
  - **Costs:** An exception covers every place in the crate, including code written after it, and its reason is far from the code it is about.
  - **Shape** (summary):

    ```toml
    [lints.clippy]
    too_many_arguments = "allow"  # transition::build takes one argument per part
    ```

- **Option** `expect-with-reason`: Only `#[expect(lint, reason = "..")]` at the place, never `#[allow]`; the reason is required and may not be a placeholder; an `#[ignore]` on a test gives its reason too.
  - **Gains:** A reviewer reads why at the place the rule is broken, and an `expect` that no longer fires fails the build, so no exception outlives its cause.
  - **Costs:** Each exception costs a sentence, and a new toolchain whose lint stops firing breaks the build until the `expect` is removed.
  - **Shape** (summary):

    ```rust
    #[expect(clippy::too_many_arguments, reason = "one argument per part of the generated impl, each named at the call")]
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> morphstate's code turns a lint off at one place only with an `#[expect]` that gives a real reason, and each `#[ignore]` gives its reason.

- **Chosen:** `expect-with-reason`. Because: nikessel asked that every lint be `deny`, that the code be fixed at each place a lint finds, and that each `#[expect]` carry a reason.
- **Rejected:** `allow-free`. Because: The shared lints were set up to end exceptions without a reason and stale ones; the code had 9 `#[allow]` attributes without a reason.
- **Rejected:** `central-config`. Because: A rule turned off for one place would be off everywhere, so code written later would break it unseen.
- **Taken on behalf of:** nikessel (high/very_likely, review when event `first-release` fires): It is nikessel's own instruction for the shared lints, applied as written.

</details>

### <a id="dev-d002"></a>DEV-D002 What the code does with an error it does not pass on

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 status at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Terms:** `code`, `must_use`

**Summary.**

Where a call can fail, Rust returns the failure as a value, and the code may drop it in one call: `unwrap_or`, `.ok()`, `let _ =`. This decision says what the code may do with such an error instead (NEED-012).

**Overview.**

The shared lint `silent_error_fallback` flags the calls that turn a `Result`'s error into a fallback value, and Clippy's `let_underscore_must_use` flags a `#[must_use]` value dropped with `let _ =`. A fallback on an `Option` is not an error dropped, so neither lint looks at it. The requirements under this decision state what each flags.

**Record.**

Written with the DEV area on 2026-12-05, from the lint list the three repos agreed and nikessel's instruction that every lint is deny. Commit 79c234c fixed the one hit in morphstate.

**Question.** What may morphstate's code do with an error it does not pass on?

- **Option** `free-fallback`: The code may turn an error into a default where the writer judges it harmless (`unwrap_or`, `unwrap_or_default`, `.ok()`), as the code could before the shared lints.
  - **Gains:** Shorter code at each place where a default is a fine answer.
  - **Costs:** Nothing marks the places where the judgment was wrong: a failed parse becomes zero or empty, and the author sees a wrong expansion with no error.
  - **Shape** (summary):

    ```rust
    index: u32::try_from(index).unwrap_or(u32::MAX),
    ```

- **Option** `handle-or-pass`: An error is passed on with `?`, matched, or reported; it is never turned into a default value unseen, and a `#[must_use]` value is never dropped with `let _ =`.
  - **Gains:** Every failure reaches code that decides what it means, so an input the macros could not read becomes a compile error, not a quiet wrong expansion.
  - **Costs:** Where a default really is the meaning of the failure, the code says so with an `expect` and its reason, or matches the error to show it.
  - **Shape** (summary):

    ```rust
    // count in the type the index takes, so no conversion can fail
    for ((index, field), number) in item.fields.iter().enumerate().zip(0_u32..) { .. }
    ```

- **Option** `review-only`: Leave fallbacks to review: no lint, and a reviewer asks for each one why the error may go.
  - **Gains:** No lint to keep, and no `expect` where a reviewer agrees with the fallback.
  - **Costs:** A review misses what it does not look for, and there is no reviewer but the agent for most of morphstate's code.
  - **Shape** (summary):

    ```text
    (nothing in the code; a review note per fallback)
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> morphstate's code passes on, matches or reports each error, and never turns one into a fallback value or drops a must_use value unseen.

- **Chosen:** `handle-or-pass`. Because: An error dropped inside the macros is a mistake in an author's input that no one is told about (NEED-012, DIAG-D001).
- **Rejected:** `free-fallback`. Because: It leaves the failures this need is about unseen; the code had one such fallback, a tuple field index that would have become `u32::MAX`.
- **Rejected:** `review-only`. Because: A lint finds every such call in every build, which a review cannot promise.
- **Taken on behalf of:** nikessel (high/very_likely, review when event `first-release` fires): nikessel agreed the lint list that holds it, and the code had one fallback to fix.

</details>

### <a id="dev-d003"></a>DEV-D003 The type of an error in the code

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 status at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Terms:** `code`

**Summary.**

A failure inside the macros must reach the code that turns it into a compile error with its place. This decision says what type such an error has (NEED-012).

**Overview.**

morphstate's errors are `syn::Error` values, each with the span of the tokens at fault, gathered as DIAG-D001 lays out. The shared lint `string_error` flags a function that returns `Result<_, String>` and a variant of an exported error enum that holds only a `String`. morphstate lists no function in its `exempt_fns` setting. The code had no such error when the lint came.

**Record.**

Written with the DEV area on 2026-12-05, from the lint list the three repos agreed.

- **Refers to:** [DIAG-D001](../areas/DIAG.md#diag-d001) How the macros report a mistake in their input

**Question.** What type does an error in morphstate's code have?

- **Option** `text`: An error may be a `String` where the caller only prints it.
  - **Gains:** The least code: `format!` at the place of failure, and `?` with `map_err(\|e\| e.to_string())` across library calls.
  - **Costs:** The caller cannot match the error, recover from one case and not another, or keep the source error, and a test can only compare text.
  - **Shape** (summary):

    ```rust
    fn read(item: &ItemStruct) -> Result<Machine, String>
    ```

- **Option** `typed`: An error is a type the caller can match: `syn::Error` for a mistake in the input, or an enum with one variant per case. No function returns `Result<_, String>`, and no variant of an exported error enum holds only a `String`.
  - **Gains:** The caller can tell one failure from another, keep its span, and combine it with others into one compile error (DIAG-D001).
  - **Costs:** A new kind of failure needs a variant or a `syn::Error` with a span, not just a `format!`.
  - **Shape** (summary):

    ```rust
    fn read(item: &ItemStruct) -> syn::Result<Machine>
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> morphstate's code gives each error a type its caller can match, never a bare `String`.

- **Chosen:** `typed`. Because: Every error of the macros ends as a `syn::Error` at the tokens that are wrong, so text alone would lose the place.
- **Rejected:** `text`. Because: Text has no span, so the caller could not put the compile error at the tokens that are wrong.
- **Taken on behalf of:** nikessel (high/very_likely, review when event `first-release` fires): The code already used `syn::Error` everywhere, and nikessel agreed the lint list that holds it.

</details>

### <a id="dev-d004"></a>DEV-D004 How the code converts numbers

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 status at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Terms:** `code`

**Summary.**

An `as` cast between number types never fails: it cuts or rounds the value without a word. This decision says how the code converts numbers instead (NEED-012).

**Overview.**

The shared lint `lossy_as_conversion` is Clippy's `as_conversions` narrowed to the casts that can lose information: narrowing, a change of sign, and integer to float or back. It leaves pure coercions, `dyn` targets, widening that keeps the sign on 32- and 64-bit targets, and a fieldless `#[repr(int)]` enum to a wide enough integer. morphstate had no `as` cast when the lint came.

**Record.**

Written with the DEV area on 2026-12-05, from the lint list the three repos agreed.

**Question.** How does morphstate's code convert a number from one type to another?

- **Option** `all-as-denied`: Deny every `as`, with Clippy's `as_conversions`, lossless ones included.
  - **Gains:** A stock Clippy lint, with no shared lint to keep.
  - **Costs:** A widening that cannot lose a value, such as `u8` to `u32`, needs an `#[expect]` or a rewrite for no gain.
  - **Shape** (summary):

    ```rust
    let wide = byte as u32; // flagged, though no value is lost
    ```

- **Option** `as-cast`: With `as` where the writer judges the value fits.
  - **Gains:** Short, and the usual way in older Rust code.
  - **Costs:** `as` truncates or saturates without a word when the judgment is wrong.
  - **Shape** (summary):

    ```rust
    let index = position as u32;
    ```

- **Option** `from-try-from`: With `From` where no value is lost, and `TryFrom` where one can be, handling its error; never with an `as` cast that can narrow, change the sign, or move between integer and float.
  - **Gains:** A conversion that can lose a value says so in the code, and the loss becomes an error the code must handle.
  - **Costs:** A conversion the writer knows to be safe still needs a `TryFrom` and an answer for its error, or a type that makes it lossless.
  - **Shape** (summary):

    ```rust
    let index = u32::try_from(position)?;
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> morphstate's code converts a number with `From` or `TryFrom`, never with an `as` cast that can lose part of the value.

- **Chosen:** `from-try-from`. Because: A number cut short by a cast is a failure no one sees (NEED-012).
- **Rejected:** `all-as-denied`. Because: It flags casts that lose nothing, so the code would carry exceptions that say nothing about risk.
- **Rejected:** `as-cast`. Because: It hides the loss the rule is about, and the code had no `as` cast to keep.
- **Taken on behalf of:** nikessel (high/very_likely, review when event `first-release` fires): nikessel agreed the lint list that holds it, and the code had no such cast.

</details>

### <a id="dev-d005"></a>DEV-D005 What a test must do to count as a check

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Terms:** `body`, `path`

**Summary.**

Most requirements of morphstate are held by a test. This decision says what a test must do to count as a check (NEED-011).

**Overview.**

The shared lint `test_without_assertion` flags a test whose body has no assertion; it counts `assert*!` and `debug_assert*!` macros, calls whose name starts with `assert_` or `check_` (the default list, which morphstate keeps), `.assert()`, a trybuild `TestCases::new()` with `.pass` or `.compile_fail`, and `#[should_panic]`. The shared lint `branch_in_test` flags an `if`, `if let`, `match` or `let .. else` in a test body, except in closures and helper functions and where every path but one panics. The shared lint `real_sleep_in_test` flags a sleep or a read of the clock in test code, since such a test can pass or fail by chance.

**Record.**

Written with the DEV area on 2026-12-05, from the lint list the three repos agreed. Commit 79c234c made one test assert; commit eac3f04 moved three branches out of tests into helpers or `#[cfg]`.

**Question.** What must each of morphstate's tests do to count as a check?

- **Option** `assert-no-branch`: Each test asserts its claim (an `assert*!` macro, a helper named `assert_` or `check_`, a trybuild case, or `#[should_panic]`), and its body takes one path: no `if`, `match` or `let .. else` unless every path but one panics.
  - **Gains:** A test fails when what it checks breaks, and checks the same thing on every run, so a passing test is evidence for the requirement it holds.
  - **Costs:** A test that must look at a value first moves the look into a helper or an assert, and a test of several cases becomes several tests or a table.
  - **Shape** (summary):

    ```rust
    #[test]
    fn parses_one() {
        assert_eq!(parse("1"), Ok(1));
    }
    ```

- **Option** `assert-only`: Each test asserts something, but may branch.
  - **Gains:** A test may check different cases on different paths without a helper.
  - **Costs:** The path that skips the assert passes in silence: `if let Ok(n) = parse(..) { assert_eq!(n, 1) }` passes when the parse fails.
  - **Shape** (summary):

    ```rust
    if let Ok(n) = parse("1") {
        assert_eq!(n, 1);
    }
    ```

- **Option** `compiles-is-enough`: A test may assert nothing where building and running it is the claim, as some of morphstate's tests did before the shared lints.
  - **Gains:** A test that only shows that some code compiles is one line.
  - **Costs:** It passes whatever the code does short of a panic, so it reads as a check it does not give.
  - **Shape** (summary):

    ```rust
    #[test]
    fn a_state_may_bind_lifetimes_of_its_own() {
        let _ = Holder::<for<'x> fn(&'x u8)>::new;
    }
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> Each test of morphstate asserts its claim, takes one path through its body, and neither sleeps nor reads the real clock.

- **Chosen:** `assert-no-branch`. Because: Most requirements of morphstate are held by a test, and a test that cannot fail holds nothing (NEED-011).
- **Rejected:** `assert-only`. Because: A branch that skips the check is the same failure as a test with no assert, only harder to see.
- **Rejected:** `compiles-is-enough`. Because: A claim that something compiles belongs in a `trybuild` case, which the lint counts; a bare test hid that it checked nothing.
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): nikessel agreed both lints in the list, but the branch rule cost three test rewrites they have not seen.

</details>

### <a id="dev-d006"></a>DEV-D006 Where the rules on generated code are checked

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Terms:** `code`, `lint`

**Summary.**

Two rules on morphstate's generated code, no `unsafe` (CRATE-R003) and absolute paths (MACRO-R002), were held only by tests on expanded samples. Two shared lints now read the `quote!` sources themselves. This decision says how the two kinds of check share the work.

**Overview.**

The shared lint `unsafe_in_quote` flags each `unsafe` keyword written in the input of `quote!`, `quote_spanned!`, `parse_quote!` or `parse_quote_spanned!`. The shared lint `non_absolute_path_in_quote` flags, in the same input, a path that starts at a standard library crate other than an allowed root, or at a bare prelude name such as `Result` or `Vec`; morphstate allows only `::core`. Both leave interpolations (`#x`) alone, since those are the caller's tokens. The path lint runs before macro expansion, so a quote inside another macro's input, as in `vec![quote! { .. }]`, is not checked, and it skips test code, where a quote builds sample input.

**Record.**

Written with the DEV area on 2026-12-05, from the lint list the three repos agreed. The macros had no hit of either lint when they came.

- **Refers to:** [CRATE-R003](../areas/CRATE.md#crate-r003) No unsafe code generated; [MACRO-R002](../areas/MACRO.md#macro-r002) Generated code names items by absolute path

**Question.** Where are the rules on morphstate's generated code checked: on the code the macros write, or on the `quote!` sources that write it?

- **Option** `lint-and-test`: A lint checks the tokens written in each `quote!` call for what can be seen there (no `unsafe`, paths from an allowed root), and the tests on expanded samples stay for what only an expansion shows.
  - **Gains:** A breach is caught in the line that writes it, in every build, without a sample input that reaches that line.
  - **Costs:** The lint sees only tokens written in the quote: what comes in through `#x`, and a quote inside another macro's input, still need the tests.
  - **Shape** (summary):

    ```rust
    quote! { impl ::core::default::Default for #name { .. } }
    ```

- **Option** `lint-only`: Check generated code only with the lints on the `quote!` sources, and drop the expansion tests.
  - **Gains:** One check, with no sample corpus to keep.
  - **Costs:** A breach that comes through an interpolation, or from a quote inside another macro, is never found.
  - **Shape** (summary):

    ```text
    (no test on expansions)
    ```

- **Option** `tests-only`: Check generated code only through expansions of sample input, as morphstate did before: a test compares the `unsafe` tokens of each expansion with its input (CRATE-R003), and the UI samples build with names the user shadows (MACRO-R002).
  - **Gains:** Checks what the user's crate really compiles, interpolations included.
  - **Costs:** A quote that no sample reaches is never checked, and a breach shows up far from the line that wrote it.
  - **Shape** (summary):

    ```rust
    assert_eq!(unsafe_tokens(&expansion), unsafe_tokens(&input));
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> morphstate checks the rules on its generated code both by lints on its `quote!` sources and by tests on expanded samples.

- **Chosen:** `lint-and-test`. Because: It catches a broken rule at the line that writes it, and the tests still cover what the lint cannot see.
- **Rejected:** `lint-only`. Because: The lint cannot see the tokens that come in through `#x`, so the expansion tests still hold part of each rule.
- **Rejected:** `tests-only`. Because: No test would check the code that no sample input reaches.
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): nikessel agreed both lints in the list, and the tests they had before stay.

</details>

### <a id="dev-d007"></a>DEV-D007 The span of errors and of names the macros make up

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 status at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Grounds:** [DIAG-D001](../areas/DIAG.md#diag-d001) How the macros report a mistake in their input
- **Terms:** `span`, `token`

**Summary.**

A span tells rustc where an error points and how a name resolves. This decision says which span morphstate gives the errors it reports and the names it makes up.

**Overview.**

`Span::call_site()` is the span of the whole macro call: an error there points at the attribute, and a name there resolves as if the user had written it. `Span::mixed_site()` resolves local names as `macro_rules!` does, apart from the user's. The shared lint `call_site_error` flags `syn::Error::new` with a span written as a direct `Span::call_site()` call; `call_site_ident` flags `Ident::new` with such a span and `format_ident!` with `span = Span::call_site()`. A span held in a variable is left alone, so the lints catch the shape most often written, not every call-site span.

**Record.**

Written with the DEV area on 2026-12-05, from the lint list the three repos agreed. Commit fc7ca66 moved morphstate's call-site errors to the user's names and its hidden names to `Span::mixed_site()` before the lints came.

- **Refers to:** [DIAG-R001](../areas/DIAG.md#diag-r001) Errors point at the wrong tokens

**Question.** Which span does morphstate give the errors it reports and the names it makes up?

- **Option** `call-site-where-easy`: Use `Span::call_site()` where no better span is at hand, as some of morphstate's errors and names did before the shared lints.
  - **Gains:** No search for a span: an error or a name can be made anywhere.
  - **Costs:** An error at the call site points at the whole attribute, so the author must find the mistake, and a call-site name can clash with the user's own.
  - **Shape** (summary):

    ```rust
    syn::Error::new(Span::call_site(), "expected a struct")
    ```

- **Option** `input-and-mixed-site`: An error takes the span of the input tokens it is about, never `Span::call_site()`; a name the macro makes up takes `Span::mixed_site()`, and the few the user must call by name carry an `#[expect]` that says so.
  - **Gains:** Each error points at the tokens that are wrong (DIAG-R001), and a local name of the macro can neither capture the user's names nor be captured by them.
  - **Costs:** Every error needs tokens to point at, and a name the user calls needs an `#[expect]` with a reason.
  - **Shape** (summary):

    ```rust
    syn::Error::new_spanned(&method.sig.ident, "a transition takes `self` by value");
    let hidden = Ident::new("__morphstate_spent", Span::mixed_site());
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> morphstate gives each error the span of the input tokens it is about, and each name it makes up `Span::mixed_site()` unless the user calls it.

- **Chosen:** `input-and-mixed-site`. Because: It is what DIAG-R001 asks for errors, and `Span::mixed_site()` keeps the names of the macro apart from the user's.
- **Rejected:** `call-site-where-easy`. Because: Errors at the attribute broke DIAG-R001, and four of them had to be fixed.
- **Taken on behalf of:** nikessel (high/very_likely, review when event `first-release` fires): It is what DIAG-R001 already asks, and nikessel agreed the lint list that holds it.

</details>

### <a id="dev-d008"></a>DEV-D008 How the code checks its input

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-08 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Grounds:** [DIAG-D001](../areas/DIAG.md#diag-d001) How the macros report a mistake in their input
- **Terms:** `code`

**Summary.**

"Parse, don't validate" is a broad practice: read input once into types that can hold only valid values. Three shared lints hold the parts of it that a lint can see.

**Overview.**

The three repos agreed that the practice is too broad for one lint: a lint on any `is_*` or `validate*` function returning `bool` was dropped as too imprecise. Three narrower lints hold parts of it, each a requirement here: a newtype with a public field (DEV-R019), a derived `Deserialize` that skips a checking constructor (DEV-R020), and an empty value refused at run time where a type that is never empty exists (DEV-R021). None of their shapes occurs in the library itself; the test crates, whose plain-data states stand in for a user's, expect `public_newtype_field`. DIAG-D001 says how the input readers gather errors.

**Record.**

Written with the DEV area on 2026-12-05, from the lint list the three repos agreed. The three requirements came on 2026-12-05 with an agent's autonomous ruling that every shared lint run here holds one.

- **Refers to:** [DIAG-D001](../areas/DIAG.md#diag-d001) How the macros report a mistake in their input

**Question.** How does morphstate's code check its input: once, into types that hold only valid values, or with checks at each place that uses it?

- **Option** `parse-once`: Parse, don't validate: each macro reads its input once into types (`Machine`, `StateParam`, and a transition's `Spec` and `Kind`) that hold only what passed the checks, and later code takes those types, not the raw tokens; no lint holds it in morphstate.
  - **Gains:** A later stage cannot meet input that skipped a check, and every check sits in one reader, where its errors are gathered (DIAG-D001).
  - **Costs:** Each rule on the input needs a place in a type, and the reader is larger than a pass of checks.
  - **Shape** (summary):

    ```rust
    let machine = Machine::read(..)?; // later stages take `&Machine`
    ```

- **Option** `parse-with-lints`: Parse once, and also deny the three shared lints that hold the practice in the other repos (`deser_bypasses_constructor`, `public_newtype_field`, `emptiness_refused_at_runtime`).
  - **Gains:** The same lints in all three repos, so a later `Deserialize` derive or public newtype in morphstate is caught.
  - **Costs:** Each would be a requirement held by a lint that finds nothing: morphstate has no `serde`, no public newtype and no non-empty type.
  - **Shape** (summary):

    ```rust
    #![cfg_attr(dylint_lib = "dev_lints", deny(public_newtype_field))]
    ```

- **Option** `validate-in-place`: Check the raw `syn` tree where each part is used, with `is_*` or `validate*` functions that return `bool`.
  - **Gains:** Less code up front: each stage checks what it needs.
  - **Costs:** A stage can forget a check, and the same rule is checked, and worded, more than once.
  - **Shape** (summary):

    ```rust
    if !is_state_param(&ty) { return Err(..) }
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> morphstate's code reads each macro input once into types that hold only checked values, and later code takes those types.

- **Chosen:** `parse-once`. Because: The macros already read their input this way, and the three shared lints for it look at shapes morphstate does not have.
- **Rejected:** `parse-with-lints`. Because: A requirement on shapes the crate does not have holds nothing, and the lint can be added if such a shape comes.
- **Rejected:** `validate-in-place`. Because: A check that each stage must repeat is a check a stage can forget.
- **Taken on behalf of:** nikessel (high/likely, review when event `first-release` fires): The lint list records the practice as a decision, and the code already follows it; leaving out the three lints is my own reading.

</details>

### <a id="dev-d009"></a>DEV-D009 Where public items are documented

- **Status:** active since 2026-12-05
- **Last seen by the owner:** never
- **Last write:** 2026-12-05 status at autonomous by claude (claude-opus-5-5) for nikessel
- **Lock-in:** patch
- **Lock:** not locked
- **Terms:** `doc comment`, `panic`

**Summary.**

morphstate's public items are its three macros and one hidden helper the macros call. This decision says where each is documented and what its documentation must say (NEED-014).

**Overview.**

rustc's `missing_docs` flags a public item with no doc comment; Clippy's `missing_errors_doc` and `missing_panics_doc` flag a public function that returns a `Result` with no `# Errors` section, or can panic with no `# Panics` section. The DOC area says what the documentation holds for an author; this decision covers only that each public item has it.

**Record.**

Written with the DEV area on 2026-12-05, from the stock Clippy baseline the three repos share (commit 02426a1).

**Question.** Where is each public item of morphstate documented, and what must its documentation say?

- **Option** `doc-at-item`: Each public item has a doc comment where it is declared, and a public function that returns an error or can panic says when, under `# Errors` or `# Panics`.
  - **Gains:** A reader finds what an item promises at the item, and the compiler refuses a public item with no doc.
  - **Costs:** Every public item needs a doc, including the hidden `__transitions_with` helper the macros call.
  - **Shape** (summary):

    ```rust
    /// Generate the transitions of an impl of a typestate type.
    #[proc_macro_attribute]
    pub fn transitions(attr: TokenStream, item: TokenStream) -> TokenStream
    ```

- **Option** `doc-when-needed`: Document the items the writer judges need it, with no lint.
  - **Gains:** No doc for an item whose name says it all.
  - **Costs:** Nothing marks the public item that was missed.
  - **Shape** (summary):

    ```rust
    pub fn transition(attr: TokenStream, item: TokenStream) -> TokenStream
    ```

- **Option** `separate-file`: Document the public items in the README or a guide, and leave the items without doc comments.
  - **Gains:** One text to read top to bottom, written in the order a reader learns.
  - **Costs:** The text drifts from the code it describes, and `docs.rs` shows the items with no word on them.
  - **Shape** (summary):

    ```text
    README.md: "## The transitions attribute .."
    ```


<details><summary>The choice, which the owner has not seen yet</summary>

> Each public item of morphstate has a doc comment where it is declared, which says when a function fails or panics.

- **Chosen:** `doc-at-item`. Because: Clippy and the compiler hold it in all three crates that share the lints. The documentation of the macros is already where an author reads it.
- **Rejected:** `doc-when-needed`. Because: It leaves to chance which public item has no documentation.
- **Rejected:** `separate-file`. Because: Text far from the item drifts from it, and `docs.rs` shows the item, not the README.
- **Taken on behalf of:** nikessel (high/very_likely, review when event `first-release` fires): It is the stock Clippy baseline nikessel agreed for the three repos.

</details>
