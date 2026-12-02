# 4251 — Every corpus walk whose documents wait inside rayon runs them on threads of their own

Session 2454. Status: **accepted**. Context: ADR 3941 (an interpretation runs on a thread of its
own), ADR 4239 (the write-side walk overflowed, seventy documents deep), ADR 3912.

**The hazard, witnessed rather than inferred.** `pdf-model`'s `tests/walks_on_own_threads.rs`
counts, per thread, how many documents it is inside while each runs; a document is a single JPEG
image decoded through `image::filter_samples`, whose DCT decode runs `rayon::yield_now` from a pool
thread. Sixty-four such documents on a two-thread pool: as a `par_iter` a thread reaches two or more
(the control, which must fire, trap 13), on `own_threads::map` it stays at one. Fifty runs, no
departure either way.

**The census.** Each walk was read for whether a document's work reaches nested rayon work — an
interpretation that decodes images, a render's strips, a transform plan (`split`, `images`,
`render`). Moved to `pdf_model::own_threads::map` at `rayon::current_num_threads()` threads:
`pdf-model`'s `corpus`, `raster_golden` (both walks), `jbig2`, `text_extraction` (four), `oracle`'s
three page walks; `pdf-transform`'s `foreign_corpus`, `split_corpus`, `optimize_corpus`,
`archive_corpus`, `pages_corpus`, `merge_corpus`; `viewer-core`'s `selection_census` and
`accessibility_census`. Kept, because nothing in a document's work waits inside this process's
pool: `pdf-model`'s and `pdf-script`'s `script_corpus` (scripts only), `save_round_trip` (no page
interpreted, no image decoded), `oracle`'s two page counts and its references' renders (child
processes), `pdf-script-worker`'s `script_column` and `viewer-confined`'s `awkward_classes` (the
work is a confined worker's, with a pool of its own), `pdf-transform`'s `writer_corpus` (an
attachments plan) and `corpus-classes`'s `classify` (syntax and the page tree). ADR 4252 holds each
by name.

**Cost.** One thread per pool thread per walk, against documents. A walk whose answers were
collected keeps their order, because `map` answers in the items' order.

**Rejected.** Moving the kept walks too "for uniformity": a kept walk's reason is a statement the
gate can show to be stale (ADR 4252), where a uniform move would leave nothing to check.
