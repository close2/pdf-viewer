# 4320 — The parent sizes a `DCTDecode` frame from its header alone

Session 2494. Status: **accepted**. Context: audit 2466 B06; ADRs 4283, 4304 (the region), 1457 (the
`DNL` walk); `CLAUDE.md` principle 3 ("Untrusted input never reaches unsafe code").

## Context

To choose a worker and size the region a raster comes back in, the parent read a frame's grid. For
a frame that defers its height to a `DNL` segment (ISO/IEC 10918-1 B.2.5), it walked the first scan's
entropy-coded data and copied the codestream with the segment moved. That walk is the one a hostile
scan is built to stress, and it allocates for every stuffed byte and restart marker (audit 2313 S02).
It ran in the unconfined process, before any worker was involved.

## Decision

The parent reads the frame header and nothing after it. A deferred height is taken at the most a
`DNL` segment could state: `NL` is 16 bits, and no frame past `MAX_PIXELS` is decoded. So it is
`min(65535, MAX_PIXELS / width)`. The worker is chosen and the region sized on that grid. The worker
reads the segment, decodes, and answers on the grid it defines. The parent already holds an answer
to the header's width and to its own size, and not to its lines (audit 2466 B05). The walk is now the
decoder's work, done where the decoder is confined.

## Consequences

A `DNL` frame may get a larger worker and a larger region than its real height needs. A region is
a `memfd` whose pages are not touched until written, so the cost is address space, not memory. The
brief's other reading, a round trip that asks the ordinary worker for the height first, was not
built. It would put a protocol request in front of every `DNL` frame to save address space that the
first reading does not spend.
