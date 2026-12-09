# 2671 — A page's own output intents share one profile, and the census ranks no unbuilt site

2026-12-09, worktree `pdf-viewer-lane4`, branch `round-2671`, base main `8e683ef13`. The PDF/A
converter lane's first round: `doc/todo/72`'s ranking re-run, and its top site built.

- **The ranking.** `examples/archive_unbuilt` over `doc/pdf.js/test/pdfs` and `doc/corpora` (1 450 of
  1 477 opened) ranks one `not-built-yet` site at any target, reached by no document:
  `graphics/page-output-intents-have-the-same-shape` at 4, 4f and 4e. Everything else it ranks is
  `the-fence` or `not-this-target`. The todo's section 2 listed sites since built; its head is
  rewritten as the instrument now prints it, without counts. Over `doc/veraPDF-corpus` the same
  command ranks no `not-built-yet` site with a document either.
- **Built** (ADR 5573): `Rewrite::PageSharedDestinationProfile`, mechanical. ISO 19005-4 section
  6.2.3 holds every `OutputIntents` array to one profile object; each page's array takes the
  catalog's proof (ADR 0966), factored out as `sites::shared_by`. A direct entry is corrected in
  the page's array. Refused by name: differing profiles (the catalog's fence sentence), a page's
  PDF/A entry with no profile stream, a profile of a class or space not admitted, one intent
  object two arrays would point at two copies.
- **Tests** (`tests/archive.rs`): `a_pages_two_entries_carrying_one_profile_are_pointed_at_one_object`
  (indirect and direct entry; conforms to 4, page drawn the same), `…_naming_two_different_profiles_stay_refused`,
  `a_pages_pdfa_entry_stating_no_profile_stays_refused`. On the base the row was `REFUSED_BY_NAME`
  as `NotBuiltYet`, so the first fails there.
- **veraPDF** 1.30.3 on the fixtures: both sources fail 6.2.3 test 2 at 4; both outputs compliant at 4
  and at 4e; 4f refuses them for Annex A.2's attachment, which is that target's own row.
- **Freed**: no corpus document reaches the row, so none; the fixtures are its witnesses.
- **Quotation.** The brief asked for ISO 19005 verbatim; `doc/third-party-data.md` and the
  catalogue's section 0.1 say it is cited by section and paraphrased, so it is paraphrased.
- **Next**: a fence site by argument, the largest first (`bound-names-are-valid-utf8`), or the
  veraPDF corpus's ranking.

**Gates.** Over pdf-transform: fmt 0, clippy `-D warnings --all-targets` 0, the bins (pdf-sandbox,
pdf-transform) 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` 1 651 of 1 651, the
manifest expecting none; rustdoc private 0; `fuzz` check 0 (`Rewrite` gained a variant);
`cargo nextest run -p conformance` exit 0 after this record's own two findings were fixed.
**Ledger**: no ISO 32000 clause touched.
