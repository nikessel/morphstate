# Spike: closures, async bodies and unsafe code through a real proc macro

Run by claude (claude-opus-5-5) for nikessel on 2026-11-26, after an independent review of the
spec questioned three facts that the body spike (TRANS-E001) had only checked by hand-written
code. The spike lives outside the repo (`/root/spikes/edition`). It has a proc-macro crate on
edition 2024, built with syn and quote, and three user crates on editions 2018, 2021 and 2024
with the same source. It was built with Rust 1.85.0 (`cargo remote +1.85.0 check`).

Each macro wraps the body of a method `fn place(self) -> Result<Order<Placed>, String>` in a
closure, runs it, then moves the other fields of `self` into the new value. The body moves
`self.stage.address` out of the old state, uses `?`, and has an early `return Err(..)`.

## What a closure captures follows the span of the closure

| Closure tokens | 2018 user crate | 2021 user crate | 2024 user crate |
|---|---|---|---|
| sync closure, tokens at `Span::call_site()` | compiles | compiles | compiles |
| sync closure, tokens spanned by the user's method name | E0382 on `self.note` | compiles | compiles |
| async closure `async \|\| -> T { body }`, tokens at `Span::call_site()` | E0382 on `self.note` | compiles | compiles |

- Whether a closure captures fields one by one (edition 2021 and later) or the whole of `self`
  (edition 2018) follows the edition of the closure's span, not the edition of the user's crate.
  Tokens a proc macro makes at `Span::call_site()` carry the edition of the macro's crate.
- So a sync body may move old data even in a 2018 crate, if the macro makes the closure tokens
  itself. An async body still fails on 2018, since the body's own tokens carry the user's
  edition.
- This corrects the reason TRANS-E001 gave for leaving out edition 2018: it holds for async
  bodies, not for every body.

## Async bodies

- An async closure with a declared return type, `(async || -> Result<Placed, String> { body })()
  .await`, compiles on Rust 1.85 in 2021 and 2024 crates, with `?` and `return` in the body.
- An async block typed by a `let`, `let r: Result<Placed, String> = async { body }.await;`, also
  compiles in this case. It gives the body no declared type of its own, so a body whose `?` needs
  the error type while it is checked may fail to infer. Not tried further.

## Unsafe code from a macro is not linted

- A macro that adds `unsafe { ::core::mem::transmute::<u8, u8>(1) }` at `Span::call_site()`
  compiles in user crates with `#![forbid(unsafe_code)]` on every edition, with no error.
- rustc does not report the `unsafe_code` lint for code that comes from another crate's macro.
  A test crate with `#![forbid(unsafe_code)]` therefore cannot show that the macros add no
  unsafe code; a test must look at the tokens the macros produce.
