# 7046 — The in-process abandoned bound stays on what starts, by the owner's word

Session 2855. Status: **accepted**. Owner's answer: `doc/questions/A2326` (option (a) of `Q2326`). Context:
CLAUDE.md principles 2 and 3; review 2317 finding C07; ADRs 1447, 3289, 6696. Code:
`crates/pdf-sandbox/src/in_process.rs` (`MAX_ABANDONED`).

## Decision

ADR 6696's shape stands as the owner's choice. `MAX_ABANDONED` bounds the decodes that **start**. A
document's images that overrun together are all abandoned. The most left running is `MAX_ABANDONED - 1` plus
the callers that were waiting at once, which on `rayon`'s pool is at most the pool's width. Every later decode
is refused. The excess is bounded by the machine, not by the document. Reserving a slot before each decode
(option (b)) would refuse a page's third ordinary JPEG. Holding the caller at abandonment (option (c)) would
turn a lost core into a hung page.

The exact bound belongs to the sandboxed path, which kills its worker and is the default
(`Isolation::Sandboxed`).

## Consequences

- Review 2317 finding C07 is closed as answered. Nothing was built.
- `MAX_ABANDONED`'s comment states the bound as the answer takes it: the pool's width, the machine and not the
  document, and the sandboxed path as the exact one.
- **Reopening trigger**: a JBIG2 or JPEG 2000 decoder here that can be asked to stop, which would make (b)'s
  exact bound free.
