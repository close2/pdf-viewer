# 4895 — A non-isolated `Normal` group is the isolated group's canvas

Session 2586. Status: **accepted**. Builds ADR 4425 point 2; review 2584's stale row "non-isolated
group". ADRs 4450, 4469; ECMA-388 section 18.5; ISO 32000-2 §11.3.3, §11.4.4, §11.4.5.

## Context

§11.4.5: an isolated group's "elements shall be composited onto a fully transparent initial
backdrop rather than onto the group's backdrop". A non-isolated one starts on the backdrop, and
§11.4.4's result step removes it again before the group is composited with its alpha. ECMA-388
section 18.5 has only the canvas drawn on "a temporary surface" set "to 0.0 (transparent)" — the
isolated group. The writer sent every non-isolated group to the oracle's region.

## Decision

A non-isolated, non-knockout group whose blend mode is `Normal` is written as the same `<Canvas
Opacity>`. By the time the writer states it, the classification has sent every element that is
not `Normal` (and every knockout or blending-space group inside it) to a region, so §11.3.3's
B(cb, cs) = cs holds throughout. Source-over is associative: compositing the elements onto the
backdrop and removing the backdrop gives the elements composited onto transparency, and the
oracle's own construction says the same — it brings a non-isolated `Normal` group back as
`(1 − w)·page + w·buffer`, the buffer having started as the page, which is
`page·(1 − w·αG) + w·G`, the isolated group's result. A non-isolated group's clip is composed as
a product by the oracle (its `alpha_is_shape` intersection is for isolated groups only), which is
what a canvas's clip does, so ADR 4469's clip rule stays isolated-only.

## Consequences

`Construct::NonIsolatedGroup` is gone. Cairo's whole-page groups, often non-isolated, print as
vectors. `stated_constructions.rs` measures ½·blue + ½·green and ½·red + ½·white where §11.4.4
puts them; `read_back.rs`'s whole-page raster test now uses a knockout group.
