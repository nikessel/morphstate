# The previous morphstate, as read from its code

Read from the previous implementation at commit `26fdbba` (22 commits, 2026-11-18 to 2026-11-20,
never published). It is prior art for this spec, not a contract: nothing here is a requirement.

## What it claimed to be for

"Typestate structs whose states carry data: generated type-changing transitions and per-state
impls." A typestate API turns "called in the wrong order" into a compile error. Rust has no
type-changing `..self`, so by hand every transition rebuilds the whole struct; the crate's
README counted 59 hand-written lines against 31 for a three-transition, five-field example.

## Its surface: six attribute macros

- `#[typestate(S, P: Payment in [Unpaid, Paid], erased)]` on a struct with named fields. Each
  listed type parameter is a state dimension. A field of type exactly `S` holds the state's data
  (at most one per dimension), a `PhantomData` field that mentions a dimension is reset on every
  change of it, and any other mention is an error. `T: Trait in [..]` generates a sealed trait
  implemented by the listed states. `erased` generates an enum with one variant per combination
  of states, with `From` and `TryFrom` (capped at 64 variants).
- `#[transitions]` on an inherent impl, and `#[transition(A => B)]` on each method in it. The
  body evaluates to the new state's data; the macro moves every other field across.
- `#[state_trait]`, `#[state_case]` and `#[uses]`: one method whose return type depends on the
  combination of states, through a trait implemented for a tuple of states.
- Every `#[transitions]` impl gets a Mermaid state diagram in its rustdoc, joined into one per
  type by a script (`docs/mermaid.html`) that reads rustdoc's page structure.

## Transition kinds

| Written | Means |
|---|---|
| `-> _` | infallible; returns the struct in the new state |
| `-> Result<_, E>` | fallible, `?` in the body; the old value is lost on error |
| `-> Result<_, (Self, E)>` | recoverable: the unchanged old value comes back with the error |
| `A => B else F` with `-> Result<_, _>` | failure moves the value into the error state `F` |
| `-> Option<_>` | may not happen |
| `async fn` | any of the above, awaited |
| `A => B, X => Y` | changes two dimensions at once; the body evaluates to a tuple |

## Footprint

Generated code uses `::core` only and no `unsafe`, so it builds in `no_std` crates. No runtime
crate. MSRV 1.85 (checked with `cargo check --lib` only). Depends on syn 3.

## Weak points found when reading it

- `#[transitions]` calls hidden helpers `__morphstate_{index}` chosen by the position of a
  generic argument, without knowing which positions are dimensions; a mistake surfaces as a
  confusing "no method" error.
- Types are compared as token strings: `crate::Idle` and `Idle` differ.
- `Result`, `Option`, `PhantomData` and the `transition` attribute are recognised by the last
  path segment only.
- `return` in a body leaves the method for some transition kinds and only an inner closure for
  others.
- `#[uses]` rewrites every type named `Output` in the impl, and no other associated type.
- A missing `#[state_case]` combination is reported where the trait is used, not where the cases
  are declared.
- Sealing is weak inside the defining crate: a child module can name the private module.
- The diagram script depends on rustdoc's HTML structure; node ids can collide.

## Compared with other crates (from its README, read 2026-11-20)

statum (one dimension, runtime introspection, rebuilding from stored rows, builders),
state-shift (several dimensions, marker states without data), typestate (archived; checks
reachability of the whole automaton at compile time), statecraft (trait-based transitions,
recovery into any state). The previous morphstate's claimed niche: several independent
dimensions whose states carry data, failures that hand the value back, and `no_std`.
