# Q2260 — Which press does `DeviceCMYK` assume when a document names none?

Source: round 2759 (ADR 6279); review 2308 finding D01; ADRs 0009, 0042, 0484.
Status: **open** — answered when `A2260-which-press-does-devicecmyk-assume-when-a-document-names-none.md` exists beside this file.

## What was found

`CMYK_CORNERS` (`crates/pdf-colour/src/colour/device_cmyk.rs`) is the press this processor assumes
for `DeviceCMYK` when a document names none (no `/DefaultCMYK`, no output intent, no `ICCBased`
space). Its comment said the eleven multi-ink corners "follow from" the four single inks'
published appearances. They do not: multiplying the four inks gives red (236, 0, 0) against the
table's (237, 28, 36), and cyan with black (0, 21, 30) against (0, 15, 36). The commit that wrote
the table says where the numbers came from: a swatch of the sixteen corners drawn by poppler,
mupdf and Ghostscript. Even the single inks are not the published list: cyan is (0, 173, 239)
where `#00AEEF` is (0, 174, 239).

Principle 5 makes another renderer's output evidence, never a source. The comment and its test
now say this plainly and call the table a choice (ADR 6279). Nothing is drawn differently.

## Why it needs the owner

A derivation is available: evaluate a named press characterisation at the sixteen corners through
the tree's own ICC evaluator (`crate::icc`, the same one that draws `/DefaultCMYK` and output
intents), and cite the profile beside the table. But that changes what every `DeviceCMYK` page
shows, and the standard names no press. §10.3.2's NOTE leaves the assumption to "the PDF processor
software", so the choice of press is the owner's.

## The question

1. **Keep the table as a documented choice** (what is in force now), with its provenance stated;
   or
2. **Re-derive it from a named press profile** evaluated at its corners — the CMYK profile the
   tree already ships (the one `icc.rs`'s `no_bound_in_this_module_cuts_the_shipped_cmyk_profile`
   reads, which the PDF/A converter assumes for a `DeviceCMYK` file), or another characterisation the owner names (for example FOGRA39 or GRACoL, where its licence lets
   the sixteen evaluated numbers be stated). The oracle is re-measured with the new table and the
   change is its own round.

Suggested answer: 2, from the press the tree already ships, so that the screen and the
converter assume one press and the table's sixteen numbers have a source anyone can recompute.
