# 4503 — One region is kept for the worker's life, and the copy is what makes it safe

Session 2530. Status: **accepted**, built. Context: the owner's `doc/questions/A1727`; ADR 4304 (a
raster goes back in a sealed region), whose fourth point this replaces for the kept region; ADR
4502 (the crossing measured); `inherited_descriptors::shared_mapping`'s argument (ADR 3515).

## Context

ADR 4502 found that most of a frame's crossing is page faults, not copying. A fresh `memfd` has no
pages, and the kernel allocates and zeroes each one as the worker first writes it: 80 MB of shared
memory for `issue12841_reduced.pdf`'s frame, on every request. A1727 names the remedy, "a reusable
pre-faulted `memfd` across requests". ADR 4304 sealed each region against writes before the parent
read it, and `F_SEAL_WRITE` cannot be taken off again, so a sealed region can never be written a
second time. Keeping one means giving up that seal.

## Decision

1. **The connection keeps one region** (`Connection::kept`), the last one whose answer came
   through it, up to `region::KEPT` (128 MiB). A request whose answer fits is sent beside the kept
   region. One that does not fit gets a new region, which is kept in its place once read if it is
   no larger than the bound. The request states how many bytes the answer may fill. The worker
   maps that many, and the parent holds the answer to that many, not to the region's size.
2. **The region is sealed against shrinking and growing, and not against writes.** The parent
   still reads the seals and the size back before it reads. It copies the bulk out through a raw
   pointer, never a reference, as `shared_mapping::Reader::copy_out` always has. A worker that
   kept a mapping and wrote during the copy could change only which bytes arrive. Those are its own
   answer's bytes, and it could have sent any bytes as its answer. So nothing the parent holds can
   change under it. ADR 4304's seal was a second guarantee of the same thing. The copy is the
   first, and it stays.
3. **A region dies with its worker.** The kept region belongs to the connection, which is dropped
   whenever a request fails and the worker is killed. A new worker is never handed a region an
   earlier one held.
4. **Both mappings are populated** (`Reader::map_populated`, `Writer::map_populated`,
   `MAP_POPULATE`), and the parent copies out a mebibyte a task across its pool, as the worker
   copies in. Over a kept region, populating a mapping walks pages that already exist.

## Consequences

- A worker that has decoded one large frame holds up to 128 MiB of shared memory until it ends.
  The worker runs only where a host asked for it. `pdf-model` still decodes in place (ADR 4504), so
  the launch path and the turn path hold none of it.
- `region.rs`' tests hold a kept region carrying one answer after another, and an answer longer
  than its request refused even inside a larger region. The test that refused a region still
  mapped for writing is gone with the seal it tested.
