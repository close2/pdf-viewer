# 4158 — A commit announces every directory it can change

Session 2430. Status: **accepted**. Context: review 2395 finding F08; RFC 0003 sections 5.2 and 5.4.

RFC 0003 section 5.4 gives the KIO face "a KDirNotify emission so file managers refresh", and the
face emitted none: after a deletion Dolphin kept the deleted name and every later page's old
ordinal. KIO's client jobs announce only the names they touched, and a commit here renumbers every
per-page directory at once.

After each commit the face asks `quorra_vfs_directories` — the root, the directories it lists, and
the directories those list, as paths — before and after, and emits `FilesRemoved` for each held
before and not after (with the deleted name itself) and `FilesAdded` for each held after. A file
manager re-lists only the directories it shows, so announcing all of them costs nothing where
nobody looks. The deepest level (`images/0003`) is named from its parent and not listed, and
`pages/` is never listed for this, since its listing renumbers (A1404) and an announcement must not
move the names a person is still using; the layout says which directories hold directories.

The KIO harness runs under `dbus-run-session` where it exists, listens as `KDirLister` does, and
checks that a deletion announces `/pages`, `/images`, `/text` and `/images/0004` and removes
`/images/0005`. Where the session bus is absent the test says so and checks the rest.
