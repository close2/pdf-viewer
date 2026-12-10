# 5930 — A subset's strings are found by a map

Session 2715. Status: **accepted** and **built**. Context: Adobe Technical Note #5176 §10 (String
INDEX); review 2492 finding U15, gathered by review 2498's R08.
Code: `crates/pdf-font/src/embed/cff.rs` (`Strings`), `crates/pdf-font/src/embed/type1c.rs`.
Test: `pdf-font` `embed::cff::tests::many_custom_names_are_carried_without_a_search_each`.

## Decision

`Strings` keeps a map from each string to its place beside the INDEX it builds, so carrying a custom
glyph name is one lookup where it was a search of every string already added, once per kept glyph.
2^17 names, each carried twice, took 289 s on `main` and 0.5 s here. The INDEX's order is unchanged.

## Not decided here

U15's second half, each kept Font DICT writing its own copy of a Local Subrs INDEX they share, is an
output that multiplies, not a scan; it stays open on the queue.
