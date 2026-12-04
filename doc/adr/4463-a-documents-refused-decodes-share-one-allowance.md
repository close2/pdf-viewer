# 4463 — A document's refused decodes share one allowance

Session 2525. Status: **accepted**. Context: the owner's `doc/questions/A1711` (Q1711 option 1,
2026-12-03); review 2490 findings N06 and N05; ADRs 0306, 0437, 3949, 4393, 4394, 4397;
`CLAUDE.md` principle 3.

## The decision

Each `Document` keeps one `pdf_syntax::Allowance` of `syntax/refused-decode-bytes`, its figure
`REFUSED_DECODE_MULTIPLE` (four) times the document's `Limits::max_stream_len`. `chain_over`, the
one place a §7.4 filter chain runs, charges it with what a chain decoded before it was refused:
`ChainBudget::spent`, the stages' output, a stage refused `TooLarge` counted at the chain's bound
(it is refused only on reaching it). A decode that succeeds, or keeps a damaged prefix, is never
charged. The charge that crosses the figure records a `Cut` on the document's channel (ADR 4393),
which `pdf_archive::repairs::CUTS` reads as "not fully read" (ADR 4397); from then on a chain the
memo does not already hold is refused before it runs, as `StreamRefusal::Cut`, by name.

**Every chain, not only "a further chain that is going to be refused".** Whether a chain will be
refused is known only by running it: `TooLarge` is answered at the bound. So the chains the
allowance stops are all the undecoded ones. The cost lands only on a file that has already thrown
away four bounds of decoded bytes, which a valid file does not do. Q1870 asks the owner whether
that reading of A1711 stands.

**Every refusal is charged, not only `TooLarge` and `Corrupt`.** The count is bytes thrown away. A
`Parameter` or `Unsupported` stage decodes nothing itself, but the stages before it may have.

**`nested_content_source`'s probe is not charged.** A `TooLarge` under a bound below the
document's is that function's routing signal, and a window then reads the stream (ADR 0646 bounds
the window's re-reads).

## The figure

One bound is the floor: below it, one oversized stream would stop every other decode in the file.
Four leaves room for a few streams past the bound, which a file may hold for its own reasons. A
file of k bombs then costs at most five bounds of thrown-away work, plus one chain per thread that
started before the cut. Without this it cost k bounds. `tests/wasted_decodes.rs` holds the two
bomb shapes and the control: sixty-four valid streams, each one byte under the bound, all decoded.

## Why the document, against ADR 4394

ADR 4394 argued against an allowance per document. Its three costs do not reach this one:

- A valid document never pays, because only refusals are charged.
- No reader takes it as a parameter, because every chain runs in one place.
- On a valid file's turn path it is one uncontended read lock, and nothing writes to it.

## Cost

A `RwLock` read per decode the memo misses, and a write per refusal. `StreamRefusal` gains a
variant; `pdf-transform`'s exhaustive sentence has an arm for it. N05's recovery budget, which
charges object-stream recovery separately, is not changed here.
