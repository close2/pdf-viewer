# 2379 — Annotation authoring audited: adding, editing and saving markup

Round 2379 was read-only, on main at `0554e750a`, and worked in the worktree `pdf-viewer-audit5`.
No `cargo` command ran (brief section 1). The findings are in
[`2379-annotation-authoring-audit/findings.json`](2379-annotation-authoring-audit/findings.json),
in 2375's schema: 2038's, with a severity, a failing test and a fix group added. Each finding gives
its file and line, the clause, the evidence, the failing test a fix round writes first, and the
fix group.

The question was what a reader adds to or changes in a document, and what a save then writes:
whether each dictionary meets its table, whether the update holds only what changed, and whether
another reader shows the result as this one does. Appearance synthesis is 2367's ground and is not
repeated here.

## What was audited

- **The verbs.** `viewer_core::Edit`'s annotation variants and `Open::resolve`: `Markup`,
  `FreeText`, `SetFreeText`, `SetNoteText`, `Attach` (page home) and `Detach`; the restriction
  mapping in `viewer/editing.rs` (`operation_of`, `annotation_of`).
- **The log.** `ViewState::add_markup`, `add_free_text`, `set_free_text`, `set_note_text`,
  `attach`, `detach`, the FDF/XFDF placement (`place_file_annotations`, `link_reply`), a script's
  `change_annotation`, and `allocate`.
- **The save.** `ViewState::save`, `write_additions`, `write_retypings`,
  `write_scripted_annotations`, `annotation_operations`, `withdrawn_usage_rights`,
  `Update::stamp`, `stamp_annotation`, `state_default_font`, `current`, `reserve`, and
  `attachment::filing::{file_attachment_annotation, pdf_date}`.
- **The clock.** `viewer_host::modification` and every host's call to `before`.
- **What the reader sees of an addition.** `popup::popups`, `retyped_by`, `retypable` and
  `view::annotation_at`, read against `ViewState::added_on`.
- **Clauses read in `doc/md/`.** Table 166 (`/NM`, `/M`); §12.5.6.2 with NOTE 1 and Table 172
  (`/T`, `/Popup`, `/RC`, `/CreationDate`, `/IRT`, `/Subj`, `/RT`); §12.5.6.3 with Table 174 (the
  brief's Table 173: the edition in `doc/md/` numbers the state models 174) and Table 175; Table
  177's `/RC`; Table 182's `/QuadPoints`; §7.9.4 with its NOTE 2; Annex O's `comment`; §12.8.2.3.

## What holds

- **Every dictionary the tools create has its table's required entries.** A text markup has
  `/Subtype`, `/Rect` (the quadrilaterals' bounding box) and `/QuadPoints`. A free text annotation
  has `/Subtype`, `/Rect` and Table 177's Required `/DA`, whose font `/DR` is made to state. A
  file attachment has `/FS`. `/P` is written at save time for all of them.
- **`/QuadPoints` are counterclockwise with the text on the first edge.** The readback's glyph
  corners are (0, descent), (advance, descent), (advance, ascent), (0, ascent). Merging a run
  moves corners two and three, and the inverse page transform returns them to the text rendering
  matrix's orientation. This is Table 182's order.
- **The update holds what changed.** An added annotation is a new object under the number it was
  allocated when it was added; `reserve` keeps appearance streams off it. The page's `/Annots` is
  rewritten where the file keeps it: inline in the page, or in the referenced array object. Two
  additions to one page compose through `Update::current`. A retyped annotation the file states is
  replaced under its own number (§7.5.6's "changed, replaced"), and its new appearance is a new
  object, so a stream that another annotation shares is not rewritten.
- **`/M` is §7.9.4's date with a zone.** The hosts read the clock immediately before a save, in UT,
  and state `Z`. With no clock nothing is written (ADR 1160). N06 covers the closing apostrophe.
- **FDF `/IRT` is turned from a name into a reference on the same page**, or refused by name with
  its `/RT`. A popup whose parent is refused is refused with it. FDF's `/Page` is not carried
  into the file.
- **A note that is a group's subordinate is not retyped**, since §12.5.6.2 ignores its
  `Contents`. The window that offers the retyping and the edit that takes it use the same
  predicate.
- **Usage rights are withdrawn for a person's added or retyped annotation** where Table 258's
  `/Annots` withholds the operation. N08 covers the script's case.

## Findings

| id | severity | summary |
|---|---|---|
| N01 | high | A retyped note or free text annotation keeps its old `/RC`. Other readers show the old text, and the saved file states two texts for one annotation. |
| N02 | medium | An import copies `/NM` without checking it is unique on the page, so a re-imported comment file writes duplicate names and duplicate annotations. |
| N03 | medium | A save stamps the save time over an imported comment's own `/M`. |
| N04 | medium | An imported comment has no popup window and does not take a press until the document is saved and reopened. |
| N05 | medium | Five reader verbs are unbuilt and unplanned: place a text note, reply, set a review state, delete, move. |
| N06 | low | Dates are written in the 1.7 form, with a closing apostrophe, into 2.0 files. |
| N07 | low | A person's annotation gets `/M` but never `/CreationDate` or `/NM`, although the save has had a clock since ADR 1160. |
| N08 | low | A save whose only annotation change came from a script keeps a `/UR3` that withholds `/Annots /Modify`. |
| N09 | low | `Edit::SetFreeText`'s doc says the file's own annotation is not taken. It is (ADR 0304). |
| N10 | low | A file attachment icon a person adds is not printed, unlike every other addition, and no record says why. |

N01 is the finding to take first. It is on the common path, because commenting tools write `/RC`
on nearly every note. This program wrote the contradiction, and the person whose note was
corrected sees the uncorrected text.

## Fix groups, in the order to take them

1. **G1-retyping-coherence** (N01, N09): write `/RC` and `/DS` to agree with the retyped
   `/Contents`, or remove them, on all four paths into `write_retypings` and `set_free_text`.
   Correct the enumeration's doc in the same change.
2. **G2-imported-comments** (N02, N03, N04): keep an import's `/NM` unique on its page (policy:
   Q1347), stamp `/M` only on what a person made or changed, and let popups, `annotation_at` and
   `set_note_text` see the session's additions.
3. **G3-written-entries** (N06, N07, N10): the date's closing apostrophe by version,
   `/CreationDate` and a generated `/NM` on what a person made, and the attachment's `/F`.
4. **G4-usage-rights** (N08): count a script's annotation writes as `Modify`.
5. **G5-reader-verbs** (N05): plan the text note, reply, state, delete and move in
   `doc/todo/33`. Each one is a §7.5.6 update of the kind the existing verbs already write.

## Not filed, and why

- **`/T`, the author.** ADR 0196 records that no part of the program knows a person's name, and
  no host has a setting for one. Table 172 makes the entry Optional, so its absence is a choice
  and not a defect. Whether a host should offer one, and from where, is the owner's: **Q1346**.
- **`/Popup` on a person's markup.** The tools create none. Table 172 makes the entry Optional,
  and a markup with no `/Contents` has no text for a window to show. It matters once N05's text
  note and reply exist, and it belongs to that plan.
- **`state_default_font` adds an `/AcroForm` to a document that has none** when a free text
  annotation is saved, so it rewrites the catalog. `doc/todo/33` argues this from §12.7.4.3's
  `/DR` sentence, through Table 177's reference to that clause, so it is a recorded decision.
  It is noted here as the one producer object an annotation save rewrites beyond the page and the
  annotation.
- **A `/UR3` that withholds `/EF` rights** while a person attaches or detaches a file in the
  document's tree: `withdrawn_usage_rights` asks only `/Form`, `/Document` and `/Annots`. This is
  embedded-file authoring, which is not this audit's ground. It is named so that a signature round
  can pick it up.
- 2332-M01 to M06 and 2367-E01 to E08 (widget appearance writing, FreeText `/Q`, synthesised
  appearances) were checked for overlap, as were the reviews from 2307 to 2375, and are not filed
  again.

## What was not read

The GTK, Qt, WinUI and FFI hosts beyond confirming that they send the clock before a save. The
`quorra-confined` protocol's encoding of the annotation edits. XFDF's own reader
(`xfdf/annotations.rs`) beyond the `/NM` and `/RC` entries it puts into a dictionary. The
transform's `attachments --attach` and `update` writers, which share `file_attachment_annotation`
and `pdf_date` (N06 and N10 reach them too). Undo and replay of annotation edits, beyond
`allocate`'s numbering.
