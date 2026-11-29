# 2363 — Linearisation and the incremental writer, audited against Annex F and §7.5.6

Round 2363 was read-only. It ran on main at `e686f9c17` and worked in the worktree
`pdf-viewer-audit3`. No `cargo` command ran (brief section 1). The output files came from the
post-merge debug build of `quorra-transform`. No commit since that build touched `pdf-syntax`'s
writers.

The findings are in
[`2363-linearisation-and-writer-audit/findings.json`](2363-linearisation-and-writer-audit/findings.json),
in 2335's schema. Each finding gives:

- the file and line;
- the clause;
- the evidence;
- the failing test a fix round writes first;
- the fix group.

## What was audited, and how

The clauses were read in `doc/md/`: Annex F whole (§F.1 to §F.4.7), §7.5.4, §7.5.6, §7.5.8 and
§14.4. The code was read by range:

- `linearize.rs`: the plan, `place`, `page_walk`, `lay_out`, `Offsets`, `variable_parts` and
  `hint_data`;
- `write.rs` whole, past the object writer;
- `serialize.rs`: its cross-reference stream writer only.

**An Annex F reader was written for the round, and its instrument was calibrated.** It decodes the
primary hint stream's raw bits under ADR 1328's padding of each item run. It then follows the
annex's own reading procedure:

- page *i*'s first object is `/O`, then 1, then the sum of the earlier counts;
- its offset is the sum of the earlier page lengths, with `/H`'s length added past the hint
  stream (§F.4.1).

Against the file's own cross-reference sections, it checks:

- that each page section starts with a `/Page` and ends where its length says;
- each content stream's offset and length;
- each shared object group, in both sequences;
- `/E`;
- the `/O`, `/A`, `/E`, `/V`, `/I`, `/C`, `/L` and `/R` groups;
- the thumbnail table's entries and shared section;
- each embedded file group, and that its first object is an `/EmbeddedFile`.

A second script checks the structural sentences:

- §F.3.3: the 1024-byte bound;
- §F.3.4: one subsection, no free entry, `/Size`, and `/Prev` landing on `xref`;
- §F.3.11: a main section from 0, entry 0 free, and no `/Prev`;
- Table F.1: `/T` on the white-space before entry 0, or on the main stream;
- startxref naming the first-page section.

Calibration (trap 13): a one-byte error planted in §F.4.1's adjustment was named at once. qpdf's
own linearised output passes every page, shared-group and extent check. It fails only the
content offset and length fields, which qpdf is known not to fill.

The population had three parts:

- 40 clean multi-page corpus files (safedocs), each written twice: with object streams, and with
  `--object-streams disable`;
- ten synthetic files, covering `/OpenAction` to page 3 and to page 2, `/UseOutlines`, thumbnails
  on some pages, a form, an embedded file, page labels, `/Dests`, a structure tree, a thread, a
  one-page file and a field across two pages;
- for §7.5.6, `attachments --attach` and `--remove` over linearised outputs and over a hand-built
  stream-form file.

## What holds

- **Every hint table this writer emitted told the truth.** That covered all 99 linearised outputs:
  80 from the corpus and 19 synthetic. Every stated object number, position, count and length
  matched the file, as did every content stream offset and length, every shared group in both
  sequences, `/E`, the generic and extended tables, `/T` and `/B`. The page offset table's first
  page holds 0 shared references. Numerators are 0 or d + 1 under d = 1, as ADR 1293 decides.
- **The structure is Annex F's.** On all 99 outputs:
  - the parameter dictionary ends inside 1024 bytes;
  - the first-page section is one subsection, from the dictionary's number to the hint stream's,
    with no free entry;
  - its `/Size` is the two sections' sum;
  - `/Prev` lands on the main `xref`;
  - the main section starts at a free 0 and holds only `/Size`;
  - `/T` is the white-space before entry 0, or the main stream's offset;
  - the closing startxref names the first-page section.

  `/H`'s length spans the hint stream through `endobj`. The hint stream is the highest number.
  `/P` is written where the first page is not page 0, and part 7 then starts at page 0 and skips
  it.
- **The qpdf disagreements are about which objects a page owns, not about false values.** That
  includes the page-0 object count 2335 saw. `qpdf --check-linearization` reports "object count
  mismatch" on 11 of the 40 corpus files. On the synthetic files it reports "in hint table but not
  computed list". In every case, the in-tree reader finds the stated count is exactly the run of
  objects in that section. The section starts with the page and ends at the next page's offset.

  This writer counts what §F.3.7 places with a page: its annotations, and for page 0 every
  part-6 object, which the length and `/E` must also span. qpdf's computed figure leaves those
  out. Its `/O` and `/E` warnings on `/OpenAction` files are ADR 1293 section 6's known case.
- **§7.5.6 holds for the cases tried.** These were an update to a linearised file in both forms,
  and to a stream-form file:
  - the input's bytes are a byte-for-byte prefix of the output;
  - `/Prev` is the old startxref, which in a linearised file is the first-page section, as G.7
    expects;
  - `/ID[0]` is carried and `/ID[1]` is new;
  - the new section has the same form as the newest old one;
  - a hybrid file's `/XRefStm` is not carried;
  - qpdf reads each output as valid and as no longer linearised.

## Findings

| id | severity | finding |
|---|---|---|
| W01 | high | An update numbers its cross-reference stream and `/Size` from the trailer's `/Size`. Where that understates, the stream replaces an object in use: reproduced, the page lost its font. |
| W02 | medium | A save with nothing to write appends an `xref` section with no subsection, which qpdf calls damaged. Every such save adds one. |
| W03 | low | A page's walk follows bead `/N` and `/V`, so another page's bead is written in part 6. F.3.10 puts beads "with the individual pages". |
| W04 | low | The outline's walk takes a `/Dest` page outside the page tree, with its fonts and images, into the `/O` group. |
| W05 | low | The usage says `--object-streams disable` writes classic tables, but a stream-form source keeps its streams. |
| W06 | low | Every cross-reference stream writer fixes offsets at four bytes, so past 4 GiB it refuses where `/W` could widen. |

## Fix groups, in order

1. **G1-update-numbering** (W01, W02): size from `next_object_number`, and an empty update writes
   nothing.
2. **G2-linearised-placement** (W03, W04): stop the page walk at another page's bead and the outline
   walk at a page dictionary, with a superseding ADR for ADR 1293's exception list.
3. **G3-writer-limits-and-text** (W05, W06).

## Not re-filed

- 2335-J08: the permanent `/ID[0]` in the serializer and the linearizer.
- 2326's reader findings: F03, F08 to F12 and F15.
- 2311-T06: linearize tests that pass on refusal.
- 2308-T05: qpdf as a gate.
- The following are decided in ADR 1293, so they are not filed:
  - a field hierarchy reached through a widget's `/Parent`;
  - content offset and length 0 for a page whose stream lies outside its section;
  - Table F.10 item 6 taking the document's identifier width;
  - no MD5 signature.

## What was not read

- `serialize_linearized_encrypted`, apart from its part-4 placement. No encrypted linearised file
  was produced, because the command-line tool writes none.
- Part 9's category order beyond the tables' positions.
- `push_down`'s removal from tree nodes.
- `variable_parts`' fixed-point loop, which was checked only by its outputs.
- `serialize.rs` outside its stream rows.
- Hybrid-reference updates were read, not run, because no hybrid source was built.
