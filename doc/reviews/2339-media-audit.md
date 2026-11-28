# 2339 — Media playback audited against clause 13 and RFC 0015

A read-only round on main at `32d903836`; worked in the worktree `pdf-viewer-audit5`. Nothing was
built, run or fixed. The round read ISO 32000-2 §13.2.2 to §13.2.5 and §13.3 in `doc/md/` against
`pdf_model::media`'s judgement, the play parameters, `pdf-media-worker` (its host half, its wire,
its worker, the MP4 reader and the H.264 output order), `Profile::Media`'s limits, and
`viewer_host`'s media level, hand-off, video and sound players. RFC 0015 sections 4 to 6, ADRs 1960
and 3526, and A946 and A1006 were the plan read against. The findings are in
[`2339-media-audit/findings.json`](2339-media-audit/findings.json), in review 2038's schema: **8
findings, none high, 4 medium, 4 low**. One question goes to the owner, Q1240.

Reviews 2307 to 2336 were checked so that nothing is filed twice. This includes 2307-S16 (a video
run's wall clock is set by the file's stated durations), 2307-S12 (missing fuzz targets), 2309-P07
and P08 (the sound helper and the posters before page one), 2315-E12 (the wire's `String` errors),
2316-R03 (`--media-files=` in the confined window) and 2317-C02 (reap without kill).

## The findings, in order of what they cost a reader

- **U01 (medium).** A field-coded H.264 clip is said to be "this machine's own player's", and
  nothing hands it on. `Seen::HandOn` is a sentence, and no window acts on it. CLAUDE.md, RFC 0015
  section 6 and ADR 3526 all promise the hand-off.
- **U02 (medium).** Whether this program's own player takes a clip is decided by `/CT` alone. So
  ADPCM or MP3 in WAVE, MP3 or ALAC in MP4, and every non-H.264 QuickTime or 3GPP movie is judged
  viable, then refused when it is played. It is neither handed on nor passed over for the
  selector's next rendition, which goes against §13.2.3.3's "the first viable media rendition …
  shall be played".
- **U03 (medium, security).** An embedded clip whose `/CT` the table does not list is written as
  `clip`, with no ending, and the opener chooses its handler by content. Only seven magic prefixes
  are screened. A desktop entry or a Java archive therefore passes, although `RUN_BY_HANDLERS`, the
  module's own list of kinds a handler runs, names `desktop` as "the one that matters most".
- **U04 (medium).** A form XObject clip is refused with a sentence that cites the older clause 13
  exclusion. That exclusion no longer covers it, and §13.2.4.2 makes this processor its player. Q1240
  asks whether it is in scope.
- **U05 to U08 (low).** Table 279's `/P` is always unmet, on the premise "the 13.2.5 row is
  partial", and that row is implemented (U05). No host has a place to state the four preferences or
  the monitor facts Table 279 tests (U06). The worker's sentences reach the terminal with control
  characters (U07). H.264 output order goes wrong across an MMCO 5, and the fixed 16-picture hold
  delays every first picture, and no measurement prices that delay (U08).

## What holds

- **No document byte reaches unconfined decoding code in the host.** The host half reads only the
  first 32 bytes of each top-level box, plus the windows and movies it cuts where the worker's
  answers say. Every answer is checked against the file's length and against the request it
  answers, and a worker that answers out of bounds is killed and not believed again. The sound
  formats, the WAVE and MP4 readers, AAC and H.264 run only in the worker. The worker confines
  itself before it reads a frame, with no filesystem, no network, a 256 MiB address space and one
  descriptor slot for the ring.
- **The MP4 reader's bounds are counted, not assumed.** Access units are capped at 2^20, tables at
  eight times that, boxes at 2^16, edits at 1024 and a movie at 8 MiB, and every unit is checked
  inside the file. The `stsc` walk is linear in chunks plus units, and the `stts` walk is bounded by
  its own entries.
- **The judgement follows §13.2.2's rules.** MH is honoured and BE is set aside. BE is ignored where
  MH states the same entry. The media criteria apply in both dictionaries, with BE's unrecognised
  entries excepted. Table 286's `/TF` is read as TEMPNEVER when unrecognised and is routed to the
  reader's level as a restriction. Tables 296 and 300's unrecognised `/S` makes the rendition
  non-viable. The depth-first search has a cycle guard, and its depth and width bounds are said
  once.
- **The level.** `MediaFiles` defaults to `ask`. Sounds and video played here, and files handed on,
  go through the same four answers. A file beside the document is screened by `launched::program`.
  The temporary file is created anew in a fresh `0700` directory and named by this program.

## Read, and not read

Read by range: `pdf-model`'s `media.rs` (the walk, criteria, clip data, sections, players),
`media/playing.rs`, the head of `media/container.rs`, and `media/screen.rs`'s `Screens`;
`pdf-media-worker`'s `lib.rs`, `client.rs`, `client/video.rs` (forward runs), `wire.rs` (box,
movie, track and picture decoders, `sentence`), `worker.rs`, `mp4.rs` (access units, edits,
presentation), `video.rs` (output order) and the head of `sound.rs`; `pdf-sandbox`'s media limits and
filter; `viewer-host`'s `policy/media.rs`, `policy/launched.rs`'s lists, `video.rs`'s head and its
interlaced arm, `video/poster.rs`, `sound.rs`'s refusal and levelling; quorra's media dispatch.

Not read: `aac.rs` beyond its object-type gate; `vui.rs`; `client/video.rs`'s backward pass and
`Timing`; `mp4.rs`'s video sample description and `avcC`; `container.rs`'s AVI, AIFF, SWF, ASF and
program-stream readers; `media/deprecated.rs` (§12.6.4.9, §13.4's movie dictionary) beyond its
`Processor` use; `media/rich_media.rs`; the screen parameters' window placement; the sound sink's
conversion and the media clock; and the GTK, Qt and C ABI hosts beyond the sentence they say.
§13.2.6 and §13.2.7 were not compared line by line.

## Fix groups, in order

1. **media-hand-on**: U01 and U02 together. Add one hand-off route for a clip this player
   refuses, with Table 286's `/TF` read again and the reader's level asked. Then decide whether a
   refusal reached before playing makes the rendition non-viable for the walk.
2. **media-hand-off-boundary**: U03 and U07. Screen a written clip's content for the
   `RUN_BY_HANDLERS` kinds, or hand on only listed types. Strip control characters from every
   worker sentence.
3. **media-scope**: U04, after A1240.
4. **media-ledger-sweep**: U05 and U06. Restate `/P`'s reading. Give `Processor` a host's
   preferences and monitor facts. Rewrite the four 13.2.3 ledger notes as *what is*.
5. **media-h264-output**: U08, measurement first.
