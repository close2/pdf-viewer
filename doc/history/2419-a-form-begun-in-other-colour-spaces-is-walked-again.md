# 2419 — A form begun in other colour spaces is walked again, and a form read in part draws what it may

A fix round on main at `bb1bfea6c`, in the worktree `pdf-viewer-lane3`. It took the two gaps
round 2412 named and did not close (ADR 4083). Each got a test that was first run against the tree
without its fix. ADRs 4111 and 4112 record the decisions.

- **Colour spaces outside the revisit path (ADR 4111).** A form invoked again on one page in
  other colour spaces was not walked again. So a repair the interpreter makes under the second
  start went unfound. A form painted under `Lab` and named again as an annotation's appearance
  (initial `DeviceGray`) was written unchanged by `as-shown` as conforming. Test
  `archive/repaired_operators.rs::a_form_reached_along_another_route_in_another_space_is_judged_in_no_space`
  failed on that route. `Walk::visited` is now keyed by the starting component counts, so such a
  form is walked again. The colour-space half of ADR 4083's transitive clearing is removed. It
  also missed a stroking space a parent left inherited while setting its own fill. Survey test
  `a_form_begun_in_other_spaces_is_walked_again_with_what_it_hands_them_to` shows that case. Another
  page, a soft mask's group and a tiling cell already stood. A form past the survey's depth is
  covered by `as_drawn`'s proof. Test `a_form_painted_past_the_surveys_depth_is_judged_in_no_space`
  passed before the change and is kept.
- **A truncated form's prefix (ADR 4112).** `decoded_stream_data` returns a cut Flate stream's
  prefix and drops the damage. `undrawn`'s `draw()` now reads a form through
  `decoded_stream_data_reported`. It reaches every resource entry on a refusal or on damage. Test
  `redact.rs::a_form_whose_content_does_not_decode_whole_keeps_the_form_it_may_draw` failed:
  `SECRET` was in no stream.

Ledger: 8.6.8 and 8.10.1 remain `implemented`, and 12.5.6.23 remains `departed`.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p pdf-archive -p
pdf-transform` with their reverse dependents (`pdf-vfs`, `viewer-core`, `viewer-host`,
`viewer-ffi`, `pdf-retrieve`); `pdf-sandbox --bins` 0; nextest `--lib --bins --tests` of the same
set 0 (3424 passed, no failure against `expected-failures-current.json`); rustdoc of `pdf-archive`
and `pdf-transform` 0; `cargo test -p conformance` 0 after this paragraph was added; it was 101
before it, for this record's missing gates line.
