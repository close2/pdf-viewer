# 4067 — An RGB or grey intent the operator supplied says the drawing moves

Session 2407, an archive round. Status: **implemented** (`pdf-transform`:
`archive/decision/colour_and_graphics.rs`, `output_intent_sentence`). Context: review 2390 Q03;
ADRs 0009, 0927, 2691. Clauses: ISO 19005-2 sections 6.2.3, 6.2.4.3, 6.2.10.

`output_intent_sentence` varied the sentence only for a CMYK intent, so a supplied RGB or grey
profile carried "This renderer already showed those colours that way", which is true of the shipped
sRGB profile only: this renderer draws `DeviceRGB` and `DeviceGray` through an intent of the same
component count, so a supplied profile with other primaries or another tone curve moves them.

The sentence is now chosen on the family and the source together: the shipped sRGB keeps the row's
sentence (tested within a level); a supplied RGB profile says the values now draw wherever it differs
from sRGB; a supplied grey profile says the same of its tone curve. No grey profile is shipped as an
intent and a configured press is CMYK only, so those pairs keep the row's sentence. Two tests build
the profiles (Adobe RGB's primaries over the shipped sRGB; a linear grey) and see the drawing move.
