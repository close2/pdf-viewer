# 2571 — A PDF 2.0 source is surveyed, and written at PDF/A-2 as 1.7 where nothing else is 2.0's

2026-12-06, worked in the worktree `pdf-viewer-lane3`, on main at `4e21ed214`. ADR 4718's
prerequisite and its first two decisions, under the owner's "elegant remedy first, else a stated
loss" (`doc/todo/81`).

- ADR 4773: `pdf_archive::version_survey`, a walk from the trailer typed by the Arlington `Link`
  column, reports every key, value and linked type past ISO 32000-1 and an inline image's
  `/Length`; ambiguous links are told apart by their names and array elements, else read as each.
  `pdf-spec` keeps a link's predicate whole, reads items through it (`items`), and takes the
  `fn:SinceVersion` gates from the model's `latest` revision into `GATED`, which the `2.0`
  directory omits (`/Tabs /A`, structure destinations). Annex A adds no operator. Six fixtures in
  `crates/pdf-archive/tests/version_survey.rs`; `examples/version_survey.rs` prints a population.
- ADR 4774: at PDF/A-2 a `2.n` source the survey clears is written `%PDF-1.7`, its catalog
  `/Version` restated, its header kept in `xmpMM:History`; every construct is listed in
  `Conversion::past_iso_32000_1`; a PDF/UA-2 claim is cut, named (ISO/TS 32005 5.1). Q2069 asks
  whether to keep `/Version /2.0` and the claim instead.
- ADR 4775: `/Namespaces` and `/NS` are kept where every element's PDF 1.7 reading (its `/S`
  through `/RoleMap`) ends at the standard type its stated reading does.

**The samples** (the 138 `%PDF-2.0` PDF/UA samples, `scratch/agent/r2571/convert-all.tsv`): of the
54 not named `fail`, 51 convert at 2b and 2u (all refused before) and veraPDF passes all 102
outputs; 3 stay refused, naming `math`, `/SD` and structure destinations. Of the 84 `fail`
samples 56 convert at 2b and 52 at 2u; veraPDF fails 4 outputs (2 files, two levels) on an
extension schema's `pdfaProperty:category="Internal"`, which our validator does not check.

**Left, in order.** (1) The validator's check of `category`'s closed choice (ISO 19005-2 6.6.2.3.3)
and a remedy. (2) ADR 4718's third decision: `math` and `Q` as named losses at 2b and 2u. (3) A
`/RoleMapNS` mapping written into `/RoleMap`. (4) Q2069's answer. (5) Record 2561's left items.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-spec, pdf-archive and pdf-transform 0;
`platform-check --lint x86_64-pc-windows-gnu` 0; `pdf-sandbox` bins 0; nextest `--lib --bins --tests
-j 8` of those and pdf-vfs, pdf-fuse, viewer-core, viewer-host, viewer-confined, viewer-ffi and
pdf-retrieve under `xvfb-run -a` 3796 passed, 33 failed, every one on `pdf-media-worker` not built
(trap 10), and all 33 passed once it was; the manifest expects none; rustdoc of the three 0; `fuzz`
0; conformance 0 after `git add -N`, its first run failing only on this record's Gates paragraph.
