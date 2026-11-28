# 3928 — The sweep of structure a redacted copy can partly lose: one shape is left

Session 2306. Status: **accepted**. Context: ADRs 3725, 3874, 3925; ISO 32000-2 §14.7.5.2,
§14.7.5.3, §14.7.5.4, §12.5.6.23.

## The question

The brief asked whether any other structure shape a redacted copy can partly lose is left after
ADR 3925, and to close the sweep of ADR 3874 if none.

## The shapes

- **A marked-content sequence of a copied form** (§14.7.5.2 with `/Stm`): split (ADR 3925), or
  restated whole where the split's conditions fail.
- **A sequence of the page's own content** (an integer `/K` or a reference without `/Stm`): the
  page's content is edited in its place and never copied; the element is restated whole (ADR
  3725).
- **An annotation** (`OBJR`, §14.7.5.3): removed whole, written as null (ADR 3725).
- **An ancestor's description**: lost wherever a descendant's content was reached, the untouched
  page's included (ADR 3925 prices it).
- **An XObject as a whole** (`OBJR` to a form or an image whose `/StructParent`, singular, keys
  it, §14.7.5.3 and §14.7.5.4): **left**. `marks_of` in `redact/traces.rs` counts an `OBJR` reached
  only where its object is a removed annotation, so a `Figure` whose `/Alt` describes an image the
  region partly cleared keeps it, whether the image was cleared in its place or copied (ADR 1196);
  and a copy carries the original's `/StructParent`, so it shares the original's entry. Reading it
  needs the cleared images and edited forms passed to `elements`, the `OBJR` counted as reached
  in part, and, for a copy, a key of its own under `/StructParent` and the split of ADR 3925 for
  an object rather than a sequence.

## Decision

The sweep is not closed: the whole-object shape is the next round's, first in what is left. ADR
3874's closure stands for the copies' marks; this one is about their structure.
