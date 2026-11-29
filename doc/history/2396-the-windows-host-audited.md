# 2396 — The Windows host audited

**What.** A read-only audit of `hosts/windows` (Quorra.App, the WinUI 3 window, and
Quorra.Interop, its P/Invoke declarations) against `crates/viewer-ffi/include/quorra.h` and the Rust
behind it, at main `8f01d8ddd`. Worked in the worktree `pdf-viewer-audit4`.

**Found.** Seven findings (`doc/reviews/2396-windows-host-audit.md`): 1 high, 3 medium, 3 low. The
high one is I01: three kinds of owed record (LIST_OPENS, OPEN_FILE, OPEN_URI) are read without
their text, so on Windows every link, launched file and clip the reader allows fails, and no combo
box drop-down opens. The header's comment on `quorra_owed_text` omits the same three kinds. I02 is
that one failing record discards the rest of its batch. I03 is that a non-library exception ends
the process.

**Held.** Marshalling (UTF-8, cdecl, one-byte bools, borrowed static strings never freed), the
release of every owning handle in a `finally` except I07's, the UI-thread-only use of every
handle, the restriction menu built from the shared rows, the dialogue slots, per-monitor scaling,
and the unpackaged self-contained build.

**Method.** The C# was read by range, together with the Rust it calls. A Sonnet census listed
the event handlers and form-control flags of five files, and its claims were re-read at the cited
lines before any was filed.

**Gates.** None ran. The round is read-only by its brief, it changed no code, and no Windows
toolchain is on this machine. No gate ran (0 of 0).
