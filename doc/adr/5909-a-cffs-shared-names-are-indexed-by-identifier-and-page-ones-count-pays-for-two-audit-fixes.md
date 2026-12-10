# 5909 — A CFF's shared names are indexed by identifier, and page one's count pays for two audit fixes

Session 2713. Status: **accepted** and **built**. Context: CLAUDE.md principle 2 (the perf gates,
"an optimization must be justified by a benchmark and explained by a comment") and principle 3;
ADRs 2944 (`frame_kinstructions`), 5607 (the list budget inside a show), 5653 (a bare CFF's glyph
names shared and bounded). Code: `crates/pdf-font/src/cff.rs` (`CodeToGlyph::read`). Check:
`doc/checks/launch-path.toml`'s `frame_kinstructions` on three rows.

## Context

`launch_path` failed on main: the first frame's own-object instruction count was past its band's
high edge on four documents. The count is deterministic, so it was taken outside the walk by the
walk's own child (`launch_probe`, phase `count-first-frame`, environment cleared, rayon at one
thread) at main's commits, and the profiles of neighbouring commits were compared function by
function (callgrind). Thousands of instructions:

| document | 2026-12-09 | `76805417e` | `d553d8d8d` | `6b597bc4f` (main) | this change | old band |
|---|---|---|---|---|---|---|
| `xfa_filled_imm1344e` | 3178.0 | 3184.1 | 3199.9 | 3431.1 | 3226.9 | 3131 .. 3196 |
| `bug1815476` | 45458.4 | 45526.3 | 45575.7 | 46042.0 | 45634.1 | 44830 .. 45737 |
| `PDF20_AN001-BPC` | 9812.8 | 9828.4 | 9841.5 | 9892.5 | 9863.0 | 9664 .. 9860 |
| `opt_demo` | 2870.1 | 2875.1 | 2888.0 | 2889.1 | 2889.1 | 2823 .. 2881 |

Two commits move it. **`4520e8fa9`** (ADR 5607): a show counts its glyphs to ask the list's bound
every 64, and the list counts every command pushed; `Interpreter::show_text` executes 10.7 thousand
more on `xfa_filled_imm1344e`, `DisplayList::push` 2.9 thousand. **`020ac42ef`** (ADR 5653): a bare
CFF's names became one `Arc<str>` per string identifier, kept in a `BTreeMap` searched and inserted
into for every glyph of the charset; `CodeToGlyph::read` went from 125.0 to 281.2 thousand on the
same document and from 250.0 to 562.4 on `bug1815476`, and the maps' insertions and teardown added
about 70 thousand more on the first. The whole process executed *fewer* instructions after it (the C library's
allocator, outside the banded object, fell further), which is why only the own-object figure saw it.

## Decision

1. **The sharing table is a vector indexed by the string identifier**, one slot for each of the 391
   standard strings and each entry of the font's String INDEX — the only identifiers
   `font.string` answers, so a charset naming any other is skipped as before. ADR 5653's decision is
   unchanged: one `Arc<str>` per identifier, shared by every glyph that names it. The vector is
   sized by the program's own String INDEX (at most 65 535 entries, 16 bytes each), so it is bounded
   by the file. `CodeToGlyph::read` reads 142.0 thousand on `xfa_filled_imm1344e`, 17 thousand above
   the unshared copy: the `Arc`'s counts and the table are the sharing's price.
2. **Three bands move, by this file's rule around the new figure**, and are written as moved for
   ADRs 5607 and 5653: what is left above the old bands is principle 3's two audit fixes, each a
   bound a hostile file could otherwise pass, and not work page one does not need.
   `bug1815476` is back inside its band and does not move.

## Consequences

- `xfa_filled_imm1344e` 3194 .. 3260, `PDF20_AN001-BPC` 9764 .. 9962, `opt_demo` 2860 .. 2918.
- The drift from 2026-12-09 to `76805417e` (6 to 68 thousand on these rows, inside their bands) was
  not bisected.
