# 2582 — The PDF/UA check reads the identification's prefix, XFA, form XObjects and `/P`'s tenth bit

2026-12-07, worktree `pdf-viewer-lane4` on main at `a1a64c4d1`. `doc/todo/81`; record 2577's 35
inputs veraPDF alone fails, and 8.2.5.26-t05-pass-e first.

- **t05-pass-e (ADR 4866, `Q2080`)**: no erratum on pdf-issues touches Table 384's `Headers`
  sentence (#200 keeps it, #794 is punctuation); the file's own outline says "Headers attribute is
  associated with ID that is not present" and "Expected result: pass". ADR 4822 stands; `Q2080`
  asks whether the owner wants the corpus's authors asked. Nothing was filed.
- **Built, each with a fixture failing first** (the rules planted out: six tests failed):
  clause 5's required `pdfuaid` prefix and part 2's `rev` 2024 (ADR 4861); 7.15's dynamic XFA
  through `config`'s `dynamicRender`, read by `xfa_form::config` and `pdf_model::xfa::config`, and
  part 2 8.10.1's XFA and one widget per `Form` (ADR 4862); 7.20's reference `XObject`s and
  §14.7.5.2's form incorporation, from a `Painted` record the content survey keeps per form (ADR
  4863); 7.16's `/P` bit 10 (ADR 4864, an RC4 revision 2 file built in the test); 7.3's empty
  `/Alt` under part 1 (ADR 4865).
- **The 35**: 12 (a), built: 5-x ×6, 7.15, 7.16, 7.20 ×2, 7.3, 8.10.1. 21 (b), each with the
  clause's words in ADR 4866: 7.1-t06, 8.2.4-t02, 7.10 ×2, 7.18.x ×4, 7.2-t19 ×3, 7.2-t42/43 ×4,
  7.21.4.2, 7.4.4 ×4, 7.7-t01-fail-b. 2 (c): 7.21.3.1 and 8.4.5.3.1, pdf-issues #77 still
  unanswered (`A2010`).
- **The walk**: met by both 238; veraPDF alone failing 35 to 23, the 23 of ADR 4866; the eight the
  check alone refuses unchanged; (c) 0 for every operation.
- Left, in order: `Q2080`'s answer; #77's; the eight inputs the check alone refuses (ADRs 4642,
  4688, 4609's languages, 4822), each read before.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model, xfa-form, viewer-core and
pdf-transform 0 (third run; two rounds of findings in the new code); `tools/platform-check.sh --lint
x86_64-pc-windows-gnu` 0; pdf-sandbox, pdf-media-worker and pdf-transform bins 0; nextest `--lib
--bins --tests -j 8` under `xvfb-run -a` over those four crates 0, 5916 passed, the manifest
expecting none; rustdoc 0; `fuzz` 0; `cargo test -p conformance` 101 on this record's draft, then
0; the PDF/UA walk (`pdf_ua_claim`) 0 over 526 inputs, 954 s, peak 6.68 GiB.
