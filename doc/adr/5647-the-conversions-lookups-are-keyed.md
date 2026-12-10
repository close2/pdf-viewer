# 5647 — The conversion's lookups are keyed

Session 2680. Status: **accepted**. Context: review 2500 finding W14.

## Context

Four sites of the archive conversion grew with the product of two document counts: the rewrite's
walk looked every queued object up in a `Vec` of every object it changed; `glyph_indices::rekey`
searched every object of the file once per CIDFont it re-keyed; and the font-type and font-map
rewrites (`sites::elements_edited`, `values::referenced_in`) compared each direct font with every
font the substitution writes out, whole dictionary against whole dictionary.

## Decision

The changed objects are a `BTreeMap` by object. The `Type0` parents are one search of the file,
made at the first re-keying and kept in `Refiled` (`glyph_indices::Parents`), each descendant's
answer the one the old per-font search gave: its parents in object order, or the first refusal met.
The written-out direct fonts are `fonts::DirectFonts`, found by a digest computed over the parts
equality reads — a real by its value with `-0.0` made `0.0`, a stream by its kind alone — and then
by equality, so two equal dictionaries always share a bucket and a collision costs only a
comparison.

## Consequences

The rewrite's output is unchanged: the replaced objects are placed by number, not by order. The
existing tests of re-keying and of written-out direct fonts hold the behaviour; the cost is the
structure's, and no test counts it.
