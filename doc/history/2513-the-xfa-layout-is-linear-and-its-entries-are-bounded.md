# 2513 — The XFA layout is linear in a page, its entries are bounded, and it is written in XFA's terms

2026-12-03, worked in the worktree `pdf-viewer-lane3`, on main at `7eee83a5f`. The round built
review 2489's XFA findings Z01, Z07, Z08, Z09 and Z11, in `xfa-form` (A1607) and `pdf-model`'s
XFA bridge. A failing test came first for each; every one failed on main's sources.

- Z01 (ADR 4381): `layout::Run` keeps each node's members' reach as they close, and
  `lay_members` groups a node's Form DOM children by template once. A counted test doubles a
  wide page of draws and subforms: main quadrupled the nodes looked at, now it doubles. A
  counter, not a processor-time bound: no child-runner harness has merged.
- Z08 and Z09 (ADR 4382): `xml::parse` and `FormDom::from_xdp` refuse past `MAX_PACKET_BYTES`
  before reading; a start tag past 128 attributes is refused; a repeated attribute name is
  refused as XML 1.0's fatal error; a numeric reference that is no `CharRef`, or names no legal
  `Char`, is kept as written and answered for. New fuzz target `xfa_layout` over `from_xdp`,
  `Template::read` and `lay_out`, seeded by `fuzz/seeds.sh` from the layout tests' fixtures.
- Z07 (ADR 4383): `datasets::Change`, `Kept` and their reasons are stated in XFA's terms, the
  module comments cite no ISO 32000 clause, and `pdf_model::view::writing::xfa_change` names the
  PDF clauses it maps from. The gate `the_xfa_crate_s_documentation_cites_no_iso_32000_clause`
  found 21 lines on main.
- Z11 (ADR 4384): an XFA redaction goes whole where a packet name repeats (array or stream form)
  or a stated `config` does not read; reading the form records that `config` at its stream as
  the new class `model/xfa-config-unreadable`, mapped in `pdf-archive` to section 5.1's row.

Ledger: K.2 stays `implemented` and names the two new redaction tests; §12.5.6.23 stays
`departed`.

Launch and turn: `lay_out` is called by tests and the fuzz target only. `xml::parse` runs at open
only for a hybrid form whose scripts the reader has turned on; it gains one length check and a
comparison per attribute.

Left, in order: Z02 to Z06 (a field's `ui` and picture, draw content, captions and `para`,
template defaults, prototypes: a layout round); Z10, Z12 to Z15.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over xfa-form, pdf-model, pdf-archive,
pdf-transform, pdf-formcalc and conformance 0; nextest of the first five `--lib --bins --tests` 0
(5496 passed;
the manifest expects no failure); rustdoc `-D warnings --document-private-items` of xfa-form and
pdf-model 0; `fuzz` `cargo check --bins` 0; `cargo test -p conformance --no-fail-fast` 0 after
`git add -N`.
