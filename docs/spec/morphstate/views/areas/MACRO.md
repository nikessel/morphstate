# MACRO: How the macros read code and meet

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

How the macros read the code they are given, and how the macro on an impl learns the struct it belongs to; not what the generated methods do.

- **Risk:** medium
- **May depend on:** [CRATE](../areas/CRATE.md) The crate
- **Autonomy:** default autonomous, ceiling autonomous

## Reports

### <a id="macro-e001"></a>MACRO-E001 Spike: linking an impl to its struct through the macro namespace

[namespace-link-spike.md](../../areas/MACRO/reports/namespace-link-spike.md)

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Grade:** high/very_likely, review when event `first-release` fires
- **Content reviewed at:** `6d05f47a38a8`

## Retired

- <a id="macro-s001"></a>MACRO-S001 Link an impl to its struct through the macro namespace: retired 2026-11-26 (finished)
