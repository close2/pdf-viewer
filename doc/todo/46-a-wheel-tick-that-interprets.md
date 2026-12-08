# A wheel tick that interprets: §12.5.3's residue after the seam

Status: **a priced remainder, not a queue entry — the seam holds on tagged documents again (ADR
5205), a tick over an unchanged view reads nothing, and a notch over a `NoZoom` page is
`content::replace` itself, 0.12–0.34 ms on ISO 32000-2.** Reopened by the condition under *What is
left*.
Priority: 46 — performance a person feels directly, on a bounded population of documents.
Corpus: `doc/ISO_32000-2_sponsored_EC3.pdf`. `examples/spec_annotation_census` is where the share
across corpora goes; §12.5.3's ledger row carries it.
Code: `crates/pdf-model/src/content.rs` (`interpret_replaceable`, `replace`, `Checkpoint`),
`crates/viewer-core/src/open.rs` (`OnScreen::replaceable`, `reinterpret`, `stale`).
Instruments: **`cargo run --profile gates -p viewer-core --example wheel_cost -- <file.pdf> [ticks]
[page]`** counts the ticks of each kind that read a page — a list the host was not last drawn from
— and prices them; **`cargo run --profile gates -p viewer-core --example zoom_cost -- <file.pdf> [steps]
[page|all]`**, which times exactly what `viewer-ui`'s `--trace` line times — `Viewer::handle`, with
no host and no window in the number. `pdf-model/examples/replace_cost` prices one page's
interpretation against the clone the seam makes of its display list.

**Three of `zoom_cost`'s settings are load-bearing and each was wrong on the first attempt** (ADR
0775 §1): the resize arm reaches this clause only under a *fit* mode, because the ISO specification
opens at §12.3.2.1's stated magnification where a window drag changes nothing; the arrangement has
to be scrolled *across a page boundary*, because the document's own catalog says `/PageLayout
/OneColumn` and one page on the screen understates a per-page cost by half; and the plain-page arm
is what attributes the cost, at 0.3 µs against milliseconds.

## What has landed

- **The re-interpretation is applied to the pages the clause is about** rather than to Table 29's
  whole arrangement (ADR 0775). Worst notch 13.99 ms → 4.98 ms.
- **The pages it is about are re-*placed* rather than re-interpreted** (ADR 0777): `draw_annotations`
  runs last, so everything §12.5.3's pass contributes is a tail on every one of the interpreter's
  accumulators, and `content::interpret_replaceable` keeps the state at that seam for
  `content::replace` to run the tail again. Worst notch 5.04 ms → **1.035 ms**, page 407
  4.99 ms → 402 µs, page 1001 3.81 ms → 529 µs, page 10 566 µs → 96 µs, all in one sitting.

  The construction was chosen by measurement: the `DisplayList` clone the seam makes is 7–39 µs
  against interpretations of 0.73–12.7 ms, so the list is rebuilt by copying and the *transform
  node* alternative — which would have cost all three rasterisers — is not owed.
- **A tick over an unchanged view reads nothing** — a scroll of nothing, a scroll against the top,
  a notch against either bound of `Open::stepped` — measured by `wheel_cost` on five pages of ISO
  32000-2 and held by `a_wheel_tick_over_an_unchanged_view_interprets_nothing` (ADR 5205).
- **The seam works on a tagged document again** (ADR 5205). A page's first reading is made for its
  marks and leaves §14.9's structure unread (ADR 3285), and the replacement such a reading made was
  dropped, so every notch over a tagged `NoZoom` page read it whole; it is kept now with what its
  reading deferred (`open::Replaceable`), and a re-placement takes the page object the screen holds
  rather than walking the page tree. Per notch, instructions: page 407 9.7 M → 2.0 M, page 962
  19.8 M → 4.1 M; time, page 407 1.30 ms → 124 µs, page 962 2.73 ms → 337 µs.
- **§11.4.7's subtractive pair is the documented exception.** A page drawn in its own
  four-component space is two interpretations merged by geometry digest, so it keeps no replacement
  and a zoom of it re-interprets whole, at the price it already pays twice over.
- **The seam's own condition found a second reader of the clause and it was wrong** — see
  §12.5.6.4's ledger row and ADR 0777 §3. `annotation::view_flags` is the one reading now.

## What is left

**The residue is `content::replace` itself.** Profiled on page 10 (ADR 5205), `draw_annotations` —
resolving each annotation, deciding its appearance and running the appearance stream — is about
two fifths of it, and restoring the checkpoint and completing the list the rest; both are
re-derivable per notch by construction, because the magnification is what changed.

- **Ask whether it is worth taking at all.** A third of a millisecond per notch is not a gesture a
  person feels. The condition that would change that is `46-the-kernel-floor.md`'s: if a zoom step drops
  toward the 30 µs the compute lane could reach, this becomes the visible fraction of the gesture
  again. Until then this file is a priced remainder rather than a queue entry.

The two shapes ADR 0775 rejected stay rejected, and for the reasons it gave: interpretation off the
event thread relocates work the seam removed, and debouncing to gesture-settle would draw a real
frame at a magnification §12.5.3 says the annotation never had.
