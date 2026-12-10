# 6013 — The graphics rows find positions once per examination

Session 2726. Status: **implemented**. Context: `crates/pdf-archive/src/examination.rs`,
`table/graphics.rs`, `table/fonts.rs`; `examples/corpus_cost.rs` over `doc/corpora` and
`doc/pdf.js/test/pdfs` (1477 files, four threads); principle 2's rule that an optimisation carries
its measurement, and principle 3's that a hostile file never costs unbounded time.

## What the survey found

- **No panic, and no walk without a bound.** Every file that opened was held to all six targets.
  27 files have no report because `Document::open` refuses them: 24 encrypted (20 need a password,
  4 a recipient's certificate), one whose `/Encrypt` resolves to null, one with no header, one
  with no cross-reference table and no object headers. `corpus_cost` used to drop them without a
  word; it now prints each with the reader's error and counts them, so a population whose files
  stop opening cannot look cheaper.
- **The dearest file was `bug1978317.pdf`** (1.5 MB, 65 563 objects): 23 s over six targets, no
  stage dominant. Per target, 43 graphics rows cost 1.3 s of a 2.9 s report, thirteen of them 130
  to 245 ms each, against 97 ms for the object population itself.
- **The rest of the top thirty is linear in the file**: the content survey (one pass over the
  content, shared), `file-structure/no-encryption` (the first row to read the whole document,
  which every later row then shares), `file-structure/hexadecimal-string-digits` (the first to
  lex the file's spans, likewise), and the font rows over files of thousands of fonts.

## The cause

`for_each_dictionary` recomputed `positions` — which `ExtGState` tables and `Annots` arrays name
which objects — on every call, through `Document::get` and `get_key` over every object; and the
three halftone rows each recomputed `named_as_halftones` too. The same shape that put the object
population, the annotations and the font population into `Examination` before. Separately, every
font row asked `is_a_font` of every dictionary, and `is_a_font` built a `String` each time.

## Decision

`Examination::graphics_positions` and `Examination::named_halftones` find each once, in a
`OnceCell`; `positions` reads the population already fetched instead of fetching it again.
`is_a_font` compares the name's bytes. A test holds the two answers to one allocation each; it
failed first on a plant that rebuilt the positions on every ask.

## Numbers

Instructions retired by `examples/cost.rs` at PDF/A-4 (`perf stat -e instructions:u`; the machine
was shared, so wall time is quoted only as a ratio):

| file | before | after |
|---|---|---|
| `bug1978317.pdf` | 9.98 G | 7.94 G (the caches 8.24 G, `is_a_font` the rest) |
| `govdocs1 499039.pdf` | 4.45 G | 3.78 G |
| `jhove PDF-HUL-110/102924.pdf` | 4.60 G | 3.94 G |

On `bug1978317.pdf` the graphics rows fell from 1.30–1.41 s to 0.82–0.84 s a target in
back-to-back runs. Over the population, the graphics stages fell from 0.58 to 0.32 of the content
survey's time, a stage this change does not touch.

## Consequences

What remains per graphics row is one walk of the population, linear in the objects. Sharing that
walk between rows would be a different design and is not taken. `metadata/file-identifier-changes-
with-history` was 351 ms on the same file: `each_revision` reads each revision through empty
object caches, and a file of one revision has no earlier revision to compare. That is the next
cost to take.
