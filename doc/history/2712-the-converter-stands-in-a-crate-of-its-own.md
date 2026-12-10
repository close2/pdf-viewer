# 2712 — The converter stands in a crate of its own, moved and not changed

**The move (ADR 5901, ADR 5725's fifth step).** `crates/pdf-transform/src/archive/`'s 135 files are
`crates/pdf-archive-convert/src/`, `mod.rs` its `lib.rs`; 94 test and example files moved with them.
The rewrite is round 2703's: `crate::archive::` reads `crate::`, `pub(in crate::archive)` reads
`pub(crate)`, the seam's `crate::` reads `pdf_transform::`, an include path loses one `../`. Proved
twice: the multiset of the 98,322 moved source lines, the rewrite applied to the old side, differs
from the new by five lines of `lib.rs` alone (the crate's name, a sentence naming `pdf-transform`'s
writers, `forbid(unsafe_code)` and `warn(missing_docs)`), and the moved tests' 53,412 by none; and
round 2697's `compare.py` finds all 356 commands identical against base binaries rebuilt from this
round's base.

**The mixed tests.** `encrypted_sources.rs` and `pdf_ua_claim.rs` looped over every verb; each keeps
its seam verbs, and the conversion's half is a new file of the same name in the new crate, the
fixtures one `shared.rs` under `pdf-transform/tests/<name>/` that both include (the pattern of
`archive/recovered/shared.rs`). The PDF/UA corpus walk is a function both crates' ignored tests call;
the converter's is a second gate line in `doc/todo/02` §2 and `tools/state.sh`. `pdf_ua_claim.rs`'s
four `an_archive_…` tests moved whole.

**Dependencies.** `pdf-transform` drops `skrifa`; `pdf-archive` becomes a dev-dependency; `pdf-font`
stays, as redaction reads the composite `CMap`. The owner's `annexes_d_f_i_spec_audit.rs` stays with
four paths read `pdf_archive_convert`, through a dev-dependency; `archive_external_components_spec_audit.rs`
moved with one `use` re-pathed. `tools/archive-cross-check.py` now builds `quorra-transform`, which has
held the program since ADR 5829. The ledger's 197 code paths on 95 rows and 147 test paths name the
new crate; the owner's question records keep the old paths.

**Table 117 under veraPDF.** The three fixtures round 2708 named, written out by the existing
`PDF_ARCHIVE_ARTIFACTS` hook added to each, give five outputs; veraPDF passes all five, and warns on
each that a CFF Top DICT "does not begin with ROS operator" — a question for the CID-keyed rewrite
(ADR 3446), left to the next converter round, since this one changes no behaviour.

**Gates.** `final.sh` over `-p pdf-archive-convert -p pdf-transform -p quorra-transform -p viewer-host
-p viewer-ffi`, with clippy over `conformance`, the Windows lint, `archive_corpus -- --ignored` and fuzz
added: fmt 0, clippy 0, clippy conformance 0, windows 0, bins 0, nextest 0 (2400 passed, 35 skipped;
none against `expected-failures-current.json`), archive_corpus 0, doc 0, fuzz 0, conformance 100 on
this record alone, which stated no gates; with this paragraph, conformance re-run passes.

**Left, in order.** (1) ADRs 5853–5858, the validator lane's findings for the converter. (2) The ROS
warning. (3) Comments still saying `pdf-transform`'s archive, one line each when the crate is next
touched: in `pdf-syntax`, `pdf-model` (three files), `viewer-core` and `pdf-archive`'s `table/fonts.rs`.
