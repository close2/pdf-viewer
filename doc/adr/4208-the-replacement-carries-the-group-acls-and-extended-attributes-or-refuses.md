# 4208 — The replacement carries the group, the ACLs and the extended attributes, or refuses

Session 2443. Status: **accepted**. Context: review 2395 finding F07 (the attributes rounds 2403
and 2425 left); ADR 4207; `doc/stack.md`'s sandboxing row (`rustix`).

**The finding.** A commit is a rename of a new inode over the document, and a new inode carries
nothing the old one held but what is copied onto it. Round 2403 copied the mode. The group became
the committing process's, and a POSIX ACL and every extended attribute — an `xdg` origin URL, a
`user.*` tag a file manager set, a `security.*` label — were dropped without a word.

**The decision** (`replace::carry`). Before a byte is written, the replacement is given the
document's group (`fchown(2)` with no owner), then every extended attribute this process can list
on the open document (`flistxattr`, `fgetxattr`, `fsetxattr` on descriptors) — which on Linux
includes the access ACL, stored as `system.posix_acl_access` — and the mode last, because a change
of group clears the set-group-ID bit and a written ACL rewrites the mode's group bits. An attribute
that cannot be carried — a group this process is not a member of, an attribute it may list but not
set — refuses the commit by name: `CommitError::Unkept` and `VfsError::Unkept` carry the attribute
in words and the file system's error, the face answers `EPERM`, and the document is untouched
because the rename has not happened. A replacement that quietly lost an ACL would be a permission
change nobody asked for.

**Not carried, stated.** The owner: changing it needs privilege, and a privileged process has no
business serving a mount. `trusted.*` attributes: the kernel lists them only to a privileged
process, so an unprivileged mount cannot see them to carry or refuse. Extended attributes on
platforms other than Linux: the group and mode are carried on every Unix, the attributes only
where `rustix`'s calls are used.

**The dependency.** `rustix`, already in the workspace for the sandbox, with its `fs` feature on
Linux only: safe wrappers over the raw system calls, no C beneath them, and `pdf-vfs` keeps
`#![forbid(unsafe_code)]`. The `xattr` crate was not taken: it is a wrapper over the same calls
and would be a second dependency for what `rustix` already offers.
