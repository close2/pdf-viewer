# 5982 — The two lowest departures read again sentence by sentence, and kept

Session 2722. Status: **accepted**.
Context: ISO 32000-2 §7.4.9 and §11.5.3; `doc/questions/A23` (ADR 2552), `doc/questions/A348`
(ADRs 2793, 2863, 5765).

## Context

Of the ledger's nine `departed` rows the two lowest are §7.4.9 and §11.5.3. Each departs from one
sentence, and each departure was the owner's choice rather than the tree's shortfall. The question
for each was whether the departure is still true, what meeting the sentence would cost today, and
whether it can be closed.

## Decision

**§7.4.9, "PDF processors shall support the JPX baseline set of enumerated colour spaces"** —
departed for 19 (CIEJab) alone. Still true: `JPX_ENUMERATED_DRAWN` and the three PIMA 7667 spaces
are the spaces drawn, and 19 takes the clause's fallback. Principle 3's confinement does not stand
in the way — the codec already decodes the samples in the confined worker, and the colour step is
`pdf-model`'s, after the decode. What it costs is CIE Publication 131's model and a documented
choice of viewing conditions (ADR 5765); the owner declined the publication (A348). Kept.

**§11.5.3, "For CIE-based spaces, convert to the CIE 1931 XYZ space and use the Y component as the
luminosity"** — departed for every CIE-based mask group. Still true: `soft_mask.rs` weighs three
components by `Luminance::device_rgb` and four by `Luminance::device_ink`. Principle 2's cost is
nil: the colorimetric `Y` already exists (`RgbRoute::luminance`, `Press::luminance`) in the same two
shapes, so meeting it is the call site alone. The owner chose the common behaviour (A23). Kept.

Neither row's note is reworded to close it; each has one sentence added saying what was read and
what meeting the sentence costs.

## Consequences

- Both rows stay `departed`; no test changes, because no behaviour changed.
- Either is closed by the owner's word alone: a reopened A348 with CIE 131 held, or A23's
  "spec-conformance" flag, which here is a call site and a test.
