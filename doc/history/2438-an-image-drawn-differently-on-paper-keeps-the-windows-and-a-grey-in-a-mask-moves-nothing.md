# 2438 — An image drawn differently on paper keeps the window's, and a grey in a mask moves nothing

Round 2438, in the worktree `pdf-viewer-lane4`, on main at `6946ea38f`. It built the two archive items
round 2427 left, each still unbuilt at HEAD. ADRs 4187 and 4188; pointer lines added to 4143 and 4146.

- **Screen and paper differ** (ADR 4187): `archive/shown_alternates.rs` refused such an image by name.
  It now writes the window's rendition — ISO 19005-2 and -4 section 6.9 have a reader draw the `D`
  configuration's state on paper as on screen — and the printed image is the new loss
  `printed-rendition`: `as-shown` takes it, `state-every-loss` states it, `as-if-printed` stops. Tests:
  `shown_alternate.rs` (against HEAD's code, read and not run: refused by name).
- **The grey loss narrowed** (ADR 4188): the survey takes a soft mask's group `CS` as the blending
  space of what it paints, isolated or not (§11.5.3, Table 142); `composited_in_four` asks the colours
  alone; the loss `grey-as-the-press-black` is stated only where a grey with no default is painted
  outside a four-component space, a group blends in `DeviceGray`, or the survey stopped short. Tests:
  the survey's `a_soft_masks_group_is_the_blending_space_of_what_it_paints_isolated_or_not` (run against
  HEAD: `None` where `Some(Device(Cmyk))` was wanted); `drawn_through_the_intent.rs`, grey in the mask
  alone (no loss), beside it on the page (the loss), and beside a mask painting ink (the default).

veraPDF 1.30.3, `--flavour 2b` and `4`: the two alternate and three grey fixtures' outputs, 10 of 10 PASS.

Ledger: §8.9.5.4 and §11.5.3 rows unchanged in state; no row moved.

Left: nothing of these two items.

**Gates.** Over `-p pdf-archive -p pdf-transform`: fmt 0; clippy `-D warnings --all-targets` 0; `cargo
build -p pdf-sandbox --bins` 0; nextest `--lib --bins --tests` under `xvfb-run -a` 0 (2002 passed, 33
skipped), and of the reverse dependents `pdf-vfs`, `viewer-core`, `viewer-host`, `viewer-ffi` 0 (1462
passed, 7 skipped); nothing against `expected-failures-current.json`; rustdoc `-D warnings
--document-private-items` 0; `cd fuzz && cargo check --bins` 0; `cargo test -p conformance` 0. Ignored
corpus tests: `pdf-archive`'s `corpus` 0 (1 passed) and `archive_corpus` 0 (8 passed). No launch: `pdf-model`
is untouched.
