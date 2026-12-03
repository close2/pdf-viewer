# 4406 — A release that touched nothing an encode names does not cost it

Session 2516. Status: **accepted**. Context: review 2475, finding R02; ADR 0351 (a still page replays
its encode), ADR 0402; raster's `retained.rs`, `resources.rs` and `raster-scene`'s `scene.rs`. It cites
no clause.

## The defect

The window draws the page and the chrome as two lanes on one device. Each retained encode was keyed on
the device's resource generation, which every release moves. The chrome is rebuilt for a caret blink
or a hover, and its rebuild releases the previous chrome's resources, so the unchanged page was
encoded again on the next frame — 233.8 ms of a 393.1 ms frame on the owner's document.
`tests/chrome_keeps_the_page_encode.rs` draws ten frames of one page under two alternating chromes:
with the carry-over planted off, the page was `Encoded` again at every frame from the fourth on
(`[Encoded, Replayed, Replayed, Encoded, …]`); with it, every frame after the first replays.

## The decision

The generation stood for one question: has any id this encode drew from been released? raster now asks
that question where the generation moved on the same device. `Scene::resources` walks every resource
a scene names — exhaustive matches, so a new variant cannot carry an id past it — once per scene, and
`RetainedScene::carry_over_releases` updates the held key's generation where every named id is still
held. Sound because ids are never reissued and a live id's bytes never change
(`ResourceStore::allocate_id`), so such an encode reads exactly the inputs it was made from. The cost
is one lookup per name on a frame after a release; the walk itself is paid once per scene.
