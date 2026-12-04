# 4486 — A distinct raster is charged once, by its `Arc`

Session 2528. Status: **accepted**. Context: the owner's `doc/questions/A1715`, review 2491's Q04,
ADR 4485.

**The decision.** `Interpreter::charge_raster` charges a decoded raster's samples to the rasters
line of the page's resident account, once per address of its `Arc<[u8]>`. The account holds the
`Arc` while it is a key, so the address cannot be reused by another raster. It is called where an
`Image` command is made (`draw_image`) and where a stencil's raster becomes a soft mask. A raster
whose charge passes the total is not drawn, and the run stops. A raster produced at the device's
scale has no samples at interpretation time and is not charged.

**Witness.** `tests/hostile_budgets.rs`: one image drawn ten thousand times is charged its 16 KiB
once and drawn ten thousand times. Sixteen distinct 8192 x 8192 images (4 GiB of RGBA from a few
hundred kilobytes of Flate) are refused by name between the eleventh and the twelfth. In a child
counted under 3.5 GiB, the tree without the charge aborts on the allocator's refusal, the
worker's kill replayed.

**Departure from the finding's test.** Q04's test asked for a refusal before the fifth of eight
8192 x 8192 images. Under A1745 the figure is the account's total, so the test is drawn past the
total instead.

**Costs.** One map lookup per image drawn.
