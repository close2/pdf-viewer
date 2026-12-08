# 5023 — The confined GTK window offers its marks to the graphics device first

Session 2602. Status: **accepted**; it supersedes ADR 5007's decision. ADRs 2049, 2070, 0725, 0729,
1831, 5005; `CLAUDE.md` principle 2.

## Context

ADR 5007 left `quorra-gtk --confined` drawing every page that crossed as marks on `render-cpu`'s
interruptible thread, because the device's read-back lane (`viewer_device::renderer::ReadBack`, a
`viewer_host::drawing::PageLane`) took only a `viewer_core::RenderRequest`, whose token a confined
host cannot hold. Principle 2 puts page one on the device by default.

## Decision

`PageLane`, `Handed` and `ReadBack` take their request as a parameter, `R: DrawRequest`, defaulting
to `RenderRequest`, so the in-process GTK, Qt and C windows name the same types as before. What the
lane reads of a request is its page, its document, its list, its target and its ink; the first four
were `DrawRequest` already, and **the ink joins the trait** (`DrawRequest::ink`, required): it is the
identity a lane prices a picture and remembers a refusal by, and it must be stated by whoever holds
the request rather than defaulted, since a wrong default would reuse another picture's refusal. A
request that names no document (a window of one) is document zero to the lane.

The confined window cannot read the viewer's ink, which stays with the worker, so it counts its own:
a page's list that crossed again as the same `Arc` (ADR 0725) keeps its number, and any other list
is a new one. That errs only towards a new picture — a price learned again — never towards an old
picture's refusal on new marks. It offers each page's marks to the lane before the drawing thread,
gives the drawing thread whatever the lane hands back (refused, predicted slower, no device),
prices the drawing thread's draws to the lane, and says the lane's title sentence (ADR 1831) and
`NO_DEVICE_TITLE` as the in-process title does. `quorra-gtk --confined` brings the device up before
GTK, beside the worker's start (`ConfinedDevice::bring_up`); `--cpu` still means no device.

## Consequences

Escape's interrupt reaches the drawing thread and not the device, which has none (ADR 0729): a page
on the device finishes and is shown. That is the in-process window's position too — the lane takes
only a page predicted inside the warning bound, and hands the rest to the thread Escape reaches —
so the confined window gains no draw a reader cannot stop that the default window lacks. The default
launch path is untouched (`state.sh launch`). The confined window's test runs on the adapter the
environment selects and prints it; a hardware device holds the shared lock for its life through
`raster_gpu`'s section hook (ADR 2675).
