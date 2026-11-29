# 3954 — A stored `/R` or `/D` is regenerated beside `/N`, or removed

Session 2337. Status: **accepted**. Context: ADR 3953, ADR 1676; review 2332 finding M03; ISO
32000-2 Table 170, §12.5.5, §12.7.4.3.

Table 170 gives `/R` and `/D` "Default value: the value of the N entry", and §12.7.4.3 states the
regeneration only for `/N`, whose new stream becomes the normal appearance. A stored
rollover or down stream still draws the value it was written with, so a reader that honours it
shows the old value on hover and on press. Two answers keep the file truthful: remove the entry,
so that it defaults to the new `/N`, or regenerate it. The save **regenerates each from its own
stream**, by the same splice §12.7.4.3 gives `/N`, because that is what this viewer draws in
those states (the drawing path regenerates whichever state it shows) and it keeps the producer's
pressed or hover styling; each is a new object (ADR 3953). Where a state cannot be regenerated
whole — no stream, a stream that does not decode, a layout that drew only part — the entry is
**removed**, the answer Table 170's default makes correct. A widget whose `/N` is constructed
rather than spliced (no stored stream, or a script's construction) has its `/R` and `/D` removed.
