# TRANS: Transitions

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

The methods that change the state of a value: how an author declares them, what their bodies mean, and what each kind returns.

- **Risk:** high
- **May depend on:** [CRATE](../areas/CRATE.md) The crate, [MACRO](../areas/MACRO.md) How the macros read code and meet, [TYPE](../areas/TYPE.md) The typestate type
- **Autonomy:** default autonomous, ceiling autonomous

## Reports

### <a id="trans-e001"></a>TRANS-E001 Spike: running a transition body in a closure

[body-closure-spike.md](../../areas/TRANS/reports/body-closure-spike.md)

- **Status:** proposed since 2026-11-26
- **Last write:** 2026-11-26 created at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Grade:** high/very_likely, review when event `first-release` fires
- **Content reviewed at:** `dd525a8200cf`

## Retired

- <a id="trans-s001"></a>TRANS-S001 Run a transition body in a closure: retired 2026-11-26 (finished)
