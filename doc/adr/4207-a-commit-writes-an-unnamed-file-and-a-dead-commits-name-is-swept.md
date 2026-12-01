# 4207 — A commit writes an unnamed file, and a dead commit's name is swept by the next

Session 2443. Status: **accepted**. Context: review 2395 finding F06 (its crash leftover, which
rounds 2403 and 2425 left); RFC 0003 section 5.4; ADRs 4053 and 4137.

**The finding.** `Backing::commit_over` replaced the document by writing a hidden file beside it
(`.<name>.pdfvfs-<pid>-<ticket>`) and renaming it over the document. Round 2403 made that file
`create_new` with the document's mode; a process killed between the create and the rename still
left it there for ever — up to the document's whole size, once per crash, readable as a PDF by
anybody who listed hidden files.

**The decision** (`crates/pdf-vfs/src/replace.rs`). On Linux the bytes go into a file with no name
(`open(2)` with `O_TMPFILE` in the document's directory), which is named — `linkat(2)` through
`/proc/self/fd`, since `AT_EMPTY_PATH` needs `CAP_DAC_READ_SEARCH` — only once its bytes are synced,
the instant before the rename. A process killed while it writes leaves an inode with no directory
entry, and the file system frees it with the descriptor. A file system without unnamed files
(`EOPNOTSUPP`), a system without `/proc`, and every other platform take the named route from the
first byte. On both routes the next commit of the same document removes every name of exactly that
shape (`replace::sweep`), under the exclusive `flock` every commit holds and after `still_named` has
confirmed the locked file is the one the path names: a commit creates its name under the same lock
on the same file and the rename gives the path a new file before the lock goes, so no live commit
can own such a name then. `FileBacking::commit` takes the same lock for the same reason.

**What it costs.** One `read_dir` of the document's directory per commit. A name matching the shape
exactly (prefix, process number, hyphen, ticket) is removed even if a person made it; the prefix is
a hidden name derived from the document's and the shape is this crate's own.

**Rejected.** A sweep by process liveness (`kill(pid, 0)`): process numbers are reused, and a name
from another machine on a shared file system has no process here to ask. The sweep alone, without
`O_TMPFILE`: it leaves a dead commit's bytes on the disk until the document is next committed,
which may be never.
