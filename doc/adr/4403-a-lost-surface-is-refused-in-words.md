# 4403 — A lost surface is refused in words

Session 2516. Status: **accepted**. Context: review 2479, finding K04; `viewer_device::lane::swapchain`
and the confined host's copy. It cites no clause.

`SurfaceProblem::Lost` answered `AskAgain`, on the reading that raster had marked the surface for
reconfiguration. That holds for `Outdated` and `Timeout`; for `Lost`, raster marks nothing, and wgpu
30's `CurrentSurfaceTexture::Lost` says the surface "needs to be recreated" by `Instance::create_surface`
from the window. A lost surface therefore asked for a frame on every tick and presented none, in
silence. Both hosts now answer it `Refused` with `lane::SURFACE_LOST`, which the flagship prints once
with its existing "cannot present again until it is restarted" line. Recreating the surface needs the
window handle, which raster's surface state does not keep; building that is left, and the refusal is
what is true until it exists.
