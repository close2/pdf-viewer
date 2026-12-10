# 2692 — PDF/A-2's sieve read down to its unreached rows, and thirty-nine checks given their clause

2026-12-10, `pdf-viewer-lane5` on branch `round-2692` (0a24c6a7e, `main`). The PDF/A validator lane.

- **Uncited rows given their clause** (ADR 5741): thirty-nine predicates now name, in their doc
  comment, the ISO 32000-2 clause that defines what they judge (§7.3.3, §7.3.4, §7.5.2, §8.4.2,
  §8.6.5.6, §9.6.5.4, §9.7.5.2, §12.5.3, §12.6.4.1, §14.11.5 and others), so the sieve compares
  them. Fourteen are left, each named in the ADR: the XMP rows (ISO 16684 is their subject), `HTP`
  (in neither edition's Table), PostScript XObjects (no ISO 32000-2 heading), the ICC claim row.
- **Read in both editions, highest reach first**: every listed row of corpus reach 1 or more, 89
  entries in `editions::READ_IN_BOTH`. **No verdict moved**, so no test was owed one. In most rows
  part 2 states the verdict itself, or the difference is a PDF 2.0 addition, a reader's duty, or
  7.3.7's syntax (1:2008 also makes a null value an absent entry). Closest calls: spot colourants
  (1:2008 reserves Cyan–Black only under NChannel, but its 10.5.5.6 names them the DeviceCMYK
  primaries); explicit resources (1:2008's 7.8.3 puts a Type 3 font's Resources on the glyph
  stream, which TechNote 0010 A003 settles as the font dictionary); FontFile2 (1:2008's Table 126
  defers to the TrueType Reference Manual, which requires the six tables 32000-2 lists).
- **Two comments read the wrong edition**: the Profile ID predicate rested on §8.6.5.5's header
  sentence, which Issue #839 strikes; 1:2008's 8.6.5.5 ties a profile to the PDF version, so the
  key is the ICC texts' (ADR 0964). The CIEJab constant leaned on §7.4.9's exclusion, and 1:2008's
  7.4.9 admits CIEJab by name, so for part 2 the rule is section 6.2.8.3's own sentence.
- **Count after**: `--count` differ 12 (all corpus reach 0), uncited 14; before, 73 and 53.
- **Q2193** asks the owner whether a change to a file a walk depends on obliges a re-read (W57),
  recommending a per-walk stamp taken only as G3–G8's re-reads land, and a whole-stage re-read.

**Gates.** `final.sh` over `-p pdf-archive` (its nextest holds the corpus gate; no fuzz stage, no
public type changed). First run: fmt 0, clippy 101 (three `doc_markdown` backticks in the new
citations), bins 0, nextest 0 (452 passed, 3 skipped; `audit-diff.py` failed 0, expected 0), doc 0,
conformance 100 (this record: an out-of-tree path, and this paragraph unfilled), stamp equal.
Second run: fmt 0, clippy 0, bins 0, nextest 0 (452 passed, 3 skipped; failed 0, expected 0), doc
0, conformance 0 (517 passed), stamp equal at both ends; conformance again after this line.

**Left, in order.** (1) The twelve zero-reach rows (embedded files, the 6.2.11.2 font-dictionary
rows, hexadecimal strings, the signature's CMS object). (2) The fourteen uncited rows: whether the
sieve should take an ISO 16684 citation as a row's clause, which is a tool question. (3) Q2193's
answer, then G3–G8. (4) Lane 4's `languages.rs` (RFC 3066 for part 2), still open from round 2688.
