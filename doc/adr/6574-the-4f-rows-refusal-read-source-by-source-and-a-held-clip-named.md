# 6574 — The 4f row's refusal read source by source, and a held clip named

Session 2796. Status: **accepted**. Context: ADRs 5974, 6253 and 6301, whose ranking this continues
(ADR 6301 excluded the 4f class and read no target's own exclusion source by source); ADR 6533;
ADR 2536 and `keep-media` (`tests/archive/media_clips.rs`); `doc/questions/A48`. Clauses: ISO
19005-4 Annex A.2 and sections 6.3.1 and 6.9, cited by section; ISO 32000-2 §12.5.6.18, §13.2.3.2,
§13.2.4.2 and §13.4. Code: `crates/pdf-archive-convert/src/lib.rs` (`FOUR_F_CLIP_NOT_FILED`),
`crates/pdf-archive-convert/src/prepare/annotations_and_attachments.rs` (`played_clip`,
`plays_a_held_clip`). Test: `media_clips::a_held_clip_is_named_where_four_f_is_refused`.

## The ranking, over the 29 part 4 sources ADR 6253 named

After ADR 6533 the 87 conversions at 4, 4f and 4e write 38. Outright, only two rows refuse any of
them: ADR 2748's ModDate row (two sources, which stays) and `embedded-files/pdfa-4f-carries-embedded-files`,
which refuses 28 at 4f and is the only row refused in 17. ADR 6301's classes refuse none of them;
the rest is authorisation, which is the operator's.

## The reading

Annex A.2 asks a PDF/A-4f file to state an `/EmbeddedFiles` key in its catalog's name dictionary;
pdf-issues #630 left it unchanged. It is the one requirement a document fails by holding nothing,
and the refusal says so and sends the document to PDF/A-4. Read source by source, 26 of the 28 hold
no embedded file stream at all (a census of `/EF`, `/EmbeddedFile` and `/EmbeddedFiles` over each
decompressed file, which fires on the other three); for them the refusal is true and **stands**:
an attachment would be content no source states. The other two, the Cabinet of Horrors' AVI and
QuickTime files, hold their clip as an embedded file inside a Screen annotation's media rendition.
Section 6.3.1 has the annotation removed, and the refusal told them they held nothing.

## Decision

Where the 4f row failed and an annotation the section 6.3.1 removal takes plays a clip whose
specification holds an `/EF` (the walk `keep-media` already files by), the row is refused with a
sentence that says the document holds the clip and names the operator's row: `remedy = "preserve"`
with `keep-media = "attach"` at `annotations/subtype-defined-in-iso-32000-2`, qualified to `4f`.
Keeping the clip is the operator's choice, as it was; it is typed `not-built-yet`, as ADR 6301
typed `write-mode` and `winner`, because nothing here decides it by default.

## Consequences

- No conversion moves by default: the 87 exit and refuse as before, the two sources' sentence aside.
- Under the named row, `--authorise interactive-behaviour` and `--authorise tagging-of-preserved-marks`,
  both sources write at 4f and 4e. veraPDF 1.30.3 passes the AVI file's two outputs and fails the
  QuickTime file's at its rule 6.9-1: that clip's embedded file stream states no `/Subtype`, which
  this validator binds only on an associated file (`embedded-files/associated-file-media-type`).
  Which reading section 6.9 states is the validator's question, and its text is not in this tree.
