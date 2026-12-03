# 2514 — Every test makes its judgement, the format walk and JSON.parse are bounded, document text is escaped

A building round on main at `f9994e94a`, worked in the worktree `pdf-viewer-lane5`. It answers
review 2488's X01, X02, X03 and X05 to X08, review 2483's J02, J04 and J05, and review 2501's I03.

- **X01 (ADR 4387).** The exchange-gate test waits on `link::waiting_for_an_exchange`, the gate's
  own count, and no longer on two sleeps. The old form, with 500 ms planted before the thread
  asks, hung (exit 124). The new form passes with the same plant, and passed 200 of 200 runs
  beside eight busy loops.
- **X02 (ADR 4388).** The child sets `RLIMIT_FSIZE` and is killed by `SIGXFSZ` inside its write,
  on every run. Before, a parent polled `/proc/<child>/fd` for the write. The old form's race was
  not reproduced here (40 of 40 idle, and eight starved runs passed). It is fixed by construction.
- **X03 (ADR 4389).** Each document yields to the pool once before it decodes. The first yield of
  a `par_iter` walk always finds a queued document, so the control stacks on every run.
- **X05–X08.** The 14 400-unit box is cited to ISO 32000-1 Annex C.2, at 2000 inches. The Type 1
  reproducer pins the recorded wrong outline and fails on any error. The choices are named in
  their tests: the black background (ADR 3407), 16 locations (ADR 4199), `~2` and `_` (ADR 4051),
  and the top-left corner (ADR 3553). The level test asserts the cause, REQ-4.4.2-02, and has a
  control that moves the answer.
- **J02 (ADR 4390).** `refresh_formatted` is held to the sequence budget. On main, one walk of 100
  formats at 50 ms took 5 162 ms.
- **J05 (ADR 4391).** `JSON.parse` is screened for ECMA-404 nesting and stopped as
  `Exceeded::Nesting`. The review's overflow did not reproduce. On main, Boa's parser stopped the
  text as a catchable `SyntaxError`, "recursion limit exceeded", at column 128.
- **J04 and I03 (ADR 4392).** The link notes in `viewer_host::policy`, the GTK window's `say`, and
  the named `quorra` prints all go through `untrusted::said`. A thrown value is cut to 1 024
  characters.

**Left.** A census of `quorra`'s other `println!` sites for text from outside the program. Whether
`regress` recurses once per nested group. Nothing here is on the launch or turn path.

**Gates.** fmt over the twelve touched crates: 0. clippy `-D warnings --all-targets` over
confined-transport, pdf-vfs, pdf-model, pdf-font, viewer-core, pdf-pki, pdf-signature, viewer-qt,
pdf-script, viewer-host, viewer-ui and viewer-gtk: 0. Workers built first, then nextest `--lib
--bins --tests` of that set under `xvfb-run -a`: 6309 run, 6309 passed, matching
`expected-failures-current.json` (empty). pdf-script with `engine`: 200 passed. rustdoc `-D
warnings --document-private-items` of the set, in a private target directory: 0. Conformance
`--no-fail-fast`: every test passed once this paragraph was written. Stress: the X03 control passed
100 of 100 runs idle and 30 of 30 starved; the new X02 passed 50 of 50 idle and 10 of 10 starved.
