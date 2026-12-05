# 2538 — The XPS package is one Windows accepts, and prints with its text

2026-12-05, worktree `pdf-viewer-lane6` on main at `03dbbdaa8`. CI is the instrument; no Windows here.

- **The refusal (ADR 4549).** CI run 47484041053: `CreatePackageFromStream1` returned `0x80520601`,
  `XPS_E_ABSOLUTE_REFERENCE` in `xpsobjectmodel_1.h` (the `windows` crate's `Win32::Storage::Xps`):
  markup naming parts by absolute path. ECMA-388 9.1.2–9.1.4 \[M2.80]–\[M2.82] say "by relative
  URI" and define the term nowhere; every example writes a relative path. The writer now writes
  `names::reference(from, to)` at all four sites; the reader's `resolve` refuses a scheme, a network
  or absolute path, an empty reference or `..` above the root (`ReadError::NotRelative`) and removes
  dot segments. Reader alone changed: the read-back tests failed `NotRelative`; writer fixed: pass.
- **The blank print (ADR 4551).** Accepted, the form printed with no glyph: each `<Glyphs>` became an
  empty `q … Q`. Six font variants spooled as they stood (`PrintQueue.AddJob`) isolated it: `fsType`
  0x0004 Preview & Print drops every CFF glyph (with or without the Restricted Font relationship);
  TrueType at 0x0004 prints as paths; 0x0000 and 0x0008 embed a `Type0` font with `ToUnicode`. The
  font states 0x0008 Editable, the relationship is gone, and the reader refuses any other `fsType`.
  Q1940 asks the owner whether Editable stands against a source font's own rights.
- **The `FontMatrix` (ADR 4550).** The `CFF ` table stated Technical Note 5176's default 1 000 units
  while `head` stated up to 16 384; it now states `1/units`, and the reader requires it. It was not
  the cause of the blank print (run 47491823818, which had it, printed blank).
- **CI runs** (branches `ci/round-2538-1` to `-8`): 1 the full workflow (print refused, then blank);
  2 print job only, artifacts kept (blank; `vector-page` too); 3 a PowerShell parse error; 4 and 5
  the font variants; 6 print job with the round's tree: `filled-form` passes `printed_check`
  (similarity 0.99999996, three values found); `vector-page` fails only "2 pages printed of one",
  which is its Table 147 `/NumCopies 2` honoured by the driver — `printed_check` (`print-windows`,
  not this round's) expects one page. 7 the same, the full workflow, with `check` and `test` red
  only because the probe's commit carried two submodules as symlinks; 8 the full workflow again.
- **Run 1's `test` job** failed on this round's own unattributed blockquote in `read.rs` (fixed);
  `stream-witness a_worker_that_over_sends_is_ended` did not fail there.
- **Ledger**: no ISO 32000 row moves; ECMA-388 is not ledgered.

**Gates.** fmt 0; clippy `-D warnings --all-targets` (`print-job`, `print-windows`, `viewer-core`,
`viewer-confined`) 0; `platform-check.sh --lint x86_64-pc-windows-gnu` 0; `pdf-sandbox --bins` 0;
nextest `--lib --bins --tests` of the same set 989 passed, 3 skipped, no manifest difference;
rustdoc 0; `fuzz` `cargo check --bins` 0; `cargo test -p conformance` 0.

**Left**: `printed_check` to expect `/NumCopies` pages (or the CI step `--copies 1`); Q1940.
