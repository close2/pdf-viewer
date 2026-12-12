# 6789 — A lookup reads the names a binding holds

Session 2823. Status: **accepted and built** (`Vfs::names` in `crates/pdf-vfs/src/directory.rs`,
`PageNames::bound` in `crates/pdf-vfs/src/page_names.rs`). Answers ADR 6749's third cost.
A1404; ADRs 4240, 6749; `doc/todo/35` item 1.

## Context

The Windows face resolves a name without regard to case by reading its directory for the
spelling, through `Vfs::names`, which is `Vfs::list` without the renumbering (ADR 6749 point 5).
But `Vfs::names` of `pages/` answered the document's current positions while A1404's binding was
in force, and a binding's names are not those: after `0002.pdf` of six is deleted, the binding
holds `0001`, `0003` to `0006`, and the document five pages. `0006.pdf` still read the sixth page,
spelled exactly; `0006.PDF` was looked for among `0001` to `0005` and not found. The tombstone
`0002.pdf` was among them, and reached not-found only through the core's `stat` after it.

## Decision

1. **Read for a name, `pages/` names what answers.** Where `Vfs::names` is asked of `pages/` and a
   binding is in force, its entries are the binding's: every name the listing showed but a
   tombstone, and each name an append took, at the width the listing spelled them. Those are
   exactly the names `as_listed` resolves to a page, so a face finds every name the core would
   answer and none it would not.
2. **The fix is the core's, not the face's.** The face could have tried the names Windows was told
   about, but those are forgotten at every change of generation and a binding outlives one; the
   binding is the core's state, and the question "which names answer now" is the core's to say.
   `Vfs::list` is unchanged: a listing still shows positions and ends the binding.
3. **No other face sees a difference**: `Vfs::names` has the Windows face as its only caller, and
   with no binding in force, or for any other directory, its answer is what it was.

## Cost

- `Vfs::names` and `Vfs::list` now differ in their entries as well as in the renumbering, and only
  for `pages/` under a binding; the method's documentation says so.
