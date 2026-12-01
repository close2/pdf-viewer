# 4232 — The FUSE face's open for writing of a page replaces it

Session 2449. Status: **accepted**. Context: A1532; ADRs 0864, 4155, 4231; RFC 0003 section 5.2.

`cp new.pdf mnt/pages/0002.pdf` onto a name that exists issues `open(O_WRONLY|O_TRUNC)`, not
`create`, and `fuser` does not negotiate `FUSE_ATOMIC_O_TRUNC`, so the kernel strips `O_TRUNC`
from the open's flags and sends it as a size-zero `setattr` afterwards (`Face::truncate_at`). The
face cannot see `O_TRUNC` at the open, and does not need to: an open for writing reaches it only
for a name the tree already showed — the kernel answers a new name with `create` — and a staged
write starts empty whatever its flags. So `Face::open` with write intent now calls
`Vfs::create_replacing`, and the page is replaced by the copied pages (ADR 4231); `Face::create`
keeps calling `Vfs::create`, which in `pages/` is an insertion and through a face an append. Every
other row's open for writing means what it did: `meta/info.json` sets its entries, an embedded
file's name is `EEXIST`, a derived file refuses at the open.

Before this the open inserted before the page, which A1532 overruled: the two faces now agree that
a copy onto a page replaces it. The commit's warnings, the §7.5.6 note that the replaced page's
bytes stay in the file among them, go to the mount's log as every commit's do.

**Rejected.** Reading `O_TRUNC` from the open's flags: the kernel removes it without atomic
truncation, and negotiating `FUSE_ATOMIC_O_TRUNC` would move the truncation into the open for one
bit this face can infer.
