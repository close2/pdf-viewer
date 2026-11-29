# 4031 — One writer saves every file a window writes, and never over anything

Session 2382. Status: **accepted**. Context: review 2378 findings A01, A03, A04 and A12; ADR 3202
(the media hand-off's private writer); `doc/questions/Q1342` (open: ask where, or beside the
document); ISO 32000-2 §7.11.3 Table 43, §12.5.6.15, §7.5.6.

Every window wrote an attachment and an update with `std::fs::write`, which truncates what is there
and follows a symbolic link, under a name cleaned three different ways — one of which fell back to
the raw string, one to the current directory. Two ZUGFeRD invoices in one folder left one
`factur-x.xml`; an attachment named as its container truncated the open document.

`viewer_host::saving` is now the one writer: `extracted` for §7.11.4's file, `saved` for §7.5.6's
update, used by the `NativeWindow` default (gtk, qt, the FFI window and therefore WinUI), `quorra`
and `quorra-confined`. It opens with `create_new` (`O_CREAT | O_EXCL`: never over a file, never
through a link), takes the next free `name (n).ext` on a collision and says it, never takes the
open document, and checks the path is a child of the directory as canonicalised.

`saving::file_name` is the one sanitiser, and `Named::embedded` uses it too. It builds on
`pdf_transform::pattern::sanitise` (separators, controls, Windows' `<>:"|?*` — the colon being an
NTFS stream) and adds what a saved file needs beyond a pattern's output: the last component of
either separator, a refusal for `..`, `.`, empty, a drive alone and a share root, trailing dots and
spaces removed, a leading dot removed (a visible name, never a dotfile), and a `_` before a Windows
device name. Every change is said.

**Platforms, and what is written down as not done**: Windows gets a Mark of the Web
(`Zone.Identifier`, `ZoneId=3`), compiled only there. macOS's quarantine attribute needs an
extended-attribute call std lacks and this crate forbids `unsafe`, so none is written; Linux
desktops honour no mark. A file whose name (`RUN_BY_HANDLERS`) or first bytes say it runs is said
to be a program on every platform.

**Cost**: a second save of one document writes `x.edited (2).pdf` rather than replacing
`x.edited.pdf`; a person tidies them. An embedded document's tab saves under its own name and so
never over its container's update (A12) — by the writer, not by a second naming rule.

Tests: `saving::tests` in `viewer-host`.
