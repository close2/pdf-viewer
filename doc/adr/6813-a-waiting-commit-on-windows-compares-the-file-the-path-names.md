# 6813 — A waiting commit on Windows compares the file the path names with the one it locked

Session 2826. Status: **accepted and built** (`crates/pdf-vfs/src/generation.rs`'s non-Unix
`still_named`, its test `a_file_renamed_over_the_held_one_is_no_longer_named`, CI's Windows job
running `a_identity`). Review 2395's F02; ADRs 4207, 6790; `doc/todo/35` item 3.

## Context

`FileBacking::commit_over` is the transaction two mounts of one document serialise their §7.5.6
updates through: open the document, take an exclusive lock on it, ask whether the path still names
the locked file, read the key through the locked handle, compare it with the generation the update
was computed from, and rename the update over the path. A second mount that opened the document
before the first commit's rename waits on the lock of a file the rename then replaces.

On Unix `still_named` compares device and inode, so the waiter finds the path naming another file
and is `Moved` (`ESTALE`). On every other system it answered `true`, on the reading that the key,
read next, is the whole answer there. It is not: the key is read through the held handle, and the
replaced file keeps the key it had, which is the generation the waiter computed from. Windows lets
a rename replace a file another handle has open (the standard library opens with
`FILE_SHARE_DELETE`), so on the notebook both commits answered `Ok` and the first one's embedded
file was gone, 3 runs of 3 (session 2823's record).

## Decision

1. **Off Unix, `still_named` compares attributes of the file the path names now with the held
   one's**: length, modification time and creation time. Every update this program commits
   appends a section, so the length differs after every commit of its own; a foreign replacement of
   the same length and the same times is the generation key's own stated limit.
2. **Attributes, not a second key.** `LockFileEx`'s lock belongs to the handle that took it, so a
   read of the tail through a handle the path opens fresh is refused with a lock violation while
   the path still names the locked file — every ordinary commit would fail. A query of attributes
   reads no locked byte.
3. **Unix keeps device and inode**, and its tests are unchanged.

## Cost

A file identity (volume serial and file index) would be exact; the standard library's accessors
for it are unstable, and calling `GetFileInformationByHandle` needs `unsafe`, which `pdf-vfs`
forbids. Taken when either changes: the test already states the property.
