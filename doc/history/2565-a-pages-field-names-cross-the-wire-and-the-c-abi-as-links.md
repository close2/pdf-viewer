# 2565 — A page's field names cross the wire and the C ABI as links

2026-12-06, worked in the worktree `pdf-viewer-lane5`, on branch `round-2565` at `68b0f1cef`.
Record 2558's left items: review 2496's B01 under the owner's A1744, after ADRs 4657 and 4693.

- Witnesses first, each B01's chain (4096 fields, each `/T` one shared 64 KiB string) in a child
  under review 2498's harness: viewer-confined `protocol::tests::deep_names` (a 1 s processor
  bound, and a 64-level chain first as the memory guard — the crate forbids unsafe code, so the
  counting allocator cannot be its global one) and viewer-ffi `tests/hostile_field_names.rs`
  (64 MiB counted). On main the wire's 64-level message was 136 321 634 bytes, which the size
  formula reproduces exactly and extends to 549 898 721 281 bytes (512 GiB) for the whole chain;
  `Form::of` was refused a 2 MiB allocation at the ceiling. Now the whole chain's message is
  405 529 bytes, and `Form::of` peaks at 10.1 MB in 10 ms.
- ADR 4741: `pdf_model::view::NameLinks` places names as links, each link and each partial
  name's text once, keyed by address; `NameLinksReader` rebuilds them and refuses an index not
  written before it. The wire's `Fields` list is partial names, links, then fields naming a link.
  The C ABI adds `quorra_field_name_link`, `quorra_field_links_len`, `quorra_field_link` and
  `quorra_field_partial` (header, C# interop, and `c/open_a_page.c` rebuilding every fixture
  field's name from its links against `QUORRA_TEXT_QUALIFIED`); no call changed, so
  `QUORRA_ABI_VERSION` stays. `Form` keeps the `FieldName` and makes a field's qualified text on
  the first call for that field.
- ADR 4742: `displayed_values` takes `&QualifiedName`s, looks each up by `widgets_of`, and makes
  a name's text only inside the branch that runs a format script.
- Item 4, `/TU`: `alternative_name` already reads Table 226's `/TU` from the terminal field only,
  climbing lazily from the widget to the first dictionary with `/T`; nothing changed.
- Left as text, each one name: `Answer::Field`, edit commands, `Event::ListOpens`, and
  `pdf_model::printed::FieldOnPaper::field` (a print verdict list: per field, so quadratic on B01
  when printed — the next item), and each GTK or Qt control's text.

**Gates.** Over pdf-model, viewer-core, viewer-confined, viewer-ffi, viewer-host, viewer-gtk,
viewer-qt, viewer-ui and pdf-script: fmt, clippy `-D warnings --all-targets`, the engine clippy,
the Windows lint, rustdoc of the four edited crates and fuzz exit 0. nextest 5288 run, 64 failed:
62 for unbuilt worker programs and the two ABI counts this round moved (each passes once the
workers are built and the counts say 445 and 426), and two that still fail, viewer-gtk
`shown_here`'s floating and full-screen clip windows, whose rendition `pdf_model::media` judges a
sound — no file this round touched. conformance exit 0 once this paragraph stated its gates.
