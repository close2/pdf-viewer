# 5573 — A page's own output intents share one profile on the catalog's proof

Session 2671, the PDF/A converter lane. Status: **accepted**, **built** in `pdf-transform`.
Context: ADRs 0948, 0966, 1942, 2035, 2083; `doc/pdf-a-mitigations.md` section 4.1;
`doc/todo/72` section 2. Code: `crates/pdf-transform/src/archive/sites.rs`
(`shared_by`, `page_destination_profiles`), `Rewrite::PageSharedDestinationProfile`, the
`REMEDIES` row in `decision/colour_and_graphics.rs`.

## 1. The census, read before the build

`examples/archive_unbuilt` over `doc/pdf.js/test/pdfs` and `doc/corpora` ranks one `not-built-yet`
site at any target, and no document reaches it: `graphics/page-output-intents-have-the-same-shape`
at 4, 4f and 4e. Every other site it ranks is `the-fence` or `not-this-target`, and the same
command over `doc/veraPDF-corpus` ranks the same: no `not-built-yet` site with a document at any
target. The counts are the instrument's, and re-running it is how to read them.

## 2. What ISO 19005-4 section 6.2.3 asks of a page's array

The subclause (paraphrased; the standard is licensed to one reader) lets a PDF/A output intent sit
in the catalog's `OutputIntents` array or in a page's, a page's standing for that page in place of
the document's. It then states its one-object rule of *any* `OutputIntents` array holding more than
one entry, and its class and colour-space rule of *the* profile stream every PDF/A entry names. So
the page row is three rules, the same three the catalog's rows split into, and the one-object rule
is the only one a sharing of objects answers.

## 3. Decision

The page row takes ADR 0966's proof, unchanged, one array at a time: `shared_by` decodes every
profile an array's entries name, and where each is the same bytes under the same stream dictionary
(less `/Length`, `/Filter`, `/DecodeParms`) the entries are pointed at the first. Nothing is decided:
each entry refers its colours to the profile it referred them to, and the object that goes was a
copy. An entry written as a direct dictionary in the page's array is corrected in the array, which
the page object is given whole. Mechanical, ADR 0948's class.

**Refused, each by its own sentence**: profiles that differ (the catalog's fence sentence, the
`discard` a `winner` configuration would answer); a page's PDF/A entry with no profile stream, and
a profile of a class or space the clause does not admit (sharing answers neither; ADR 2035's supply
is the catalog's, and a page's intent exists for a destination that differs from the document's);
one intent object two arrays list whose proofs would point it at two different copies, since either
choice leaves the other array naming two. An array with one entry stating a profile constrains
nothing. The pages are not brought to one another's profile or to the document's: the clause asks
that of no two arrays.

## 4. Consequences

- The fixtures in `tests/archive.rs` (`a_pages_two_entries_…`, `a_pages_pdfa_entry_…`) are its
  witnesses; no corpus document reaches the row. The outputs pass veraPDF at 4.
- With it the census ranks no `not-built-yet` site with a document or without one over pdf.js and
  `doc/corpora`; what is left is `the-fence` (by argument only) and `not-this-target`.
