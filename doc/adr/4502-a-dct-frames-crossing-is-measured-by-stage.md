# 4502 — A DCT frame's crossing is measured by stage, and most of it is page faults

Session 2530. Status: **accepted**. Context: the owner's `doc/questions/A1727`; ADRs 4304 (the
region), 4321 (row bands in the worker) and 4323 (the A/B that kept the in-place route).

## Context

A1727 asks for the worker's crossing cost measured apart from the decode on
`issue12841_reduced.pdf`'s one frame (5280 × 3792, three components, restart intervals; 80 087 040
bytes of RGBA answer). It asks for the measured overhead to be removed before any pool is built.
Round 2494's probe never produced a figure: it panicked on its own `windows(0)`.

## The probe

A copy of the tree at `98c538fe7`, never this worktree, had timings printed on standard error. In
the parent: making the region, writing the request, waiting for the answer's header, copying out.
In the worker: the decode, and the copy into the region. A `pdf-sandbox` example decoded the frame
alternately in place (`jpeg::decode_in_place`) and through the worker (`pdf_sandbox::decode`), the
worker warmed by one request first. There were seven rounds per arm, in two alternated passes,
under one `tools/bounded.sh --lock --clock` hold (four rayon threads, for the parent and the worker
alike). The one-minute load was 7 to 11.
Standard error must be a pipe there: the worker's `RLIMIT_FSIZE` kills it with `SIGXFSZ` if it
writes a line to a file.

## The readings

Medians of 14 rounds (16 for the stages) in milliseconds:

| stage | A: `98c538fe7` | B: populated mappings, parallel copy-out | C: B and one kept region (ADR 4503) |
|---|---|---|---|
| in place, whole | 91.3 | 85.0 | 88.3 |
| worker, whole | 199.8 | 225.0 | 171.4 |
| region made | 0.0 | 0.0 | 0.0 |
| request written (5.85 MB) | 7.7 | 10.0 | 7.8 |
| decode in the worker | 90.4 | 84.2 | 97.4 |
| copy into the region | 56.0 | 89.1 | 32.3 |
| copy out of it | 51.4 | 43.0 | 36.2 |

On `98c538fe7` the crossing is about 109 ms on a 90 ms decode: the copy in, the copy out and the
request, in that order. Neither copy is bandwidth. Eighty megabytes copied on four threads takes a
few milliseconds. The rest is page faults: the kernel allocates and zeroes every page of a fresh
`memfd` as the worker first writes it, and every page of the parent's fresh `Vec` as the copy
reaches it.

- **Populating the mappings (B) alone made it worse.** `MAP_POPULATE` on a fresh region allocates
  every page in one kernel walk on one thread. The worker's lazy faults were spread over its pool.
  The parallel copy out helped by 8 ms.
- **Keeping the region (C) removes the allocation**: the worker's copy falls from 56 to 32 ms, the
  parent's from 51 to 36, and the whole crossing from about 109 to 74 ms. That is A1727's first
  candidate. ADR 4503 has its construction and the seal it gives up.
- **What is left** is the 80 MB copy into the region, whose source is the worker's decoded `Vec`,
  and the parent's copy out into a fresh `Vec`. The second is the image's own memory, and
  `pdf-model` owns and rewrites it (`samples_of_frame` converts the channels in place). So A1727's
  second candidate, handing the mapped region to the image without copying, would need the
  image's samples to be a shared, read-only mapping. They are not one. The first copy can go: the
  worker can decode the bands straight into the region instead of into a `Vec`. That is the next
  removal, and it is not built here.

## Decision

The kept region (C) is built (ADR 4503). Populating is kept only as C uses it. Over a kept region
it walks pages that already exist. A fresh region pays B's price once, for a worker's first frame
or a frame larger than the one kept. ADR 4504 has the A/B taken after this.
