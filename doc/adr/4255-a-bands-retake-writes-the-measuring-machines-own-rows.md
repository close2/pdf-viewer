# 4255 — A bands retake writes the measuring machine's own rows

Session 2455. Status: **implemented**. Context: ADR 2662 (clock bands are a machine's, under
`doc/checks/machines/`, taken by `tools/bands.sh retake`), ADR 4246 (`turn_ahead_ms` and
`turn_back_ms` banded on the RX 580 under Vulkan, `none` on the two other machines). It cites no
clause and moves no ledger row.

## Decision

**`tools/bands.sh retake` renders a machine's files from that machine's own directory**, where it
has one. `tools/bands.py`'s `render` writes the rows and keys of a template directory, and a key the
template states as `none` it writes as `none` without reading a figure. The template was `ls -d
machines/*/ | head -1`, the software adapter's directory, which states `none` for the two turns ADR
4246 banded — so a retake on the RX 580 would have dropped both bands and written `none` in their
place, with no failure to say so.

**A machine with no directory yet takes the one stating the fewest `none`**, so it is asked for
every figure some machine has a band for, and refused by name (`bands.py`'s "not written, no kept
reading of …") for any its runs did not keep.

`tools/bands.sh template <fingerprint>` prints the directory chosen, and is what `write` calls.
`tools/conformance/tests/bands.rs` holds both halves: every machine directory is its own template,
and an unknown fingerprint is given the directory with the fewest `none`. It failed before the
change on the subcommand's absence, which is the same function `write` now calls.

## Consequences

- A retake on any of the three machines keeps the keys its own file states, including a band a
  round added by hand.
- A row or key added to one machine's file reaches another machine only by that machine's retake
  or by hand, as before; the template no longer carries one machine's `none` onto another.
