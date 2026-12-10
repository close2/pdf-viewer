# 6237 — The launch after an install is measured with its shader cache empty

Session 2754. Status: **accepted and built**. Principle 2 (*Startup time is a first-class
requirement*: cold bring-up "its own gate … so that a regression in the driver, the adapter
selection or the shader set is legible as itself"). Review 2309's P10; ADRs 1969, 2662, 2663,
2664, 1891, 5223.
Code: `crates/viewer-ui/tests/launch_path.rs` (`COLD_SHADERS`, `SHADER_CACHE_VARIABLES`,
`EmptyShaderCache`, `run_child`, the gate's two new figures). Bands: `doc/checks/launch-path.toml`
(the argument), `doc/checks/machines/*/launch-path.toml` (`cold_shaders_bring_up_ms`,
`cold_shaders_first_page_ms`). The session worked in `~/scratch/agent/r2754/`; every reading is
in the table below and above each band.

## Context

Every clock in the launch gate was taken with the driver's on-disk shader cache warm: the gate's
own earlier children fill Mesa's `mesa_shader_cache_db` and RADV's `radv_builtin_shaders` under the
user's cache directory, and every later child reads them back. A person meets the cold cache once
per install, and again after every driver update, because the update changes the cache's key. That
launch compiles every pipeline page one's frame asks for, and no figure measured it.

## Measurement

The bring-up child and the first-page child of `doc/PDF20_AN001-BPC.pdf`, the warm cache against
an empty directory named by the three variables below, interleaved, three populations of nine on
the server VM's RX 580 (RADV, Mesa 25.0.7) at one-minute loads of 40 to 54. Quickest of each
population, in milliseconds:

| | warm | empty cache |
|---|---|---|
| bring-up | 64.1, 71.9, 57.1 | 76.7, 69.6, 68.0 |
| page one | 94.3, 110.8, 98.8 | 256.2, 283.0, 242.9 |

Every empty-cache child wrote 3.7 MiB of shaders. Page one's frame is where the cost is: about
150 ms, against 5 to 12 ms for the bring-up, which compiles only RADV's meta shaders, since raster
returns the device before its warm set.

## Decision

1. **Two figures, each its own band**: `cold_shaders_bring_up_ms` and `cold_shaders_first_page_ms`,
   the existing bring-up and first-page children run again with the phase suffix `+cold-shaders`.
   The second uses the calibration document, the gate's smallest row, so the figure is the
   compiles rather than a large page.
2. **The parent makes the empty directory**, one per child, and removes it when the child ends.
   It points `MESA_SHADER_CACHE_DIR` (Mesa's disk cache: RADV, lavapipe, llvmpipe, radeonsi),
   `XDG_CACHE_HOME` (where that cache falls back to, and where RADV keeps its meta shaders) and
   `__GL_SHADER_DISK_CACHE_PATH` (NVIDIA's) at it. The warm children unset nothing, so a person's
   own setting of any of the three is what the warm figures meet.
3. **A figure is judged only where the driver wrote into the directory.** A driver that ignored
   all three variables read its warm cache, and its figure is a warm one under the cold name.
   `run_child` reports `shader_cache_written_kib`, and a figure with nothing written is printed
   as not judged. This is trap 34's guard, made of what moves the figure.
4. **Both figures are carve-out figures** (ADR 1891), because the device is on their path.
5. **Bands**: the server VM's RX 580 row takes ADR 1969's rule over the three populations:
   `57.7 .. 92.0` and `206.4 .. 339.6`. They were taken above the load ceiling, because the round
   had no quiet machine, and the file says so above them; a quiet `tools/bands.sh retake` replaces
   both. The OpenGL and lavapipe rows state `none` (ADR 5223's rule for a machine not yet read):
   the figure prints there and judges nothing until a round measures it.

## Consequences

The gate spends eighteen more children, about forty seconds on this machine. A regression in the
shader set's size, or a pipeline added to the first frame, now moves a figure of its own rather
than hiding in the warm cache. Nothing in the program changed: whether page one should compile
fewer pipelines when the cache is cold is a question for `raster-gpu` with this figure in hand.
