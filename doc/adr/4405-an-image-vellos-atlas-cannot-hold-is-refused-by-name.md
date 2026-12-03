# 4405 — An image vello's atlas cannot hold is refused by name

Session 2516. Status: **accepted**. Context: review 2479, finding K05; ADR 0127 (vello's silent blank
frame, the first buffer); `crates/render-gpu/src/lib.rs`; `vello_encoding` 0.9.0's `image_cache.rs`
and `resolve.rs`. It cites no clause.

vello 0.9 places every image of a scene in one atlas of at most 8192 × 8192 texels and draws an image
it cannot place as nothing. `render-gpu` sends page images at their grid and each soft mask as a
target-sized image there, so a 9000 × 16 image, or five masks at 4000 × 5600, rendered `Ok` with marks
missing. `render_checked` — every vello render goes through it — now reads the scene's encoding
before rendering and refuses with `GpuRasterError::ImageAtlas` where an image is wider or taller than
the atlas, or the images together need more than its area, each image counted once by its blob's
identity as vello counts it.

**A new direct dependency, `vello_encoding`**, the version vello itself resolves: the `Patch::Image`
entries are the only place vello 0.9 states which images a scene sends to the atlas, and naming the
enum needs the crate. It adds no code to the build.

**What is not covered, stated**: the two checks are what no packing can beat. A scene inside both can
still fail guillotiere's packing, or meet an atlas that still holds the two frames before's images,
and vello then drops an image as before. Closing it needs vello to say what it dropped, or this crate
to run vello's resolver itself; neither was built.
