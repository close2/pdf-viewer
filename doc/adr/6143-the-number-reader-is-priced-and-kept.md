# 6143 — The number reader is priced, and kept as it is

Session 2742. Status: **accepted**.
Context: ADR 0341 (`fixed_format_number` replaced the library parser), ADR 0424 (its scan fused
with the run's), ADR 6085 (about 4 % of each lexing pass in the validator), ADR 1023 (the comment
carries the current reason).

## Context

ADR 6085 handed on `pdf_syntax::lexer::fixed_format_number` at about 4 % of the validator's samples
in each lexing pass. The brief: measure it alone, and take a faster reader only if it is exact for
§7.3.3's grammar.

## Measured

A probe outside the tree (removed) opened `doc/specs/ISO_32000-2_sponsored_EC3.pdf`, decoded its
2 138 content and form streams (34 167 610 bytes) and lexed them with `Lexer::next_token`, release
profile: 8 034 405 tokens a pass, 3 217 604 of them numbers.

- **Its share.** Under callgrind, two passes: 5 745.2 M instructions in all, of which
  `fixed_format_number` is 675.1 M with its inlined slice indexing. One pass's lexing is about
  1 370 M by `perf stat`, so the reader is about a quarter of lexing on that file; the validator's
  4 % is the same cost beside everything else a validation does.
- **Two runs of digits, the bound tested once.** A reader spelled as the grammar is — digits, an
  optional period, digits — with no per-digit counter and the fifteen-digit bound tested after the
  scan (the accumulation wrapping, and a wrapped mantissa never read). It agreed with the current
  reader on 50 000 030 inputs (thirty edges: signs, a leading and a trailing point, fifteen and
  sixteen digits, `1.2.3`, `--5`, twenty and thirty digits; and fifty million random strings
  over digits, `.`, `-`, `+`, white space, a solidus and letters), bit for bit. Instructions:
  5 576.6 M against 5 745.2 M for two passes, 6.2 % of lexing. **Cycles: none.** Pinned to one
  core, ten passes, ten alternated runs each: 7 422.1 M at best for both, branch misses 49.6 M
  against 50.4 M.
- **Eight digits at once** (SWAR: the run's length from the first byte that is no digit, the value
  by three multiplications). Instructions 16 639.6 M against 16 557.7 M for ten passes, cycles
  within the machine's noise of the current reader.

## Decision

**The reader stays as it is.** Each digit's multiply-and-add depends on the one before, and the
loop's exit falls at a different digit on every number; that chain and that branch are the time,
and the instructions the two-run reader removes were beside them. Eight digits at once breaks the
chain but numbers on a page are four or five bytes, and the fixed cost of the wide read is as much
as the chain it replaces. An optimisation must be justified by a benchmark (`CLAUDE.md`, on the
tension between 2 and 4); fewer instructions at the same time is not one, and a reader that is
harder to read for no time is the cleverness that rule forbids.

## Consequences

No code changes. The lexer's next cost is not this function: a round that wants lexing faster
starts from a profile of cycles, not of instructions, because here the two disagree.
