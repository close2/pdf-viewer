# 2706 — Every rule veraPDF fails our outputs on, taken to its clause

2026-12-10, `pdf-viewer-lane5` on branch `round-2706` (01dd45c78, `main`).

Round 2702's cross-check (ADR 5821) left fifteen rules veraPDF fails on outputs this tree passes. Each
was read against ISO 19005-2/-4 and its ISO 32000 base; `doc/pdfa-blocking-issues.md` section 1 has a row
for each, and ADR 5855 holds the classes of the sixteen ToUnicode outputs.

**Ours, fixed in `pdf-archive`, each with a test that failed first:**
- 6.6.2.3.3: the container's own prefix held to `pdfaExtension`, and its shape to a bag (ADR 5853).
- 6.6.2.3.1/.2: a described namespace describes only the properties its description lists (ADR 5854).
- 6.2.11.7.2: new row `fonts/to-unicode-maps-every-shown-code` — a map present but silent about a shown
  code, outside the four exemptions; fifteen of sixteen outputs (ADR 5855). `029016` (Type 3, no map)
  stays open: why the presence row does not rule its exemption out is not established.
- Type 3 `d0`/`d1` widths bind part 2 through section 5.1 and ISO 32000-1 Table 113; veraPDF cites
  6.2.11.5, which does not reach a Type 3 font (ADR 5856).
- 6.7.3.4: a type PDF 2.0 added is not standard at part 2, the clause naming ISO 32000-1's list (ADR 5857).
- 6.2.11.7.3: each showing of a Private Use character judged; a dropped identifier no longer silences
  the kept ones (ADR 5858).

**veraPDF's** (ADR 5859): 6.2.5-6 at 2 and 4 (§10.6.5.6's primaries; erratum #314 at 4), 6.9-1 at 2
(`/Name ()`), 6.9-1 at 4 (no MIME rule in part 4; no `/AF`), 6.2.4.3-3 at 4 (§7.8.3's inheritance),
6.2.4.3-2 at 4 (Annex B.2.3), 6.7.2.1-5 at 4 (no encoding named). **Silent**: 6.6.2.3.2-1's extra field
in a schema description; 6.2.4.2-3's NChannel `/Process` space.

**The cross-check after** (`tools/archive-cross-check.py <work> --roots <links to the 47 disagreeing
sources>`, all six targets, converter and judge rebuilt): 282 conversions, 138 written (159 before), 21 now refused and none newly
written; veraPDF-only lines 87 → 60, outputs 84 → 59, rules 20 → 16, every one left ruled above or
open (`029016`). `-fail-c`'s bag fix landed after the run: the judge fails both its outputs.

**Converter consequences for lane 4** (each ADR's last section): respell the container, restate a `Seq`
one as a `Bag` (5853); merge an unlisted property into its namespace's description (5854); a map's
missing codes from the font's own content, or refuse (5855); the Type 3 width remedy now meets part 2 (5856); a role map for PDF 2.0 types
at 2a, `Artifact` a question (5857); `/ActualText` for a Private Use character (5858).

**Gates.** The round's `final.sh` over `-p pdf-archive`, with the corpus stage, `pdf-transform
--test archive` (the rows its remedies key on moved) and the fuzz check (`REQUIRED_PREFIXES` changed type)
added; its stage exits are in the report. Before it: `pdf-archive --lib` 355 run, 0 failed.

**Left, in order.** (1) `029016`'s Type 3 silence. (2) Lane 4's six consequences. (3) The two silences.
