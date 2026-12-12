# 5477 — The Windows face is a projection

Session 2659. Status: **accepted and built** (`crates/windows-projection`, `crates/pdf-projfs`); the first cost's question is answered by A2160, and the step is ADR 6790's `--install`.
RFC 0003 sections 5.3 to 5.5, 6 and 7; ADRs 5285, 5389, 5438; `doc/todo/35`; record 2654.

## Context

RFC 0003 has two faces, FUSE and KIO, and `pdf-vfs`'s worker was the last confined worker with no
Windows caller (`doc/todo/35`). Windows offers three ways to make a folder whose entries a program
answers: a kernel driver of somebody else's (WinFsp, Dokan), the Cloud Files API under
OneDrive's sync roots, and the Projected File System (ProjFS), which VFS for Git was built on.
The first is a C driver to install and trust, which principle 3 would have to justify. The second
is in every Windows and needs no administrator, but it is shaped for a remote store: a registered
sync root, placeholders created by the provider, transfers aligned to 4 KiB that the provider
issues, and the shell's cloud-state badges over every name. ProjFS asks the questions RFC 0003
section 7 says a face answers — list a directory, describe a name, give a file's bytes — and
asks before a delete, a rename, a link or a first write, which is section 5.3's loud refusal.

## Decision

1. **The Windows face is a ProjFS provider.** `pdf-projfs` is the face — `Projected`, a
   `windows_projection::Provider` over `pdf_vfs::Vfs`, and the program `quorrafs-projected
   <document.pdf> <root>` — and keeps `#![forbid(unsafe_code)]`. `windows-projection` holds the
   calls behind a safe face, reads no PDF byte, and knows nothing of `pdf-vfs`, as
   `windows-sandbox` does for the layers (ADR 5285).
2. **Every `Prj*` function is resolved at run time** from the system directory's
   `ProjectedFSLib.dll`. The library exists only where the optional feature `Client-ProjFS` is on,
   and an import of it would stop the program in the loader with no sentence of ours; resolved,
   its absence is `ProjectionError::Unavailable`, which names the feature and the command.
3. **The worker is confined.** The program asks every question of `ConfinedWorkers`, which
   starts `pdf-vfs-worker` under `Profile::Interpreter`'s layers (ADR 5389); the document
   crosses the pipe as bytes, since no descriptor does on Windows.
4. **Names are resolved without regard to case** and answered in the core's casing, which is the
   casing Windows keeps. A placeholder states the file's true size, which the core's `stat`
   generates the file to know (section 5.5), because Windows cuts every read to it; a listing
   states zero for a file, because Windows asks a size beside every name and a `stat` per entry
   would generate every page of `pages/` to list it.
5. **A changed document is forgotten by name.** Windows keeps placeholders and hydrated files and
   serves them without asking; the program polls the generation once a second, as the FUSE face's
   invalidation thread does, and `Projected::forget_all` has Windows delete every name it was told
   about, deepest first, keeping a file a person wrote into.
6. **The face writes nothing yet**, and says so at start and for every refusal. Delete, rename,
   link and a first write are each refused to the program that asked with "access denied", the
   sentence going to the face's log. A new file Windows reports only once it exists, so it cannot
   be refused: it stays in the folder, is never written into the document, its sentence says so,
   it may be deleted again, and `Projected::clear` removes it when the projection stops.
7. **The root is the program's**: it must not exist, is made and marked under a fresh identity,
   and is removed when standard input ends, so no answer outlives the projection that gave it.

## Cost

- **ProjFS is an optional feature an administrator turns on once** (`Enable-WindowsOptionalFeature
  -Online -FeatureName Client-ProjFS`; on the notebook it needed no restart). The Cloud Files API
  would need nothing; Q2160 asks the owner whether that is acceptable for a shipped face.
- Section 5.2's writes are the FUSE face's alone until a closed-and-modified file is mapped onto
  `Vfs::create` and `Vfs::flush`.
- A run killed before its input ends leaves the root, and the next run over it is refused.
- A listing shows a size of zero for a file nobody has opened (`dir`, Explorer), until its first
  open makes the placeholder.
- Windows asks the provider nothing about what the provider's own process does in the root, so a
  test of the refusals acts from a child process.
