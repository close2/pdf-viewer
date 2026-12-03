# 2517 — The XFA layout measures what a field and a draw state, and the template follows its prototypes

2026-12-03, worked in the worktree `pdf-viewer-lane3`, on main at `7f3d5fecc`. The round built
review 2489's XFA findings Z02 to Z06, Z13's first half and Z15, in `xfa-form` (A1607) and
`pdf-model`'s XFA bridge. A failing test came first for each, and every one failed on main's
sources (Z05 and Z06 against a copy of main's crate, the rest in the worktree before the code)
but Z13's, which calls `FormDom::node`, absent on main.

- Z06 (ADR 4407): `template::prototype` follows `use` and `usehref` by `#` ID as the template
  loads (pages 225-232): attributes, content and children inherited and matched by type and
  ordinal, chains, loops and bounds; SOM expressions and URIs are `Unfollowed` by name, and one on
  a container or `occur` makes `dynamic()` answer. ADR 4408: a prototyped template sends a
  redaction whole.
- Z05 (ADR 4412): a field's `value` content is its default, given where no data binds (page 182).
  Z13: `FormDom::node` reads a layout node's Form DOM node.
- Z02 (ADR 4409): a field is measured by its `ui` (Appendix B): a check box by its `checkButton`,
  a button by its caption; image, barcode, signature, password and rich-text fields declined; the
  value displayed through a choice list's items and the `format` picture. `lay_out` takes the
  `LocaleSet`; `xfa::merged_with_template` answers it, read only on that path.
- Z03 (ADR 4410): `Fixed` tells typed values (laid out as text), rich text and images (declined)
  and figures apart. Z04 (ADR 4411): captions take their region (Example 8.6) and `para`'s
  alignments, indents and spaces are set; the rest of `para` and inline captions are declined.
- Z15: `doc/todo/78` section 3 restated.

Ledger: K.2 stays `implemented` and names the new redaction test.

Launch and turn: `lay_out` runs from `xfa::generated::page_one` only, a generated page of a
`/NeedsRendering` form; `merged` (the launch gate's XFA read) reads no more packets than before.
A template that uses no prototype is read from its own tree, uncopied.

Left, in order: Z10, Z12, Z14; Z13's `border` and the widget drawing (todo/78 section 4b); SOM
references in `use`; rich text in a draw or caption.

**Gates.** fmt 0; the four workers' `--bins` build 0; clippy `-D warnings --all-targets` over
xfa-form and pdf-model 0; nextest of both `--lib --bins --tests` under `xvfb-run -a` 0 (3377
passed; the manifest expects no failure); rustdoc `-D warnings --document-private-items` of both 0;
`fuzz` `cargo check --bins` 0; `cargo test -p conformance --no-fail-fast` 0 after `git add -N`;
`xfa_layout` fuzzed unlocked from its seeds and two new ones, exit 0, no crash.
