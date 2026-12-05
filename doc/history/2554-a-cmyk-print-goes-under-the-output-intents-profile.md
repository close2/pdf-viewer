# 2554 — A CMYK print goes under the output intent's profile

2026-12-05, worktree `pdf-viewer-lane6` on main at `0625d10a5`. Record 2549's left; A1835.

- **ADR 4621 point 2 built (ADR 4665).** A print interpretation marks a `DeviceCMYK` fill, stroke
  or glyph under the CMYK `/DestOutputProfile` of the output intent the oracle drew it through —
  the interpreter's own `output_intent`, page-level first by §14.11.5's `shall`, else the
  catalog's, the first parseable of the array (NOTE 1 leaves the choice open) — on ADR 4625's
  conditions and counts. With no four-component intent the colour is §10.4.2.5's conversion,
  neither marked nor counted (ADR 4621 point 3).
- **The intent's profile keeps its bytes** (`icc::Profile::with_source` in
  `output_intent::first_usable`), as an `ICCBased` space's do.
- **`DefaultCMYK`** needs no code (ADR 4621 point 1): §8.6.5.6 makes the selection `ICCBased`,
  which ADR 4625 already marks; a test holds it.
- **Tests first**: `colour_suite`'s `print_colour_marks` gained four (catalog and page intents,
  the painted colour equal to the read-back's conversion; no intent; `DefaultCMYK`; a translucent
  one counted). The two intent tests failed on main's source, then passed. `print-job`'s
  `native_colour` holds a four-channel `ContextColor` reading back within `LEVEL_BOUND`.
- **Fixtures**: `devicecmyk-intent` and `defaultcmyk-colour` (the assumed-inks v2 CMYK profile)
  in `print-windows`' shared fixtures, `print_fixtures`, both `print-windows` test files, and
  `ci.yml`'s Windows loop with `--native-colour`; `printed_check` speaks of marked fills.
- **CI**: not pushed — the round's launch said not to push; the `ci/round-2554-*` dispatch is left.
- **Ledger**: no row moves (§8.6.5.6 and §14.11.5 stay `implemented`; ECMA-388 is not ledgered).

**Gates.** fmt (after one rustfmt of three files), clippy `-D warnings --all-targets` over
`pdf-model print-job print-windows viewer-ffi viewer-confined`, the Windows gnu lint,
`print-windows`' msvc clippy, `pdf-sandbox --bins` and rustdoc exit 0. nextest `-j 8` of the set
3 679 of 3 685 first: six `viewer-ffi` window tests found no `pdf-media-worker` or
`quorra-transform-worker` in this lane's build directory; built, the six pass (exit 0).
Conformance exit 101 on this record's then-empty Gates paragraph alone, then 0.

**Left**, in order: push `ci/round-2554-*` and dispatch `ci.yml` for the first Windows run of
`iccbased-colour`, `devicecmyk-intent` and `defaultcmyk-colour`; ADR 4621's consequence, a
PrintTicket naming the intent's profile (section 15.1.7's output-ready path), not written.
