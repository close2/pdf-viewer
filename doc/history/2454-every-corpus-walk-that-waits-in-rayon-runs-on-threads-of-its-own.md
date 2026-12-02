# 2454 — Every corpus walk that waits in rayon runs on threads of its own

Round 2454, in `pdf-viewer-lane4` on main at `e08df8844`, took record 2451's two leftovers: the
corpus walks still on `par_iter`, and the KIO worker's "replace?" words. ADRs 4251 to 4253.

- **The hazard, witnessed** (ADR 4251): `pdf-model`'s `walks_on_own_threads` counts per thread how
  many documents it is inside; a document is one JPEG whose DCT decode yields to the pool. Sixty-four
  on two threads reach two or more as a `par_iter` (the control), one on `own_threads::map`.
- **The census**: nineteen walks across thirteen files reach nested rayon work (interpretation with
  images, a render, a transform plan) and moved to `own_threads::map`: `pdf-model`'s `corpus`,
  `raster_golden`, `jbig2`, `text_extraction`, `oracle`'s page walks; `pdf-transform`'s six corpus
  walks but `writer_corpus`; `viewer-core`'s two censuses. Kept, each with its reason: both
  `script_corpus`, `save_round_trip`, `oracle`'s page counts and reference renders, `script_column`,
  `awkward_classes`, `writer_corpus`, `corpus-classes`.
- **The gate** (ADR 4252): `tools/conformance/tests/parallel_walks.rs` reads every member's tests,
  examples, benches and `src/bin`, the tools' sources and `corpus-classes`, counts parallel
  iterators outside comments and string literals, and refuses an unheld file, a held file with more,
  and a stale entry. Planted sources and a planted tree are named; a file planted in `pdf-vfs/tests`
  was. The census examples are held as a class (`A_CENSUS`), untraced.
- **KIO** (ADR 4253): `PdfWorker::sayWhatAnOverwriteDoes` asks `quorra_vfs_overwrite_meaning` and
  sends an `infoMessage` before a refused put returns "already exists" and before an Overwrite put
  commits. `drive_the_worker` prints what each job was told and `the_kio_worker` holds both lines;
  it failed on the unchanged worker and passes after.

**Gates.** Over `-p pdf-model -p pdf-transform -p viewer-core -p pdf-vfs-ffi -p conformance` (test
files only in the first four, so no reverse dependent builds differently): fmt 0, clippy `-D warnings
--all-targets` 0, the four crates' `--bins` 0, nextest `--lib --bins --tests` under `xvfb-run -a` 100
(6161 of 6162: the new check counted its own planted literals; it now skips strings and passes),
rustdoc of `conformance` and `pdf-vfs-ffi` 0, `the_kio_worker` 101 on the unchanged worker and 0
after, `cargo test -p conformance` 0. Walks under the lock: `corpus` 0, `selection_census` 0, the
split, merge, pages, optimize and writer corpus walks 0 (their first attempt was killed by the
6 GiB tree ceiling while compiling, 13.4 GiB, so the binaries were built first); `raster_golden`
101, `issue3885.pdf` moved list-only as the train's run on main shows; `accessibility_census` 101 on
a whole-population ratchet's slack (116 documents with structure, floor 115: the corpus on disk);
`foreign_corpus` 101 with the same panic on HEAD's walk (`checkbox_no_appearance.pdf`, poppler);
`archive_corpus` 0; `text_extraction` 101, cause unread (its filter hid it, and the raw rerun queued
past the budget behind long walks); `oracle` not run, queued past the budget.

Left: read `text_extraction`'s failure and run `oracle`; trace each census example and move the
ones that wait in rayon; a raw string is read as code by the gate's reader.
