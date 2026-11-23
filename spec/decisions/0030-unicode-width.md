# 0030: The crate unicode-width

Status: accepted, 2026-11-22.

## Context

The line editor puts the terminal cursor by display columns (0009). A CJK character or an emoji takes
two columns, a combining mark none. A table of widths by hand would go out of date with each Unicode
version.

## Decision

- `psh-editor` depends on `unicode-width`, with its default features. It gives the width of a `char`
  by UAX #11.
- Licenses: MIT or Apache-2.0, so `make deny` passes. It has no dependency of its own that we use.
- `nix` gets the features `poll` and `signal` in `psh-editor`: `poll` for the ESC time limit, `signal`
  for the `SIGWINCH` handler. They add no crate.

## Consequences

- One source for the widths. A terminal that disagrees with UAX #11 (some emoji sequences) shows the
  cursor off by a column until the next redraw.
