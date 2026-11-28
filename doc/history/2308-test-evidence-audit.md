# 2308: a test evidence audit (read-only)

This lane audited test evidence. It asked whether each test's expected value is derivable from
the specification, as `CLAUDE.md` principle 5 requires. The round built nothing. The review is in
`doc/reviews/2308-test-evidence-audit.md`, the findings in its `findings.json`, and the
recomputation scripts beside them.

- **The census** covered nine crates and about 6,800 tests. It counts tests with no citation,
  tests naming another implementation, and tests with no assert macro. The census finds
  candidates and decides nothing.
- **The quotation sweep** covered the test regions of pdf-syntax, pdf-ccitt, pdf-colour and
  pdf-font. All 528 quotations were checked, and every blockquote is verbatim against `doc/md/`.
- **Two Sonnet subagents classified 293 tests that name other implementations.** In pdf-model all
  185 are derived. In the other three crates, the targets are twelve `qpdf --check` verdicts
  asserted in pdf-transform.
- **Recomputed:** the LZW Table 7 example, the RC4 RFC 6229 vector, CalGray, CMYK interpolation,
  Lab, the e-sRGB worked example, the ISO 18619 L\* values and the 2912 standard-14 widths
  against Adobe's AFMs. None showed the code wrong, so there is no B finding.
- **Six T findings and five D findings.** Three are medium:
  - The real CMYK profile test's expectations are other readers' output.
  - The standard-14 width tests use pdf.js and Ghostscript's URW clones rather than the AFMs the
    tree holds.
  - The CMYK overprint corners are said to "follow from" the inks, and recomputation shows they
    do not.
- **Not reached:** most of pdf-font, pdf-model's uncited tests, and the quotation sweep over the
  other five crates.

**Gates.** None ran. The brief makes this round read-only and forbids every `cargo` command,
because the lane has no build directory and disk is the machine's limit. The round changed no
code. Its only output is files under `doc/reviews/` and `doc/history/`, which no Rust gate reads.
