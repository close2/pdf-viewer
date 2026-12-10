# 5725 — The archive converter is its own crate, above the transform seam

Session 2690. Status: **accepted**; the move is carried out in the steps below, the first in
session 2690. Context: review 2312, A02; ADR 0800 (the seam); ADR 0947 (the converter's three
stages); ADR 5680 (the last application edge); `CLAUDE.md` principle 4.

## Context

`pdf-transform` states one responsibility — files derived from documents over one plan-and-sinks
seam — and holds two. Counted by `find crates/pdf-transform/src -name '*.rs' | xargs cat | wc -l`
and the same under `src/archive`: the ISO 19005 converter is about seven tenths of the crate's
source lines and most of its integration tests (`tests/archive.rs`, `tests/archive/`,
`tests/archive_corpus.rs`, `tests/profiles.rs`). The PDF/A subject is split by role over two
crates already — `pdf-archive` judges — and the conversion is a third thing held inside a crate
whose row describes something else.

The edges, read by `grep` over `src/`, run both ways:

- **the converter reads the seam**: `Source`, `Sinks`, `Budget`, `Refusal`, `Report`, `json`,
  `pattern`, `tool` and `executor`, and the readings the other whole-file verbs already made —
  `optimize`'s closure walk and catalog checks, `information`'s Info carry, `redact`'s widened
  `/Decode`, `split`'s inheritance, `render`'s page and encoder, `update`'s Table 349;
- **the seam named the converter** in four places: `Plan::Archive` and `run_plan`'s arm,
  `Report::archive`, `profiles.rs` (the converter's own remedy configurations, which read
  `archive`'s types and are read by it), and `optimize`'s page-tree refusal, which lived in
  `archive/page_tree.rs`.

A crate split along a cycle is not a split, so the boundary is decided by which way the edges
may run.

## Decision

**The converter becomes `pdf-archive-convert`, a crate above `pdf-transform`**, beside
`pdf-archive`'s validator: it depends on `pdf-transform` (the seam and the shared readings),
`pdf-archive`, and the readers; `pdf-transform` names no part of it. Its one responsibility:
a document brought to a stated part and level of ISO 19005, judged by `pdf-archive` before and
after. The seam keeps its own: plans, sources, sinks, the policy asked once, the budget, the
report.

What the boundary needs, in the order the steps take it:

1. **Every seam edge into the converter but the dispatch is cut** (session 2690). The page tree
   reading moves to `src/page_tree.rs`: it is §7.7.3.2's reading for every verb that writes a
   whole file, and states its two kinds of *no* as `page_tree::NotRestated`, which
   `archive::decision::Because` takes variant for variant; `profiles.rs` moves under `archive/`,
   whose vocabulary it is (`pdf_transform::archive::profiles`). After it, `grep` finds the
   converter named outside `src/archive/` only in `lib.rs`'s dispatch and the binaries.
2. **The dispatch is inverted.** `Plan::Archive` and `Report::archive` leave the seam; the
   converter gains its own entry, which opens the one source, asks the policy through
   `pdf_transform::consult` exactly as `run_plan` does (`Operation::Assemble`), and returns the
   seam's `Report` beside its `Conversion`. The report's JSON keeps its `archive` key — a shape
   of the output a caller reads, not a dependency — written by the converter and
   `null` from every other verb, byte for byte as now. `Origin::Archived` stays: it names an
   output by its target's spelling.
3. **The seam's shared readings are made public**, each with its doc comment, rather than copied:
   a copy would be a second reading of the same clause (principle 5).
4. **The binaries leave the library.** `quorra-transform` and `quorra-transform-worker` reach
   every verb, the conversion included, so they sit above both libraries in a crate of their
   own, `quorra-transform`; the tests that start them (`CARGO_BIN_EXE_quorra-transform`) and the
   worker-program lists (`tools/conformance/test-support/worker_programs.rs`, trap 10's build
   lines) follow them.
5. **The move**: `src/archive/` becomes the new crate's `src/`, with its tests, as a move —
   `crate::archive::` read `crate::`, the seam read `pdf_transform::`, proved by the multiset of
   moved lines; the workspace members, `doc/crate-map.md`, `doc/PLAN.md`'s crate table,
   `tools/conformance`'s and the CI workflow's crate lists, the ledger's code paths and the
   teaching walks' paths follow.

The hosts (`viewer-host`, `viewer-ffi`) depend on the converter crate from step 2; `viewer-core`
names only `pdf_archive::Target` and is untouched.

## Consequences

Each step compiles and passes on its own, so the split can stop between any two of them without
leaving the tree half-moved. Step 3 widens `pdf-transform`'s public surface by the readings the
converter shares; that is the honest price of one reading per clause, and the list is the
premise's `grep`, not a guess. `page_tree.rs`'s third check (a tree reaching none of the pages
drawn) is the conversion's alone and moved with the other two because it is the same walk's
reading; it goes back with the converter at step 5 if nothing else has taken it by then. The
cost not yet priced is compile time: one crate of this size becomes two, and the gate is the
build of the touched `-p` set before and after step 5.

## Step 5, planned (session 2703)

Steps 3 and 4 are ADR 5829. What the move takes, counted on the tree they left:

- **The source**: `crates/pdf-transform/src/archive/` (135 files, `find … -name '*.rs' | wc -l`)
  becomes `crates/pdf-archive-convert/src/`, `mod.rs` its `lib.rs`. The rewrite is the one round
  2703's scratch crate already compiled: `crate::archive::` reads `crate::`, `crate::archive` in a
  `pub(in …)` reads `crate`, every other `crate::` reads `pdf_transform::`; the
  `include_bytes!`/`include_str!` paths lose one `../` (the crate sits one directory shallower).
  `lib.rs` loses `pub mod archive;`, and the dependencies only the converter takes (`pdf-font`'s
  and `skrifa`'s uses are to be counted then) move with it.
- **The tests**: `tests/archive.rs` and `tests/archive/` (81 files, the shared fixtures among
  them), `archive_corpus.rs`, `archive_external_components_spec_audit.rs`,
  `archive_machine_face_renamed.rs`, `archive_unconsidered.txt`, `profiles.rs` and
  `profiles/shared.rs`; and those that name `pdf_transform::archive` among other things —
  `encrypted_sources.rs`, `annexes_d_f_i_spec_audit.rs`, `pdf_ua_claim.rs` — split by test, a
  converter test going, a seam test staying. The examples `archive_census.rs`,
  `archive_unbuilt.rs` and `r1175_separation_pixels.rs`. `quorra-transform`'s tests change only
  the `#[path]` of the fixtures they include.
- **The callers**: `quorra-transform`, `viewer-host`, `viewer-ffi` and `viewer-core` (comments)
  read `pdf_archive_convert::` where they read `pdf_transform::archive::`.
- **The records that name paths**: the ledger's code paths — 195 by
  `grep -o 'pdf-transform/src/archive[^"]*' doc/conformance/ledger.toml | wc -l`, on 95 rows —
  and 20 documents outside `doc/adr`, `doc/history` and `doc/reviews` (`grep -rlo
  'pdf-transform/src/archive' doc --include=*.md`), the PDF/A teaching walk among them; the
  `-p pdf-transform --test archive_corpus` lines in `tools/state.sh`, `tools/round.sh`,
  `doc/todo/02`, `doc/todo/66` and `doc/todo/72`, and the CI workflow's two pack jobs
  (`--test archive -- --ignored cjk_pack`, `lgc_pack`); `doc/crate-map.md`'s two rows.
- **The proof**: the multiset of moved lines, the rewritten prefixes and include paths excepted,
  and round 2697's 356-command comparison of the binary before and after.
