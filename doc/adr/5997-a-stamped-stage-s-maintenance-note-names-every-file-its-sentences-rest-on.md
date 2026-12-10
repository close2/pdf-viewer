# 5997 — A stamped stage's Maintenance note names every file its sentences rest on

Status: **accepted**. Review 2321 (G3-page, W09–W11, W22–W27); ADR 5966; `doc/questions/A2193`.

## Context

ADR 5966 makes a stage's Maintenance note its dependency list: the stamp hashes the files the note
names, and nothing else. Re-reading the page walk stage by stage against the code found sentences that
rest on files their note did not name. Stage 1's decryption is in `pdf-syntax/src/document/encryption.rs`
and its image codecs leave for `pdf-model/src/image.rs` and `pdf-sandbox`. Stage 5's coverage lanes are
`raster-gpu/src/startup.rs`'s, and the window's choice between them is `viewer-device`'s. Stage 7's
hosts reach the device through `viewer-gtk` and `viewer-qt`, and its stale stand-in is
`viewer-device/src/stale.rs`. A note written as "`document.rs` with `document/`" names the directory
only by a short path, which check 1 does not locate, so the directory went unhashed while the sentence
claimed it. A stamp over such a note would certify sentences whose files could move unnoticed, which is
the drift review 2321 measured.

## Decision

1. **A stage's note names every file a claim in the stage's prose or diagram rests on**, not only the
   files the stage's title suggests. The test is the sentence: if the claim would become false when
   that file changed, the file is in the note.
2. **A directory is named by its full path** (`crates/pdf-syntax/src/document/`). Then it is located,
   and the stamp hashes every file under it.
3. **The page walk is the first walk stamped this way**, every stage at once, in the change that takes
   it out of `UNSTAMPED`. The five walks still listed there follow the same rule when their re-reads
   land.

## Consequences

A wider note is a wider re-read obligation. A round that edits `pdf-sandbox/src/lib.rs`,
`viewer-device/src/renderer/sharp.rs` or `raster-gpu/src/startup.rs` now owes a re-read of the stage
that names it. That is the price ADR 5966 accepted, and it is paid only where a sentence really
depends on the file. A note that names a file no sentence uses is the opposite fault, and the same
re-read removes it.
