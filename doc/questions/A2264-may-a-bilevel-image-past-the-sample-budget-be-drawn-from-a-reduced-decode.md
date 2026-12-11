Status: complete
Given: 2026-12-11, in conversation — transcribed by the round
Owes: implement row-by-row k x k integer coverage reduction in the sandbox CCITT and JBIG2 decoders (and `pdf-model` budget check) for bilevel images exceeding `MAX_SAMPLES`, reporting the reduction aloud like ADR 0321 (ADR 6311). Also note for future work: consider whether on-demand viewport/region resampling from a packed 1-bpp buffer (or partial decode if non-trivial sequential state permits) is worthwhile to preserve full resolution when zoomed in, or accept refusal/integer reduction if too slow or complicated

> Q2264 agreed, but can't we resample parts on demand? then a user could still zoom in and get the high quality. (refusing this is acceptable, if too slow or complicated)

Reading: Option 1 is chosen now so oversized 600-dpi bilevel pages draw cleanly within `MAX_SAMPLES` via row-by-row integer coverage reduction (reported aloud, never silently). As an additional owner note, investigate/consider on-demand region resampling when zoomed in (e.g. from a compact 1-bpp packed buffer, since CCITT/JBIG2 bitstreams are sequential from row 0) if it can be done cleanly without undue complexity or slowness; refusing on-demand resampling is acceptable if it is too slow or complicated.
