# 3992 — A signature's signed revision is a read-only tab

Session 2356. Status: **accepted**. Context: `doc/questions/A1198` (Q1198 option 1, the owner,
2026-11-28); review 2326 finding F13; ISO 32000-2 §12.8.1 NOTE 1, §7.5.6.

## The decision

§12.8.1 NOTE 1: "if the signature is valid, the state of the document can be recreated as it
existed at the time of signing". `pdf_signature::revision::Comparison::of` already opens that
prefix as an immutable `Document`; `viewer_core::Command::OpenSignedRevision { id, of, signature }`
opens the same bytes (`Comparison::signed_revision().bytes()`) through the ordinary `open`, so the
page is drawn by the page path every document takes, and marks the document `signed_view`. Every
edit and every save on it is `Event::Refused` before the reader's restriction levels are asked:
it is not a restriction a document asserts, and no level turns it off, because an edit would put a
document nobody signed under that signature's name. Copying and printing stay allowed.

`Query::Signatures` names each signature in one sentence (its place, Table 255's `/Name` and `/M`)
in the order the signature notes use (`notes::every_signature`). Shift with `o`
(`WindowAct::SignedRevision`, `QUORRA_ACT_SIGNED_REVISION`) opens the next one's revision in a tab
whose title is `<file> as <signature> signed it (read-only)` (`Named::signed_revision`), in all four
windows. A signature whose range is not a revision boundary, or a recovered file, is
`Comparison::of`'s refusal, said as the open's failure.

## Cost

One command, one question, one window act and one C constant. The tab is named by a path that is
not a file; nothing is written under it, because the view cannot be saved. A script in the
revision still runs at the reader's script level, and what it changes cannot be saved.
