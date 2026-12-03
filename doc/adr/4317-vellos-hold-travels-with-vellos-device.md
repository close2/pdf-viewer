# 4317 — vello's hold travels with vello's device

Session 2486. Status: **implemented**. Context: ADR 2664, ADR 2675; audit finding 2479-K02. It cites
no clause and moves no ledger row.

`render-gpu` installs no section hook, so a test that draws on vello takes `gpu_lock::Hold` itself.
Five `render-raster` cross-backend tests (`dotted_rule_end`, `thinnest_line_on_every_backend`,
`mitre_limit`, `dashed_close`, `singular_transform`) took it as a local of the `backends()` helper and
moved the vello device into a closure: the hold was released when the helper returned, vello then
drew only under raster's section if raster's device existed, and with no lock at all where it did
not (`singular_transform` omits raster's arm when raster has no device).

`gpu_lock::HeldDevice<T>` (test support) is the device and its hold as one value: the hold is taken
before the bring-up, the device is declared first so it is released first, and the device is reached
only through a method, so a closure that uses it captures the whole value rather than the one field
it names (edition 2021's disjoint capture would otherwise leave the hold behind). The five helpers
use it, and `singular_transform`'s `vellos_hold_lasts_as_long_as_its_device` drops raster's arm and
asserts the process still holds the lock while vello's arm is alive and lets it go with it.
