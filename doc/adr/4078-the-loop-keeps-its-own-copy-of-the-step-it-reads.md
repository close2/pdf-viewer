# 4078 — The interpreter's loop keeps its own copy of the step it reads

Session 2410. Status: **accepted and built**. Follows ADR 4075. Code: `pdf-model`'s
`content/run/steps.rs` (`next_step`'s `SCAN` parameter), its two callers `content/run.rs`
(`Interpreter::run_from`) and `content/markless.rs` (the scan). ADR 1861 is the same lesson in the
lexer.

## The regression

ADR 4075's scan reads a form's tokens with the interpreter's own `next_step`, so that what it
admits is lexed exactly as the reading would lex it. That gave `next_step`, and the instantiation
of `ContentReader::with_operand` over its closure, a second caller, and under the release profile
(fat LTO, one codegen unit) the compiler stopped inlining them into `run_from`: every token of
every page paid a call and a returned `Step`. The launch gate counted the first frame of
`PDF20_AN001-BPC.pdf` at 10953.8 thousand instructions against a ceiling of 10949, and of
`opt_demo.pdf` at 3184.5 against 3183.

Measured with callgrind on `examples/callgrind_interpret`, page one, rayon held to one thread
(its work-stealing moves millions of instructions between runs), HEAD against the tree: the
scan itself costs nothing measurable on any launch document's page one — none of them invokes a
form the scan decides beyond its first operator — and `clip_extent`/`Path::hull` cost 390
instructions on `PDF20_AN001-BPC.pdf`. The whole difference was the token loop: +63.6 thousand
there (`next_step` exclusive +200.4, `run_from` -121.9), +4.4 thousand on `opt_demo.pdf`.
Marking `next_step` `#[inline(always)]` alone moved the call one level down: `with_operand`'s
instantiation, shared too, was then the function not inlined (+73.6 thousand).

## Decision

`next_step` takes a `const SCAN: bool` that changes nothing it does, and each caller names its
own value. Each caller then has its own `next_step` and its own `with_operand` instance, the
loop's with one caller as before the scan existed, and the compiler makes the same decision it
made then. Against HEAD, one rayon thread: `PDF20_AN001-BPC.pdf` +0.9 thousand of 11 726,
`opt_demo.pdf` -1.2 of 4 440, `ISO_32000-2_sponsored_EC3.pdf` -10.7 of 169 119,
`Well-Tagged-PDF-WTPDF-1.0.pdf` +4.2 of 46 489; the per-function difference on each is the
closure's renaming.

Rejected: deciding a form only at its second `Do`, which would make page one skip the scan. It
would have made a form's reading depend on how many times it had been invoked before, so a page
read whole and the same page resumed from a checkpoint would run different operators — the
equality `tests/replacement.rs` holds — and it would have bought nothing measured, because the
scan was not where the instructions went.

## Cost

A const parameter that reads as unused, explained where it is declared, and a second copy of the
token step in the binary. The alternative, `#[inline(always)]` on the reader's `with_operand`,
would have forced the inlining into every other caller of a generic function the window shares.
