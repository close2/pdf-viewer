# 4125 — A worker's counts are bounded where the host reads them

Session 2422. Status: **accepted**. Context: review 2385 finding W10; ADR 2506 (a cascade's
step ceiling); ADR 3382 (AAC in the media worker).

**Script steps.** The XFA calculation charges each run's `Ran.steps` against what is left of the
activation's ceiling, and the confined client adopted the worker's `Done.steps` as it came: a
worker reporting 0 never spent the budget, leaving XFA 3.3 page 380's means of ending a seemingly
infinite loop to the wall deadline alone. The client now charges `charged(reported, handed)`: at
least one step a run, since a run is a round trip the host paid for, so a cascade runs at most
`handed` scripts whatever comes back; and a count past `handed + 1` is refused as a garbled reply,
the worker lost by name, because `pdf_formcalc`'s evaluator stops at the first step past a budget
that is at most `handed`. The one honest count raised is a script with no expression, which costs
one step on the confined route rather than none. The bound is the host's decode, not `pdf-model`'s
`xfa` module, which keeps taking a `Runner`'s word as its contract says.

**PCM rate and speakers.** `decode_pcm` now refuses a rate past `aac::MAX_RATE`, twice a 24-bit
explicit sampling frequency (the largest an `AudioSpecificConfig` states, which `rusty_aac` reads,
doubled by spectral band replication), and a speaker mask that is neither 0 nor one speaker a
channel, which is all `aac::speakers` writes. Neither bound chooses which streams play.
