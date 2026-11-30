# 2404 — What an open allocates counts no page the loader made

Session 2404, 2026-11-30, lane 4. ADR 4055 argues it. Rounds 2371 and 2381 read
`PDF20_AN001-BPC.pdf`'s `open_anon_mib` at 1.004 against 0.5 .. 1.0 with the open unchanged.

- **The cause.** The figure was the open child's anonymous high-water, and that holds the pages
  the dynamic loader writes relocating the binary's writable segment (`.data.rel.ro`, 412 KB),
  whose number grows with code anywhere in the workspace.
- **Reproduced first.** Three builds of one tree differing only in an appended `#[used]` static
  (none; 2048 bytes of `.rodata`; 64 KiB of relocated `[&str; 4096]`), twelve open children of
  each on all six rows, interleaved: the 64 KiB static moved the old figure by 0.059 to 0.066 MiB
  on every row (AN001-BPC 0.992 to 1.055, past its ceiling). The `.rodata` shift happened to
  cross no page that changed the count, which is layout luck.
- **The fix** (`crates/viewer-ui/tests/launch_path.rs`): the open child reads its anonymous pages
  from `smaps_rollup` just before the open, and the figure is the high-water less that
  (`open_allocation_mib`). In both builds every row reads the same to the kibibyte in all twelve
  children: 0.324, 0.813, 2.969, 0.266, 0.117, 0.113 MiB.
- **`peak_anon_mib` reviewed, unchanged**: each child's figure is already its high-water less what
  it held once its device was up, and the loader's pages are in both.
- **Bands restated, because the quantity changed** (`doc/checks/launch-path.toml`): the file's
  allocation rule, rounded to a tenth of a mebibyte rather than half, since this child has no huge
  pages and a half would leave three rows a floor of 0.0, against the owner's `A32`.
- `script_first_run`'s reason for being a program of its own is restated: the gate binary stands
  for a host, and a host does not link the engine.
- Ledger: no clause; no row moved.

**Gates.** fmt 0; clippy `-D warnings --all-targets` (viewer-ui, pdf-script-worker, conformance)
0; `pdf-sandbox --bins` 0; nextest of the three 100 for one failure of this round's own (the
ADR named a path outside the tree; the path is gone), `cargo test -p conformance` after it 0;
rustdoc 0; launch counted half 0, 37 figures banded, none outside.
