# 2690 — The seam names the converter only where it dispatches

2026-12-10, `pdf-viewer-lane4` on branch `round-2690` (ee423c3d9, `main`).

**The premise, counted** (review 2312, A02): `find crates/pdf-transform/src -name '*.rs' | xargs cat | wc -l`
is 141 263 and the same under `src/archive` 98 606 (70%, 135 files); `tests/archive/` is 82 files. The edges
run both ways: the converter reads the seam (`Source`, `Sinks`, `Budget`, `Refusal`, `Report`, `json`, `tool`,
`executor`, `pattern`, and `optimize`'s, `information`'s, `redact`'s, `split`'s, `render`'s and `update`'s
readings), and the seam named the converter in `lib.rs`'s dispatch, `Report::archive`, `profiles.rs` and
`optimize`'s page-tree refusal.

**ADR 5725**: the converter becomes `pdf-archive-convert`, a crate above `pdf-transform`, in five steps, each
compiling and passing alone: (1) every seam edge into `archive/` but the dispatch cut; (2) `Plan::Archive` and
`Report::archive` out of the seam, the converter's own entry asking `consult` as `run_plan` does; (3) the shared
readings made public rather than copied; (4) the binaries into a `quorra-transform` crate above both; (5) the move.

**Step 1, done.** `archive/page_tree.rs` is `src/page_tree.rs`: its two kinds of *no* are `NotRestated`'s, which
`Because` takes variant for variant, and the count refusal's two arms that no restatement produced went with
`Because`. `profiles.rs` is `archive/profiles.rs` (`pdf_transform::archive::profiles`): the binary, `viewer-host`,
`viewer-ffi`, `viewer-core`'s comments, the tests, the ledger's code path, the PDF/A walk and todo/72 follow. No
behaviour changed. `tests/archive/photographed.rs` cites §8.9.4 for the unit square (round 2686's sweep). The
queue's A02 names the step and the four left. `doc/crate-map.md`'s row names `page_tree.rs` and the ADR.

**Not done, and why.** Step 2 touches 35 `Plan::Archive` and 46 `report.archive` uses in the binary, the host
and 15 test files, and reshapes the binary's `convert` loop: a session of its own, not a tail of this one.

**Gates.** `final.sh` over `pdf-transform`, `viewer-core`, `viewer-host` and `viewer-ffi`: fmt 0, clippy 0,
bins 0, doc 0, `platform-check --lint x86_64-pc-windows-gnu` 0, `archive_corpus -- --ignored` 0 (the converter's
corpus; `pdf-archive` is untouched), fuzz 0 (a public path moved). Nextest 3195 run, 3162 passed, 33 failed: every
one a media test (`played_sounds`, `play_parameters`, `played_video`, `rendition_operations`, `viewer-ffi`'s
picture tests) panicking that `pdf-media-worker` was not built — trap 10, the script's bins line named three of
the five workers. With it and `pdf-script-worker --features engine` added, `viewer-host` and `viewer-ffi` ran 723,
723 passed; `audit-diff.py` against the corrected run: failed 0, expected 0. Conformance failed this paragraph
alone, and is 0 after it.

**Left, in order.** ADR 5725's steps 2 to 5; step 5 rewrites 196 ledger code paths and the walks' paths.
