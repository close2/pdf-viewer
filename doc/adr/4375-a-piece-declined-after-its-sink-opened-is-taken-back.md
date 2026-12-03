# 4375 — A piece declined after its sink opened is taken back before the commit

Session 2512. Status: **accepted**. Context: review 2472 finding T01; ADRs 3812 and 4131 (an
output is put in place whole, or not at all); `doc/questions/A1413`.

`split` writes each piece to its own sink and declines a piece by name while the others go on. A
piece whose `Protect::write` failed after its sink opened was declined like one that never
opened, so the run answered `Ok`, `convert` committed, and `FileSinks::commit` renamed that
piece's hidden file, which the serializer had written part of, onto its name. A name that held a
file the person kept was left holding a truncated PDF, under a report that called the piece
refused. The confined broker committed every sink it opened in the same way.

**Decision.** `Sinks` gains `discard(name)`: the output called `name`, opened by this pass and
with its writer dropped, is taken back, so the commit puts in place only what is whole.

- `FileSinks` removes the hidden file and marks the output taken back. It stays in the list, so
  its name is still one this pass used and its position is not given to another hidden file.
  The commit and the drop skip it.
- `MemorySinks` drops the output from what `into_outputs` answers.
- The confined route carries it as `SINK_DISCARD` (0x27, the name). The broker admits only a name
  this pass opened.
- The default refuses (`Unsupported`), because standard output has handed its bytes on. `split`
  then fails the run (`Problem::Sink`) rather than answer with a part under the name.

**Why not fail the run whenever a piece fails after opening.** A batch tool owes the other pieces
(`split`'s `assemble`), and the report already names the one declined. The fault was that the
commit could not tell a declined output from a whole one, and that is what changed.

**Cost.** One method on a trait with a default, one protocol kind. Nothing on the launch or turn
path.
