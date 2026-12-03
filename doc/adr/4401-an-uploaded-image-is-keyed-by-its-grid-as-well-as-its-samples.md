# 4401 — An uploaded image is keyed by its grid as well as its samples

Session 2516. Status: **accepted**. Context: review 2475, finding R03; ADR 0297 (the cache's pin and
its exit); `crates/render-raster/src/cache.rs`. Clause: ISO 32000-2 §8.9.5.1.

## The defect

`render-raster` cached an uploaded image under the address of its samples and the area-averaging
factors. The upload is `raster_scene::ImageSpec { width, height, data }`, so the grid decided bytes on
the device that the key did not name. The confined host's display-list decoder interns samples by a
fingerprint of their bytes, so two images whose samples are equal arrive sharing one `Arc` whatever
their `/Width` and `/Height`; §8.9.5.1 makes those part of what an image is. `tests/image_grid_key.rs`
drew a 2 × 3 and a 3 × 2 image over one 24-byte buffer: on main the device drew the second from the
first's texture, and five sample centres disagreed with the CPU oracle.

## The decision

The key is `ImageKey { samples, grid, factors }`: every field of the upload. The brief asked for an
identity that cannot be reused, and the address is one already — the entry pins the `Arc`, so the
allocation cannot be freed and recycled while the entry lives (the module's ABA argument). What was
missing was not identity but completeness. A content hash was the alternative and was declined: it
answers the same question at the cost of reading every sample on every lookup of a frame, which is
the cost the cache exists to remove. `sample_alpha` is not in the key because `render-raster`'s upload
does not read it; were it to, it would join the key under the same argument.
