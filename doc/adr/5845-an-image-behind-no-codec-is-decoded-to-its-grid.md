# 5845 — An image behind no codec is decoded no further than its grid's own bytes

Session 2705. Status: **accepted** and **built**. Context: ISO 32000-2 §7.3.8.2, §8.9.5.1 Table 87,
CLAUDE.md principle 3; review 2493 finding Y04, review 2498's R03; ADR 5687 (`decoded_prefix`),
ADR 3273 (a predicted stage pumps nothing), ADR 4463 (one allowance per document).
Code: `crates/pdf-syntax/src/document/images.rs` (`Document::image_stream_within`),
`crates/pdf-model/src/image/dispatch.rs` (`grid_bytes`, `image_source`).
Tests: `pdf-model` `images_suite`
`hostile_images::an_image_whose_stream_inflates_past_its_grid_decodes_only_its_grid` (a 1 × 1 image
over 512 MiB of zeros, under a 64 MiB counted child: peak 3.6 MB),
`hostile_images::a_predicted_image_whose_rows_fit_its_grid_still_draws` (the control).

## Context

`image_stream_reported` ran the chain in front of the codec under the document's whole
`max_stream_len` (a gibibyte), and only then did `unpack` read the samples the grid uses and drop
the rest. A 1 × 1 `/FlateDecode` image of a few kilobytes inflated a gibibyte first.

## Decision

1. **Behind no codec the decoded bytes are the samples**, and §7.3.8.2 names an image among the
   streams whose length "can be inferred from the stream's attributes": `height` rows of
   `ceil(width × components × bits / 8)` bytes (Table 87, §8.9.5.1). `pdf-model` computes that length
   (`grid_bytes`: an image mask is one bit of one component; an absent depth is read as 8, as
   `samples_of`'s repair reads it) and asks `Document::image_stream_within`, which reads the stream
   through `decoded_prefix`'s window to that length and no further.
2. **Excess sample data is not refused.** The standard says nothing about a stream carrying more
   than its grid; refusing it would lose a picture the file draws, so the excess is left undecoded
   rather than named an error. A stream carrying *less* is ADR 0343's unpainted rows, unchanged.
3. **Where nothing states the length, the document's bound stays**: a chain ending in a codec
   (its input length is the codec's business), a chain no window runs (a predicted stage, ADR
   3273), and a dictionary whose depth or colour space does not read (the route that reads them
   refuses those by name). Those keep `max_stream_len` and the per-document allowance of ADR 4463.

## Cost

A predicted chain is still inflated to the document's bound: a window that ran Table 8's
predictors would close it, and is not built. A multi-stage windowable chain first tries the whole
decode under the grid's length and, past it, re-runs through the window — at most the grid's
length of wasted work. A decode past the grid is not memoised, so each `Do` on a raster-cache miss
re-reads the window: bounded by the grid each time.
