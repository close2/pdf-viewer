# 2466 — The confinement boundaries audited since review 2385

A read-only audit of main at `a1771fc78`. It built nothing and ran no gate. I worked in the worktree
`pdf-viewer-audit`.

The question is what changed at the process boundaries since review 2385 (`1e2629d15..a1771fc78`
over `viewer-confined`, `confined-transport`, `pdf-sandbox`, `pdf-media-worker` and
`pdf-script-worker`, about 5,600 added lines), read as an attacker who holds the document and a
hostile worker would read it. The priorities were a host that trusts a worker's value, an unbounded
allocation or cost a worker drives, a profile wider than its worker needs, and a worker's question
to its host outside an exchange the host waits on (record 2458's trap). The evidence is the code.
Each finding names the failing test a fix round writes first.

The findings are in `doc/reviews/2466-confinement-boundaries-audit/findings.json`, ids `2466-B01` to
`2466-B07`: **7 findings: 1 high, 3 medium and 3 low.** One (B04) is on round 2462's committed
branch, which is not yet merged. Two (B05 and B06) are latent on main and become live when round
2465 routes `DCTDecode` through the decoder worker.

## The findings

| id | severity | one line |
|---|---|---|
| B01 | high | The confined viewer's read-ahead thread asks the host for a face while the host waits on nothing. That is 2458's trap, shipped: two threads read one socket, and a request can land inside an answer. |
| B02 | medium | `Profile::Decoder` and `Profile::Interpreter` both run `zune-jpeg`'s own `unsafe` over a document's bytes, and both still admit `mmap` and `mprotect` with `PROT_EXEC`. The script profile already refuses both. |
| B03 | medium | `quorra-confined` prints event strings that come from the worker without escaping them: `FreshCopyOffered`'s refusal, which is new in this range, and the notes of `Refused`, `Warned` and `Reported`. These are sites of 2385-W02's class that W02 did not name. |
| B04 | medium | (round 2462's branch) The outline and samples store fingerprints an object by its length and its two 2 KiB ends. A worker can fill one bucket, which makes K x K full-length comparisons per turn on the host, with no cap. |
| B05 | low | A JPEG answer is not checked against its request. A luminance plane answers a raster request, the grid is never compared with the frame header the parent reads itself, and a sized worker's answer bound is up to 2.5 times the honest maximum, zero-filled before the read. |
| B06 | low | Choosing the worker for a frame whose height is deferred to a `DNL` runs `first_scan` and `frame_as_defined` in the unconfined parent. |
| B07 | low | The build stamp hashes the worker crate's `src` and the transport's `src`. It does not cover `pdf_script::wire`, which the script worker carries whole, or `pdf_font::provider`'s face-request encoding. |

**What a compromised worker or a hostile document can do today.** B01 needs no compromised worker.
A document whose next page names an unembedded font that page one did not name puts the confined
viewer's conversation out of step at the next command, and the window then restarts or loses its
worker. B03 lets a compromised worker, and through `Reported` sometimes the document alone, write
escape sequences to the reader's terminal. B02 is what stands between a codec memory defect and
code execution inside the worker. B04 lets a compromised worker spend the host's processor at every
turn once 2462 merges.

## The brief's list, item by item

- **Every value the host takes from a worker, checked before use.** The new reply and event
  decoders are strict: `decode_ahead_state`, the `FRESH_COPY*` events, the `snapshot` byte,
  `Reply::RevocationLocations`, and `answering::check`, which ends a worker that answers another
  question (2385-W09). `HeldLists` reuses a list only on byte equality, and `retain` partitions by
  the pages a frame lists. The media PCM `rate` and `speakers` (W10) and the script `steps`
  (`charged`) are now held to what an engine produces. The gap is B05: the decoder protocol's
  JPEG answer.
- **Budgets on what a worker makes the host hold.** `HeldLists::left` is charged against the memo
  budget in encoded bytes and is dropped whole when it does not fit. `by_page` is bounded by one
  frame. The resource-request count is now per host for its whole life (`requests_brokered`). 2462's
  `Shared` holds `Weak` entries and forgets them at every frame's close, so its memory is what the
  host holds anyway. Its time is not bounded (B04). The read ahead holds nothing on the host.
- **The open answered before page one (`PDFVCF20`).** `FRAME_ANTICIPATE` is an exchange of its own.
  The worker answers it once per open and otherwise with nothing, and the host takes only
  `FRAME_EVENTS` or a refusal. What the host trusts in the open's events has not changed since 2385.
- **The worker's build-stamp check.** `Host::start` refuses `OtherBuild` before any frame and kills
  and reaps the worker. A wrong stamp becomes `Spawn` rather than a death that a restart answers
  (ADR 4123). Every protocol now carries a stamp: the viewer, media, script, vfs and transform
  protocols use `CONFINED_BUILD`, and `pdf-sandbox` uses its own. The stamp is a compatibility
  check and not an authentication: a hostile worker can send the right stamp, which is a constant
  in the host's binary. The finding is its coverage (B07).
- **The DCT route.** `decode_in_place` is the same decoder the worker runs, under `run_here_within`,
  which returns at once inside a confined process. Every process that links `pdf-model` still
  links all of `zune-jpeg` and runs it on the document's bytes. ADR 4283 records this as the
  owner's option 1 until Q1609's construction lands (round 2465), so it is not filed. What it costs
  the confined viewer is B02. The routing for the worker route is B05 and B06.
- **seccomp and Landlock against each worker's calls.** The interpreter's new `clone` rule
  (`CLONE_THREAD` only) and `clone3`'s `ENOSYS` filter are correct as written. The second filter is
  installed first, and the kernel takes the most restrictive answer. Nothing in the range widened a
  profile. B02 is a width that was already there, and it matters now because the code behind it
  changed. Round 2465 (uncommitted in `pdf-viewer-lane3`) adds `PERMITTED_DECODER_EXTRA` for the
  decoder's threads and its sealed region. A fix for B02 should land beside that change or after
  it.
- **A worker's question outside an exchange.** The `Preparing` thread reads the outline and the
  page tree and asks nothing. The drawn-while-read thread runs inside an exchange. Progress
  notices are not installed on the read-ahead thread. The read-ahead thread's face requests are the
  exception (B01): ADR 4244 considered the progress channel and not the face port.

## Read and not read

Read: the code changes in the five crates over the range; `link.rs`'s resource port; the serve
loop, `Preparing` and `ReadingAhead`; `viewer_core`'s read ahead and `first_read`; `pdf-sandbox`'s
routing, bounds, response parsing, profiles and `jpeg::worker_samples`/`decode`/`decode_in_place`;
`quorra-confined`'s event arms and read-ahead call; and round 2462's `Shared` store from its commit.
ADRs 4269, 4271, 4244 and 4283 (in part), records 2458 and 2461, and reviews 2385, 2307 and 2313
(their finding lines only, so as not to re-file them). Not read: `jpeg/cut.rs`, `restart.rs` and
`hostile.rs` in depth (they moved from `pdf-model`, and 2313-S02/S06/S07 already cover them);
`display_list.rs`'s decode for amplification; the media and script workers' own serve loops; ADRs
4256, 4270 and 4272, record 2455, and record 2462 and ADRs 4284 to 4289, which are not on main.

## Fix groups, in order

1. `read-ahead-asks-inside-an-exchange` (B01). Either the read-ahead thread may not ask, which
   needs a per-thread "no host here" in `pdf_font::provider` and a read that abandons itself where a
   face is wanted, so the turn reads the page inside its exchange; or one reader thread owns the
   socket and routes `RESOURCE_ANSWER`. The first is smaller.
2. `profiles-refuse-executable-mappings` (B02). Give `Profile::Decoder` and `Profile::Interpreter`
   the script profile's `mmap` condition, and allow `mprotect` only without `PROT_EXEC`. Sequence
   it after 2465 merges, because 2465 edits the same list.
3. `worker-text-escaped` (B03). Escape every event string a host may print, once, at
   `viewer-confined`'s decode.
4. `shared-store-bounded` (B04). Cap a bucket's live entries, or fingerprint with a keyed hash of
   the whole run below a size and of keyed sampled offsets above it. The 2462 merge or the round
   after it takes this.
5. `decoder-answers-held-to-the-request` (B05, B06), with or after 2465's worker route.
6. `build-stamp-covers-the-wire` (B07).
