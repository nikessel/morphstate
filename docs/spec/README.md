# The morphstate spec

morphstate is built spec-first. This directory holds its spec: what it must do and why, kept
with the spec tool spottor and checked against the code.

- **Needs** say what its users need; **non-goals** say what it will not do.
- Each **area** (`CRATE`, `TYPE`, `TRANS`, `MACRO`, `DIAG`, `DOC`, `DEV`) holds the
  **decisions** taken, with the options weighed and why one won, and the **requirements**
  that follow from them. **Reports** hold the evidence, such as spikes.
- Every requirement is anchored to the code that implements it and to what enforces it (a
  test, a lint, or the type system); `morphstate/code.json` records each anchor, and
  `morphstate/views/trace.md` lists them by requirement.

The files under `morphstate/` are JSON for the tool. To read the spec, start at
[`morphstate/views/index.md`](morphstate/views/index.md): the views are the same spec rendered
as Markdown, one page per area, plus the decisions, needs and the trace from requirement to code.

The views are committed so that they can be read on GitHub. spottor writes a `.gitignore` that
ignores them, so after a change to the spec, render them again and add them by force:

```sh
spottor render
git add -f docs/spec/morphstate/views
```
