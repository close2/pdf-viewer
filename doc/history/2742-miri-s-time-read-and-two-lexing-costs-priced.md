# 2742 — Miri's time read, and two lexing costs priced

2026-12-10, `pdf-viewer-lane3` on branch `round-2742` (b997c0e80, `main` after round 2732).
ADRs 6141 to 6143; 6144 to 6148 unused; Q2243 unused.

**Miri on CI (ADR 6141).** The first full run since ADR 6061 (run 48583838841 on 2940dbff5)
passed in 15 min 17 s: the LZW pump 312.1 s, `xref.rs`'s 100 000-free-record plant 167.1 s, the
repair log 161.5 s; ADR 6061's three walks did not run. The plant is 1 000 records under
`cfg!(miri)` now — its subject is a capacity, a memory question, so it stays under the interpreter
— and runs in 2.9 s there. Expected job: about twelve minutes, under half the ceiling; nothing else
taken out. The two stamped stages over `xref.rs` were re-read whole and stamped; neither changed.

**The content lexed twice (ADR 6142).** Read, not joined. The survey reads through
`ContentReader`, which makes a fresh `Lexer` per token and so keeps no count; the walk lexes each
part alone, once per object. Joining them keeps the walk's answer only per part, for a stream read
to its end, where both step over the same inline image bytes, at an object's first reading — and
the consumer, `pdf-archive`'s survey, is round 2741's this batch. The reader's fold is a cost on the
viewer's path, owed a time-to-first-page number before it lands.

**The number reader (ADR 6143).** Measured alone over ISO 32000-2's 2 138 content and form streams
(34.2 MB, 3.2 M numbers a pass): about a quarter of a bare lexing pass. A two-run reader, exact on
50 000 030 inputs, cut 6.2 % of lexing's instructions and no cycles (7 422.1 M both, pinned); eight
digits at once (SWAR) added instructions and saved no cycles. The reader is kept; the next lexing
round profiles cycles, since here instructions and time disagree.

**Gates.** `final.sh` (`-p pdf-syntax -p pdf-model`, with the Windows lint and the corpus and
golden walks) exited fmt 0, clippy 0, bins 0, nextest 0 (4 010 passed, 25 skipped), doc 0, conf 100,
windows 101, walks 0 (corpus 974 documents; golden held 974, moved 0), audit_diff 0 (failed 0,
expected 0); stamp unchanged across the run. conf's one failure was `records`' gate on this
paragraph, then unwritten, and passes now; windows died on an `sccache` connection reset (os error
104) and exited 0 rerun alone. No test fails, as `expected-failures-current.json` expects. Only this
paragraph, the miri paragraph's CI figures and ADR 6141's changed since.

**Left, in order.** (1) The next full CI run's miri time after this merge, read. (2) ADR 6142's
join, after round 2741 merges, by a lane owning the survey and the reader. (3) The survey's
windowed decode beside the whole one, and the log's order dependence, from ADR 6085.
