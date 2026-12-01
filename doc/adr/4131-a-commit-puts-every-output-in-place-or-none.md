# 4131 — A commit puts every output in place, or none

Session 2424. Status: **accepted**. Context: review 2397 finding C09; ADR 3812 (outputs staged and
renamed), ADR 4047 (what a name may replace).

`quorra-transform`'s `FileSinks::commit` renamed its staged files onto their names one by one, so
a failure at the k-th left the k-1 before it in place, each having replaced what its name held,
and the run's error named only the one that failed. The commit now keeps the file a name holds
under a hidden `.name.pid-n.kept` link beside it before renaming onto the name, and on a failure
takes back what it placed, last first: a kept file is renamed back, and a name that held nothing
is emptied. The error says which output failed and that no output was put in place, or names each
name it could not give back and where its earlier file is kept. On success the kept links are
removed. A file system without hard links gets a copy as the kept file.

**What it cannot promise, stated in the code's documentation rather than hidden**: between the first
rename and a take-back, a reader of an earlier name sees this run's file; a take-back can itself
fail; and a run killed mid-commit, or between `open` and `commit`, leaves its `.partial` and
`.kept` files beside the names. Nothing sweeps them at start — a sweep by dead process id would
delete files this process did not write, and a `.kept` file is a person's earlier document.

Rejected: checking every name before the first rename and renaming only then. It narrows the
window and does not close it (the pass that failed here was a directory appearing between the
check and the rename), so it would be a promise the file system does not keep.
