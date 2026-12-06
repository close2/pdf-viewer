# 2558 — A field's name crosses to a host as a link, and its text is made where it is shown

2026-12-06, worked in the worktree `pdf-viewer-lane5`, on branch `round-2558` at `b6329b66d`.
Record 2553's left item 1: review 2496's B01 under the owner's A1744, after ADR 4657.

- The witness first: `pdf-model` `tests/hostile_forms.rs`,
  `a_page_of_the_deep_chains_widgets_names_each_field_by_one_link` — B01's chain of 4096 fields
  (each `/T 3 0 R`, one 64 KiB string) with every widget in one page's `/Annots`, described by
  `form::fields` under the counted allocator and the table's bounds (64 MiB, one second). On main
  the child was refused a 2.6 MB allocation at the ceiling (a name about 40 levels down) and died
  of `SIGABRT`; the names alone would have held about 512 GiB. Now it peaks at 12.8 MB in 0.25 s.
  The chain's builder is shared with 2553's witness, whose assertions are unchanged.
- ADR 4693: `FieldName::qualified` is a `QualifiedName`; `FieldName::shown` answers a `Cow<str>`;
  `FormField::partial` (pdf-model and viewer-core) is a method reading the link's own `/T`;
  `QualifiedName::{root, child, parse}` are public, and a name compares with `str` both ways.
- Found by the witness, not by search: with the text gone, `form::fields`' grouping of widgets in a
  `BTreeMap` keyed by name was 82 % of 0.84 s (`perf`), names far apart on one chain costing the
  links between them; it groups by the table's place now. A script's `ReadOnly`/`Required`
  override is looked up by comparing the name (`script_read_only_of`, `script_required_of`), and
  `widget_script_read_only` no longer writes a name out per widget drawn.
- Hosts: the per-frame control keys (viewer-ffi `Shown::controls`, viewer-gtk `Placed::key`,
  viewer-qt `Placement::key`) hold `QualifiedName`s; text is made for an edit command, a control's
  signals and tooltip, an accessibility node, the C ABI entry (unchanged), a format script, and the
  confined wire, which now writes a name as its parent's text and its partial name.
- Tests edited, types only: two owner audit tests (`annotation_clause12_5_spec_audit.rs`,
  `field_names_buttons_spec_audit.rs`, and viewer-gtk's `max_len_audit.rs`) and nine others read
  the name as text or the partial by its method; no expected value changed.

**Gates.** Over pdf-model, viewer-core, viewer-host, viewer-ffi, viewer-gtk, viewer-qt,
viewer-confined, viewer-ui and pdf-script: fmt, clippy `-D warnings --all-targets`, rustdoc and
the Windows lint exit 0 (the macOS lint stops in `ring`'s C build: no macOS compiler here);
nextest 5208 passed, 0 failed, `expected-failures-current.json`'s empty list; viewer-gtk `--lib`
55 passed; fuzz exit 0; conformance exit 0 once ADR 3477's census had two new defaults marked;
`state.sh launch` exit 0, 0 outside, on its third run. The first two exited 101 with every
printed figure inside: the hidden complaint was `bug1815476.pdf`'s script stage not finishing
under `callgrind` at a load of 40 (the example alone: `finished=0` once, `1` twice).

- Left: the confined wire, the C ABI and each GTK or Qt control still hold a field's text (the
  host's quadratic on B01's chain); `displayed_values` takes a format script's names as text.
