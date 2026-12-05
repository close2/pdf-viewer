# 4571 — An image's samples are keyed before they are encoded

Session 2542. Status: **accepted**. Builds what ADR 4511's consequences named and did not build
(record 2531's left item).

## Context

ADR 4511 keys a job's image parts by their bytes, so a repeated image was one part but was still
encoded as PNG once per use before it was found to be known.

## Decision

1. An image element written from **the list's own samples** (neither reduced, ADR 4471, nor drawn
   by pixel centres, ADR 4470) asks `write::SamplesKey` first: by the samples' `Arc` address with
   width and height, then by a fixed-key digest of width, height and samples with a byte-for-byte
   comparison behind it. A hit names the part already written; a miss encodes, files the part
   under ADR 4511's table as before, and records the samples.
2. **Why equal samples may share a part**: `image::encode` is a function of width, height and
   samples alone, so equal samples write equal bytes, which ADR 4511 would have made one part
   anyway. The key changes which encodings run, never which bytes a package holds.
3. **Why an address can be trusted**: every `Arc` keyed by its address is held by the table for
   the write's length, so no other allocation can take that address while the table lives; the
   lists hold the same samples for the same length, so nothing is kept alive that would not be.
4. A reduction or a by-centres image is this placement's own samples, made for it; it is found by
   its PNG's bytes as before. A page that becomes one raster forgets its parts in both tables.
5. `Written::samples_encoded` counts the encodings of a list's own samples.

## Measured

`print_xps_read_back` at 300 dpi, release, the writer's own time (`write: … ms`, a line the
example now prints) and the package's size, before (HEAD's writer) and after, on RFC 0017 §2.2's
samples: the record of session 2542 holds the table.

## Tests

`print-job` `gradients::a_repeated_image_is_encoded_once` (two pages sharing an `Arc`, a third with
the same samples in another: one encoding, one part, each page within the level); planted with the
key's hit disabled, it encoded three times.
