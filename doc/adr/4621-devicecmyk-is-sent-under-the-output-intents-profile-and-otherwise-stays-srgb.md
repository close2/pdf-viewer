# 4621 — `DeviceCMYK` is sent under the output intent's profile, and otherwise stays sRGB

Session 2548. Status: **accepted**. Under ADR 4618; ISO 32000-2 §8.6.4.4, §8.6.5.6, §14.11.5
(Table 401); ECMA-388 sections 15.1.4, 15.1.7 and 15.2.4; ADR 1008.

## Context

The case A1835's question named: "a CMYK document's black text could reach a laser printer as K
only". Section 15.1.4: "CMYK color is supported through the use of color management
transformations from an ICC profile", and section 15.2.4's syntax names one. Where no usable
profile is present, "[t]he specific CMYK to be used as the four component data default for vector
data MUST be determined by the consumer [M8.49]" — but a producer "MUST associate or embed a usable
color profile if the color rules above do not guarantee appropriate color interpretation"
[M8.52], and the syntax has no form without a profile URI. `DeviceCMYK` itself names no
characterisation (§8.6.4.4); this tree draws it through a §8.6.5.6 default where one is stated,
else through the page's or document's §14.11.5 `/DestOutputProfile` (ADR 1008), else through
§10.4.2.5's conversion.

## Decision

1. **Under a `/DefaultCMYK`** the colour is `ICCBased` (ADR 4619).
2. **Under an output intent with a CMYK `/DestOutputProfile`**, and no default, the four
   components under that profile, the one profile the document states for what its device CMYK
   means and the one the oracle drew it through. One part, shared by every page that uses it.
3. **Otherwise sRGB, as ADR 4426 writes it.** A profile would be this tree's choice of what the
   document's device CMYK means — exactly the curve-fitting principle 5 forbids — and a profile URI
   to no usable profile, leaving [M8.49] to the consumer, would be markup written to fail section
   15.2's own test of a usable profile. Recorded as a choice: the sRGB form is the oracle's
   §10.4.2.5 conversion, which the screen showed.

## Consequences

A PDF/X document — whose output intent is required — prints its process colours as themselves on
a printer that manages colour, and section 15.1.7's output-ready path is open to a PrintTicket that
names the same profile, which this ADR does not write. A bare DeviceCMYK office document still
prints as the screen showed it.
