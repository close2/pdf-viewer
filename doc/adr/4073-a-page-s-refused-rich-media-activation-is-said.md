# 4073 — A rich media activation its page asks for is said when it is refused

Session 2409. Status: **accepted and built**. Code: `viewer-core`'s `interact/rich_media.rs`
(`raised`). Clauses: ISO 32000-2 §13.7.2.2.2, Table 335 `/Condition` `PO` and `PV`. Review 2391
finding Y08.

## Context

Table 335 lets a page activate a rich media annotation: `PO`, "the annotation is activated as soon
as the page that contains the annotation receives focus as the current page", and `PV`, "the
annotation is activated as soon as any part of the page that contains the annotation becomes
visible". A press's refusal — a `3D` configuration, no instance of the kind, Table 343's "The subtype
shall match the asset file type", an asset the players do not take — was said (ADR 3819); the
page's was dropped, `raised` matching only the played answer, and with it the settings' notes. The
module said "no person asked". Principle 1 makes no exception for the asker.

## Decision

1. The refusal is said with the condition that activated the annotation named, and the settings'
   notes beside it, on either answer; the annotation keeps its normal appearance, §13.7.2.1's
   inactive state.
2. Nothing is handed over as a file: the press's hand-off (ADR 2399) answers a person asking for
   the content, and a page turn is not one.

## Tests

`rich_media_activation.rs::a_refused_configuration_activated_by_its_page_is_said` — `PO` and `PV`,
a `3D` configuration and a `Video` instance whose asset is a sound.
