# 3945 — A redaction reads its written file back before it reports one

Session 2329. Status: **accepted**. Context: ADRs 3717, 3725, 1195; review 2324 finding D09;
ISO 32000-2 §12.5.6.23; `doc/questions/A834`.

## The decision

`redact` serialises the output into memory, opens those bytes again (with the owner password
where it is protected), and walks each redacted page once more under its own region with the
removal's own walk (`redact/verify.rs`). The output reaches the sink only if that walk finds no
code placed in the region, no image sample under the region that clearing would change, and no
inline image whose splice would change. Anything found refuses the redaction with
`Refusal::Assembly`, naming the page and the object. The walk stops where the `/RO` forms drawn
over the region begin, because their marks are placed there by right.

## What it does not check, and why

A painted path's cut and a shading's destroyed located data are geometry each walk writes again,
so walking them twice proves nothing. ADR 1195's margin proof remains their check. A carrier the
walk does not enter is unread by both walks. The test side is independent of the removal:
`tests/redact.rs` runs a whole-file scan on every output. It reads what each region covered from
the source and searches every decoded stream, every string, the raw bytes, the codes placed in the
region and the image samples under it.

## Cost

Holding the output in memory costs one more copy of the output's bytes, and opening it again costs
one more walk of each redacted page. The round's record gives the figure measured on the corpus's
five `/Redact` fixtures. `redact` is an offline verb and is not on the launch path.

## Calibration

Two plants each failed the suite through both checks, and both plants were then reversed: a code
kept in `text.rs` (35 refusals by the read-back), and an image left uncleared in
`cleared_image_samples` (34).
