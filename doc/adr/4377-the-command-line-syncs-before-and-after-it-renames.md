# 4377 — The command line syncs each output before its rename and the directory after

Session 2512. Status: **accepted**. Context: review 2472 finding T05; ADR 4131 (an existing file is
replaced whole or not at all); `crates/pdf-vfs/src/replace.rs`, which already syncs both.

`FileSinks` renamed each hidden file onto its name with no `sync_all` on the file or the
directory. A rename is atomic for a running system and says nothing about the disk. After a power
loss, ext4 with `noauto_da_alloc` and XFS can leave the name with an empty or partial file while
the earlier file is already gone. That earlier file may be the input itself (`--replace-input`)
or the file a redaction replaces. The tree held two rules for one operation.

**Decision.** `FileSinks::commit` syncs each staged file before the rename or link that names it.
After every output is in place, it syncs each directory once, before the earlier files' kept links
are removed. A directory sync that fails takes the outputs back and says so, as a failed rename
does. Platforms whose standard library opens no directory skip that step. A `#[cfg(test)]`
journal records the order, and
`a_commit_syncs_each_file_before_its_rename_and_the_directory_after` asserts it. A crash cannot be
staged in a unit test, so the test checks the order.

**Cost.** One `fsync` per output and one per directory, paid once per run at the commit. Measured
on the NVMe build disk with a split of a generated 1 000-page document into 1 000 files (`dev`
build, the machine shared with three other rounds): 7.0, 8.1 and 7.5 s wall over three runs, and
`strace -f -c` counted 1 001 `fsync` calls costing 0.22 s in all (220 µs each), about 3 % of the
run. Not on the launch or turn path.
