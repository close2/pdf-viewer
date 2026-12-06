# 2569 — The print verdict and the hosts' controls name fields by links

2026-12-06, worked in the worktree `pdf-viewer-lane5`, on branch `round-2569` at `22bf9e6f0`.
Record 2565's left items: review 2496's B01 under the owner's A1744, after ADRs 4693 and 4741.

- Witnesses first, each B01's chain (4096 fields, each `/T` one shared 64 KiB string).
  pdf-model `tests/hostile_forms.rs`'s print verdict over the chain's printed page (64 MiB
  counted): on main refused a 2 MiB allocation at the ceiling; now every field is checked and
  named, none written out, peak 13.6 MB in 0.16 s. viewer-gtk `controls::deep_names`: with the
  tooltip set as text, 64 levels were 0.53 s and a 510 MB high-water mark, and the test fails on
  the text it finds; now 64 levels are 61 ms at 105 MB and 4096 are 1.1 s at 174 MB (the whole GTK
  test process). viewer-qt `host::tests::deep_names` opens the chain: main's shape (name and
  tooltip text per control, each update) was 195 ms and 307 MB on 64 levels; now 4096 controls
  are described in 1.3 ms at 61.5 MB. viewer-confined `deep_names` carries 4096 verdicts.
- ADR 4761: `FieldOnPaper::field` is a `NameOnPaper` — the `QualifiedName` and a `OnceLock` for
  its text; `sentence` writes the name into the sentence a job says. It reads as `&str`, made on
  first read, because `print-windows`'s read-back (another lane's crate) reads it as text. The
  wire carries the verdicts' names as ADR 4741's table (`panels::encode_name_links`).
- ADR 4762: viewer-gtk's `FieldChange` carries the link, made text where the command is sent;
  tooltips answer `query-tooltip`; viewer-qt's `QtControl` loses `field` and `tooltip` for
  `named`, and the window asks `Host::control_name` on `QEvent::ToolTip`. An assistive technology
  gets the name as text while one listens: GTK's bridge `attended`, Qt's `isActive()` and an
  `ActivationObserver`.
- Left as text: the Windows read-back's `FieldText::name` (`print-job`, `print-windows`), and the
  accessible names while an assistive technology listens; `Answer::Field`, edit commands and
  `Event::ListOpens` as before, one name each.

**Gates.** Over pdf-model, viewer-confined, viewer-core, viewer-gtk, viewer-qt, print-job,
viewer-ffi and viewer-host: fmt, clippy `-D warnings --all-targets` (after two viewer-qt findings),
the engine clippy, the Windows lint, the worker builds, rustdoc of the four edited crates and fuzz
exit 0. nextest 5186 run, 2 failed: viewer-gtk `shown_here`'s floating and full-screen clip windows,
record 2565's two, in no file this round touched. conformance exit 0.
