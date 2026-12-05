# 2547 — The PDF/UA check reads what the clauses ask, and the archive restates a one-item array

2026-12-05, worked in the worktree `pdf-viewer-lane4`, on main at `f32dff13c`. Record 2543's left
findings 3 and 4 over the PDF/UA corpus (`pdf_ua_claim.rs`'s ignored walk, ADR 4581).

- **The 209 veraPDF fails and our check passed**, all veraPDF corpus `fail` files, grouped by rule:
  language 7.2-x and 8.4.4-x (the largest, about sixty inputs), fonts 7.21/8.4.5 (47), table, list
  and contents nesting 7.2-x (35), 7.4.4, 7.11, and groups of one to eleven. ADR 4609 reads the
  language (every `/Lang` an identifier, RFC 3066 for part 1 and BCP 47 for part 2; part 2's
  catalog `/Lang`; strings that declare their own where the catalog does not), 7.4.4's one `H` per
  node, and 7.11 on file attachment annotations. 47 left the list, none joined; 162 remain.
- **Verdicts where veraPDF reads more or other than the clause**: 7.4.4-2/-3 (a strongly
  structured document may use numbered headings, 4 inputs); 7.11-1's non-empty value (2); and the
  other way, part 2 `/Lang (p)` and `(p-pt)`, which BCP 47 does not admit (3 `pass` files).
- **The archive's refusals by class**, at 2a/2b/2u/4, before → after: properties-use-known-schemas
  67/67/67/0 → 15/15/15/0; file-header (PDF 2.0 to PDF/A-2) 54 → 51; annotation flags 18 → 18;
  symbolic TrueType 9 → 9; annotation subtypes 7 → 7; embedded file not PDF/A 5 → 5; PDF/A-4's
  information dictionary 0/0/0/13 → 13; the rest one to three each. Only the first was ours with an
  elegant remedy: ADR 4610 restates an unordered array of one item (`dc:creator` in 118 samples)
  as the ordered array its schema defines, mechanically. Its fixture is in `tests/archive.rs`, and
  veraPDF passes its output.
- **The walk, inputs 526, part 1 345, part 2 137, met by both 243 (was 246).** Archive 2a (a) 140
  refused 103; 2b and 2u (a) 144 refused 99; 4 (a) 51 (b) 144 refused 48; merge (a) 215
  refused 28; split (a) 292 (b) 129; every other operation keeps or names; no third outcome. The
  walk now prints each refusal reason with a count.
- Left, in order: fonts' dictionary rules for the check (pdf-archive judges them, pdf-model
  cannot call it); the nesting rules of ISO 32000-1 §14.8.4; dates written `+0100` (11 inputs,
  ADR 1013's grammar); PDF 2.0 inputs to PDF/A-2 (51), `doc/pdf-a-conversion-limits.md` §6.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model and pdf-transform 0 (its
first run failed `too_many_lines` on the rewrite counter, now moved); the four worker bins 0;
nextest `--lib --bins --tests -j 8` of pdf-model, pdf-transform, pdf-archive, viewer-core, pdf-vfs
and viewer-host under `xvfb-run -a` 0, 6794 passed, the manifest expecting none; rustdoc 0; `fuzz`
0; the ignored walk 0; `cargo test -p conformance --no-fail-fast` 0 after `git add -N`, its first
run having failed on three `§` after ISO 32000-1, two unmarked defaults and this paragraph.
