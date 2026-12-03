# 2503 — The save-a-copy question offers revision 6 beside the carried handler

2026-12-03, worktree `pdf-viewer-lane3`, on main at `38587efd4`. The owner's `doc/questions/A1635`
chose option 3 of Q1635: the copy under the source's own handler stays the one-press default, and
revision 6 is offered beside it. ADR 4331 records it.

**Where revision 6 is.** It is in `pdf-syntax` (`Protected::new` → `crypt::revision6`), not in
`pdf-transform`. So `fresh_copy` takes `CopyEncryption::{Carried, Revision6(Protection)}`, with no
new dependency edge and no second copy of the algorithm. `Document::handler_cipher` names the
source's weakest method, and `Event::FreshCopyOffered` carries it as `carried`.
`viewer_host::saving::fresh_copy_question` builds the words and both labels. It adds "weak, deprecated
in PDF 2.0" for `V2` and `AESV2` (Table 25).

**Shape and hosts.** The command is `Command::SaveFreshCopy { protection: CopyProtection }`, and a held
save keeps its `Secret`s in an `Arc`. The confined greeting is `PDFVCF21`. The C ABI gains
`quorra_save_fresh_copy_revision6` and `quorra_window_fresh_copy_revision6`, and the owed text puts
both labels first. GTK, Qt and WinUI each offer both copies in one dialogue: the carried copy is the
default, and revision 6 takes four entries (`revision6_refusal`). WinUI repeats that check in C#.
`quorra` and `quorra-confined` still offer no copy. WinUI's app was not compiled (its XAML build needs
Windows), but `Quorra.Interop` builds.

**Tests.** `pdf-syntax`: a revision 6 copy of the revision 2, 3 and 4 fixtures opens with each typed
password and with no other, and each source names RC4 40, RC4 128 or AES-128. `viewer-core`: the
offer carries RC4 40, and both copies open as stated. `viewer-host`: the labels and the check. GTK:
both buttons show, and revision 6 is enabled by matching entries. Qt: the bridge serves both labels.
Confined: every new shape round-trips.

Records: A1223 and ADR 4219 each gain one line. Ledger: no row moved (§7.6.4.4.7 and §7.6.4.4.8 list
the new test). Not on the launch or turn path: the copy is written only on a refused save.

**Gates.** Over `-p pdf-syntax -p pdf-model -p viewer-core -p viewer-host -p viewer-gtk -p viewer-qt
-p viewer-ffi -p viewer-confined -p viewer-ui`: fmt 0, clippy `-D warnings --all-targets` 0, rustdoc
`-D warnings --document-private-items` 0. `cargo check --workspace --all-targets` 0, and the workers
built 0. Nextest of those crates plus `pdf-fuse`, `pdf-transform`, `pdf-vfs`, `pdf-vfs-ffi`,
`viewer-accessibility` and `viewer-device` under `xvfb-run -a` passed 7487 of 7490. The 3 failures
were this change's (two `viewer-ffi` entry-point counts, and a Qt label not made by `plainLabel`).
After the fixes, the re-runs passed 940 of 940 for `viewer-ffi`, `viewer-qt` and `viewer-core`, and
548 of 548 for `pdf-syntax` and `viewer-gtk`. After the last Qt test edit, `viewer-qt` passed 81 of
81. `fuzz` `cargo check --bins` 0, `cargo test -p conformance` 0, and `dotnet build` of
`Quorra.Interop` 0.
