# Session 1: needs and non-goals, as nikessel put them (2026-11-23)

Written at `options:human_first`: nikessel answered before any options were shown. This is a
summary of what they said, not a transcript.

## Who it is for

Any author who wants a typestate API: to make invalid states impossible to represent and lean on
the compiler as much as possible, up to complex state transitions. It works as a basic typestate
builder too.

## What it gives that others lack

What nikessel found lacking in their own research: states that hold the data that exists only in
that state, not only marker types. That removes optional fields on a shared struct, where nobody
can tell when the option is set. In a given state the author knows which data they have, the
compiler enforces it, and the code and the API it gives callers are cleaner.

Writing a typestate API by hand is not painful, especially with AI writing code. The value is
convenience, not owning the generated code, and a clean API. Users may also find something they
did not know could be done: most typestate examples use markers only.

The generated state diagrams help people understand the code, which matters more now that more
code is written by AI.

## Risk

A bug in a proc macro shows at compile time. nikessel first held that this makes it easy to
spot; after discussion they agreed the risk is code that compiles when it should not, since
nobody writes the invalid call. Compile-fail tests are how that risk is held, and the spec says so.

## Footprint

It should run on bare metal: all its work is at compile time, so it should suit an IoT device as
well as a server. A crate that uses it should gain no cost at run time; the typestate pattern is
a zero-cost abstraction.

## Not for

Builders that check fields (bon, typed-builder) do that well; a builder can be the data inside a
state. morphstate is for state machine flow, where the state a step ends in decides what the
next step can do. Agreed non-goals: a run-time state machine, graph reachability checks,
inspecting the graph at run time, rebuilding typed values from stored rows, traits generic over
transitions, and enums as the typestate type. Tuple structs are to be supported.

## Core dimensions

Almost none apply to a compile-time macro. Malformed input is included; process crash, CPU load
and memory pressure are excluded as not a priority; clock jump, full disk, power loss and
contention are excluded since the macros read no clock and no files and keep no state.

## Context left out of the spec

morphstate is expected to see little use; it is published in case someone needs it, and it is
the first pilot of a rewrite with toulmin.

## Review of the needs

- Optional fields are not banned: a state may hold an `Option`. A need says what the library
  does, not what it avoids.
- "Move" has its Rust meaning in this spec: ownership passes and the old binding can not be used.
  Changing state moves the other fields into the new value; nothing is copied or cloned.
- A transition moves the value by default. An author who needs to keep the old value clones or
  copies it before the call, which is one line, so the library gives no help for it.
- No cost at run time is not a need of the library: what the generated code costs at run time
  is the work of the Rust compiler. The need is only that a crate without the standard library
  can use it.
- The library accepts all code an author gives it, unsafe code included. The need for no unsafe
  code is not a limit on the crates of its users. It has two parts:
  - the library itself holds no unsafe code;
  - the macros add no unsafe code of their own. Their output holds unsafe code only where the
    author wrote unsafe code in their input, so input with none gives output with none.
- The rule that the macros read only the code they are given is enforced by stock Clippy if
  Clippy can (its `disallowed_methods` lint, set up in `clippy.toml`), and by a dylint lint
  only if it can not.
