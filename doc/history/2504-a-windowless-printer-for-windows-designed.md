# 2504 — A windowless printer for Windows is designed, and what a printed page holds is decided first

2026-12-03, worked in the worktree `pdf-viewer-lane6`, on main at `411d5451d`. This was a design
round: an RFC, four ADRs and a question, with no crate code. The owner asked for a library and an
executable that print PDFs on Windows without a window. They added two things the same day: a
"printer selection first" mode, and that a printed page must never lose a field's text, as an older
pdfium did.

- RFC 0017: `doc/rfc/0017-a-windowless-printer-for-windows-the-oracles-page-compressed-and-checked.md`.
- ADRs 4337 (annotations on paper), 4338 (field values on paper), 4339 (one interpretation for
  every route) and 4340 (the four checks).
- `doc/questions/Q1762` asks six things.

The blow-up was measured on this VM with Ghostscript 10.05.1 and poppler 25.03.0. The samples were
four bug-tracker files, ten tika-corpus files and the Ghent Output Suite. The bug-tracker files state
no licence, so they are linked from the RFC and never committed. RFC 0017 §2.3 holds the table and
names the device and options behind each column. What it showed:

- `mswinpr2`'s uncompressed page bitmaps are about 2 500 times the file at 600 dpi.
- PostScript and PCL XL are 10–150 times the file on transparency.
- A compressed raster at 300 dpi is 1–13 times the file.

So the proposal sends this program's own raster, compressed (an XPS package of PNG bands, or PNG
through `StretchDIBits`), and never an uncompressed GDI raster without a budget. CUPS work is not
recommended now.

The census found what makes print correct already built as one interpretation: `Purpose::Print`,
Table 167 in `annotation::displayed`, and field values from the view state. Three things are owed:

- No test prints a typed field value. That is ADR 4340's checks 1 and 2, and they come first.
- A stored `/V` whose appearance shows no text prints blank today. ADR 4338 point 3 repairs it,
  named.
- A silent job must refuse on a loss by default.

No ledger row changed. Q1762 question 6 asks for a sample of a gigabyte GDI spool, as none is public.

**Gates.** `cargo test -p conformance --no-fail-fast` ran after `git add -N`. Its first run failed
two record tests on this file: a path outside the tree, and no gates paragraph. Both were fixed
here, and the rerun exited 0. No crate changed, so there was no fmt,
clippy, nextest or rustdoc gate to run (0 of 0).
