# Review 2368: text extraction, selection and search, audited against 9.10

This is a read-only audit of main at `1770b6cff`, worked in the worktree `pdf-viewer-audit4`.
Nothing was built, and no command ran except `git`, `grep` and `sed`. The question was what a
reader copies and searches. It covers six areas:

- §9.10.2's methods and their order;
- §9.10.3's ToUnicode;
- §14.9.4's `/ActualText`, single and nested;
- §14.9.5's `/E`;
- §14.8.2.3's hyphens and §14.8.2.5's orders;
- the inferred word and line breaks, and the agreement of copy and search.

The findings are in `doc/reviews/2368-text-extraction-audit/findings.json`, in 2038's schema:
12 findings, 1 high, 5 medium and 6 low.

## What holds

- **§9.10.2's order holds.** `LoadedFont::text` asks `/ToUnicode` first. It then asks the
  collection's `registry-ordering-UCS2` table, keyed by CID, which applies to composite fonts
  only. Next it asks the glyph name the encoding selects, through the AGL rules, which cover
  `uni`, `u`, underscore ligatures and suffixes. Last, it asks the program's own names and then
  the printable byte, under the clause's closing permission. A partial `/ToUnicode` falls
  through code by code. All five Adobe UCS2 tables are carried.
- **Identity-H without a ToUnicode** reads back through `/CIDToGIDMap` and the program's `cmap`
  and `post`. A two-byte code is never read as its value.
- **Type 3** text comes from `/ToUnicode`, then the `/Differences` name. Text drawn inside a
  glyph description is not page text.
- **`/ActualText`** replaces the section's readback, and a nested one is replaced by the outer
  one. Consecutive replacements lose the inferred break between them. A replacement that removes
  a line-end hyphen joins the line, which is the clause's EXAMPLE. A structure element's
  replacement is applied once over its content items.
- **`/E` and `/Alt`** are recorded as spoken text and do not change what is copied. That is a
  stated choice, and a sound one: §14.9.5 is about pronunciation.
- **Tr 3 and Tr 7** are included, and the inclusion is stated.
- **Soft hyphens.** Copy and search agree on the soft hyphen (ADR 1971, ADR 1100).
- **Search** folds case, presentation forms and canonical decomposition, and handles a mark the
  needle leaves off. It reads a right-to-left run in the order its page stored it.

## Not filed again

- **2321-W02**: text inside an off `BDC /OC` is read back and placed. This was confirmed again:
  `read_back` and `place_in_text_layer` still have no hidden test. A form XObject inside the same
  section is skipped, at `xobject.rs:82`. This is the most visible wrong-copy defect on layered
  documents.
- **2331-N01 to N06**, **2180-B01 to D04**, and **2038-B15 and B34**.
- **2161-B05**, the Type 3 cursor. It is fixed: `separate_text` is now gated on `glyph_depth`.

## The findings, by what a person sees

- **Words run together.** The readback cursor ignores the CTM, so text measured across a form,
  a `cm` or an annotation boundary lands in another coordinate system. Two widget values read
  back as `JohnSmith` (**X01**, high). A composite font's "space" is CID 0's width, often one
  em, so Identity-H word gaps are lost (**X03**). A backward step writes nothing, so Hebrew and
  Arabic stored in reading order lose every word break (**X04**). Fake bold reads twice and
  glued (**X07**). A small superscript breaks its line (**X12**).
- **Text that is not on the page is copied.** A soft mask's text (**X02**). A tiling cell's
  text, once, at its first site (**X08**). Text outside the crop box (**X10**).
- **Text that is on the page is missing.** A refused font's codes, even where `/ToUnicode` names
  them (**X11**).
- **Copy and search disagree.** A display-order right-to-left run is found but pasted backwards
  (**X05**). A line-end hard hyphen is not found on an untagged page (**X06**). The `ﬁ` ligature
  is found but pasted as a presentation form (**X09**).

## Fix groups, in order

1. **G1-readback-geometry**: X01, X03, X04, X07, X12. These are one change to `separate_text`'s
   frame of reference and its thresholds. X01 comes first, because X04 and X07 measure in the
   frame it fixes.
2. **G2-what-is-text**: X02, X08, X10, X11, together with 2321-W02, which belongs here. Each
   decides whether some content is page text.
3. **G4-copy-and-search-agree**: X05, X06, X09. All three are in `viewer-core` and change no
   readback.

## Not read

- §14.8.2.5's logical order beyond `logical_selection` and `logical_copy`.
- The accessibility tree's use of the readback, which is 2325's.
- Vertical-writing search.
- The C ABI's and the hosts' clipboard calls.
- No corpus page was run, so every severity rests on code reading.
