# 4404 — The group-blit bound is asked before the first soft mask is drawn

Session 2516. Status: **accepted**. Context: review 2479, finding K06; `pdf_render::check_group_blit`;
`crates/render-gpu/src/lib.rs`. It cites no clause.

`GpuRasterizer::rasterize` rendered every soft mask before `scene::build` asked the bound, so a page
past `MAX_GROUP_BLIT_PIXELS` was drawn on the shared device mask by mask before it was refused.
`evaluate_soft_masks` — the one route to a mask render, for the rasteriser and the window alike — now
asks the bound first when the list carries a mask. The test builds a mask the scene builder refuses
on sight and a page past the bound: on main the answer was the mask's ("image is 2x2 but holds 4
bytes"), and now it is `GroupsTooCostly`. The second half of the finding — N masks each holding a
target-sized image at once, which the demand does not count — is bounded only where those masks reach
the page's image atlas (ADR 4405); a count of masks against the target is left.
