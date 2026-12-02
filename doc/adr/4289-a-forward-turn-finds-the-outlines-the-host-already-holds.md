# 4289 — A forward turn across the boundary finds the outlines the host already holds

Session 2462. Status: **implemented**. Context: ADR 4272 (the forward turn's +1.3 to +4.4 ms, the one
figure its cuts did not reach), ADRs 4256 and 4269 (the instrument; the turn back's held lists), ADR
0725 (a host holds what it decoded, by bytes), ADR 0297 (`render-raster`'s caches keyed by `Arc`
address, each entry pinning its `Arc`); `doc/questions/A1128`. It cites no clause and moves no ledger
row.

## The profile: where the forward turn's boundary goes

`examples/confined_against_in_process` now times a forward turn in its parts and prints the quickest
turn's: `turn_handle_ms` (the turn's command — in process the page's interpretation, confined its
crossing, inside which the worker interprets and encodes), `turn_frame_ms` (the frame query: the
crossing and the host's decode; nothing in process), `turn_draw_ms` (the device's rasterisation of
the list), and, off the clock on the same list, the codec's `turn_encode_ms` and `turn_decode_ms`.
`turn_outlines` and `turn_outlines_held` count the page's distinct outlines and those that are the
same `Arc` as one the page before it named, which is what the device's outline cache finds.

One sitting before any change, six runs, arms alternated, the first arm alternated by run, on the
RX 580 under the code's own lock; the one-minute load 15.6 at its start and 10.0 at its end. Medians,
in process → confined, the boundary (ms):

| document | `turn_ms` | `turn_handle_ms` | `turn_frame_ms` | `turn_draw_ms` | decode (off clock) |
|---|---|---|---|---|---|
| BPC | 11.22 → 13.02, +1.79 | +0.11 | +0.35 | 9.47 → 10.91, **+1.44** | 0.10 |
| WTPDF | 14.69 → 17.43, +2.74 | +0.22 | +0.53 | 12.52 → 13.98, **+1.46** | 0.29 |
| EC3 | 14.44 → 17.56, +3.12 | +0.29 | +0.67 | 11.20 → 13.62, **+2.42** | 0.41 |
| PDF32000_2008 | 11.20 → 13.60, +2.40 | +0.35 | +0.50 | 9.04 → 10.59, **+1.55** | 0.38 |

Every reading of the confined arm's draw: BPC 10.63, 11.80, 11.91, 10.85, 10.98, 9.77; WTPDF 12.13,
12.24, 15.60, 13.68, 14.28, 15.07; EC3 13.98, 14.18, 13.28, 12.58, 13.96, 12.28; 2008 12.38, 10.65,
10.53, 10.03, 10.37, 10.69 (the in-process arm's: 8.35, 10.23, 9.58, 10.26, 9.37, 9.18; 10.36, 13.02,
11.27, 12.03, 13.50, 14.89; 12.36, 11.11, 10.30, 12.22, 11.29, 10.80; 11.27, 8.92, 8.57, 9.17, 7.91,
9.22). The encode is 0.10 to 0.33 ms in either arm's list and the decode 0.10 to 0.41 ms.

**The draw is the largest part, 53 to 80 % of the boundary**: the worker's interpretation costs what
the in-process window's does (+0.1 to +0.35 ms), the crossing and the decode together 0.35 to
0.67 ms, and the device +1.4 to +2.4 ms more to draw the same marks. The difference is the outlines:
the in-process window hands two pages the glyph outlines its font caches hold, so the device's
outline cache, keyed by the `Arc`'s address, finds most of a new page uploaded already; a stateless
decode handed the new page new `Arc`s for every outline it shared with the page on hand, and the
device uploaded them all again.

## The decision

**The host's decoder finds an outline, an image's samples or a shading kind again by its bytes.**
`display_list::Shared`, held in `HeldLists` beside the lists, keeps every object a decode read as a
`Weak` beside the bytes it decoded from (samples are compared with themselves rather than kept twice).
A later list's table entry whose bytes are exactly an entry's that is still alive is handed that
entry's `Arc`, so the device's caches hit as they do in process. Byte equality is the test and the only
one, ADR 0725's rule for a whole list: the worker is the untrusted side. A fingerprint chooses the
candidates — the length and, past 2 KiB, only 2 KiB at either end, so a scanned page's samples are not
hashed whole on every turn — and every byte is compared.

**It holds nothing it shares**: an entry is a `Weak`, so it finds an object only while a list the host
holds (the frame on hand and the pages left, inside the memo's charge) or a device cache keeps it, and
every frame's close drops the entries nothing holds, with their bytes. What it adds is the bytes of
outlines and kinds that are alive anyway. **A list finds only what earlier lists kept**: what one
decode reads joins the store when the list is whole, so a decode still mirrors its own message — two
equal outlines the worker sent as two entries stay two `Arc`s.

**Why not the reference ADR 4272 named** — the worker sending "the object you already hold" instead of
its bytes. It would save the crossing and decode of shared objects as well, but those are 0.35 to
0.67 ms all told against the draw's 1.4 to 2.4 ms, and it needs the two sides to agree on what the host
holds: a worker-side table kept in step with `HeldLists`' memo charge, the device's evictions and a
cancel that kills the worker between the two. Finding by bytes needs no agreement, no protocol change
and no new question the worker could ask, so ADR 4272's trap (a question outside an exchange the host
waits on) cannot arise. The reference remains the cut for the crossing if a later profile finds it
worth its synchronisation.

## After the cut

The figure the cut is about is deterministic, and it moved as intended. `turn_outlines_held` of the
quickest turn, in process → confined, every run identical but where the quickest turn fell on another
page: 2008 83 of 87 → 83 of 87; EC3 64 of 140 → 69 of 122; BPC 81 of 85 → 82 of 84; WTPDF 41 of 110 →
43 to 47 of 51 to 110. Before the cut the confined arm's count is 0 by construction (a stateless decode
makes every `Arc` new); `protocol::tests::frames::a_new_page_finds_the_outlines_and_samples_it_shares_with_the_page_on_hand`
failed on main and passes.

**The A/B**: the tree before the cut against after, each run the instrument's `--runs 1` over the four
documents, the two trees alternated and the first alternated by run, six runs, under one `--clock`
hold of the heavy-walk lock (15:52 to 15:54). The before tree's host refuses the after tree's worker
by its build stamp, so the before arm ran its own worker, named by `PDF_VIEW_WORKER`. The one-minute
load at each tree's start, run by run: 12.6 and 12.1, 12.3 and 11.8, 11.3 and 11.4, 12.0 and 12.7,
13.4 and 14.2, 13.7 and 13.7. Medians, in process → confined, the boundary (ms):

| document | `turn_ms` before the cut | after the cut | band | `turn_draw_ms` before | after |
|---|---|---|---|---|---|
| BPC | 9.56 → 10.84, +1.28 | 9.92 → **11.17**, +1.25 | 8.22 .. 12.9, **in** | +0.41 | −0.34 |
| WTPDF | 11.96 → 14.56, +2.60 | 11.43 → **12.46**, +1.03 | 9.86 .. 16.3, **in** | +1.92 | −0.33 |
| EC3 | 12.65 → 15.93, +3.28 | 12.73 → **13.85**, +1.12 | 10.2 .. 17.2, **in** | +2.15 | −0.65 |
| PDF32000_2008 | 10.80 → 12.85, +2.05 | 10.34 → 11.11, +0.77 | none | +1.15 | −0.63 |

Every reading, run by run:

- `turn_ms`, BPC: before in-process 9.87, 9.60, 9.03, 9.53, 10.15, 9.44; before confined 10.92, 10.76, 10.56, 12.14, 11.63, 10.23; after in-process 9.80, 9.79, 13.40, 9.97, 9.90, 9.94; after confined 10.08, 11.20, 15.48, 11.15, 11.42, 10.49
- `turn_ms`, WTPDF: before in-process 12.08, 11.79, 11.47, 13.33, 11.96, 11.96; before confined 15.97, 14.65, 14.46, 14.30, 16.26, 14.12; after in-process 11.72, 10.81, 16.10, 12.43, 11.14, 11.13; after confined 12.23, 11.79, 15.55, 12.72, 12.69, 11.73
- `turn_ms`, EC3: before in-process 11.99, 12.75, 12.31, 12.81, 14.19, 12.55; before confined 16.09, 15.48, 15.77, 16.66, 16.93, 14.89; after in-process 12.96, 12.24, 12.62, 12.85, 13.11, 12.61; after confined 15.05, 14.09, 14.43, 13.21, 13.61, 13.28
- `turn_ms`, 2008: before in-process 11.10, 9.66, 11.73, 13.84, 10.51, 9.28; before confined 13.08, 12.19, 18.49, 13.32, 12.61, 12.55; after in-process 10.68, 10.83, 10.00, 9.73, 9.39, 11.52; after confined 10.42, 10.48, 17.95, 11.75, 10.31, 11.73
- `turn_draw_ms`, BPC: before in-process 8.30, 8.46, 7.92, 7.87, 9.01, 8.30; before confined 8.44, 8.75, 8.66, 9.01, 9.50, 8.12; after in-process 8.60, 7.79, 11.03, 8.48, 8.18, 8.47; after confined 7.88, 8.90, 11.33, 7.96, 8.29, 7.93
- `turn_draw_ms`, WTPDF: before in-process 9.50, 9.39, 9.15, 10.12, 9.54, 9.68; before confined 11.99, 11.53, 11.29, 11.35, 13.21, 11.17; after in-process 9.27, 8.48, 12.41, 10.12, 8.89, 8.65; after confined 9.29, 8.39, 12.47, 8.66, 8.65, 8.83
- `turn_draw_ms`, EC3: before in-process 9.08, 9.59, 9.31, 9.88, 11.18, 9.26; before confined 11.57, 11.54, 11.78, 11.62, 12.78, 11.09; after in-process 10.06, 9.31, 9.69, 9.79, 9.93, 9.43; after confined 9.98, 8.95, 8.85, 9.23, 9.73, 8.94
- `turn_draw_ms`, 2008: before in-process 8.66, 7.47, 8.99, 10.41, 8.45, 7.22; before confined 9.22, 9.39, 13.29, 9.63, 9.94, 9.77; after in-process 8.66, 8.52, 7.96, 7.64, 7.39, 9.06; after confined 7.52, 7.57, 12.79, 7.65, 7.42, 8.40

**The draw's boundary is gone**: the confined arm's device now draws a forward turn's page 0.3 to
0.65 ms *quicker* than the in-process window's (the in-process arm draws from lists whose outlines
the window's font caches may hold beyond the page before, and pins more). What is left of the
boundary, +0.77 to +1.25 ms, is the command's crossing with the worker's interpretation (+0.3 to
+1.0 ms over the window's) and the frame's crossing and decode (0.34 to 0.65 ms). `turn_ms` is
inside its band on all three banded documents, and so are `turn_back_ms` (BPC 5.55, WTPDF 4.64,
EC3 8.83) and `turn_ahead_ms` (8.49, 10.98, 10.34).

An earlier pair of sittings, at one-minute loads of 12 to 148 and 30 to 86 while three other rounds
built and a GPU suite queued 30 tickets, could not be read: the two trees' in-process arms — the same
code — differed by up to 5.6 ms in median there.

**The open is not cleared.** The same sitting read the after tree's confined `cold_open_ms` above the
before tree's on every document — medians 2.58 → 3.38 (BPC), 5.16 → 6.21 (WTPDF), 16.94 → 21.63
(EC3), 45.26 → 53.01 ms (2008), the in-process arms equal within 0.3 ms — which puts EC3 (12.6 ..
19.9) and WTPDF (3.51 .. 5.49) out of band where the before tree is in. Every EC3 reading: before
20.92, 17.42, 16.31, 16.43, 17.16, 16.72; after 20.71, 23.19, 27.69, 21.16, 22.10, 20.44. This change
has no path to the open — the open's answer carries no display list, and the worker's code is the
same — but the two arms also differed in how their host found its worker: the before arm named it
by `PDF_VIEW_WORKER`, the after arm found it beside itself. Four runs of the after tree's own
binaries, the worker named against found beside, alternated, at a load rising from 14.5 to 51
(16:58 to 16:59), read EC3 23.20 against 37.03 and 2008 50.67 against 63.50 ms — the lookup's
direction, but with the in-process arms 8.5 ms apart too, so it clears nothing. The quiet sitting's
open on the three documents ADR 4272 left (after tree, `--runs 6`, load 12.7 to 14.2): BPC
1.99 → 2.63, `bug1815476.pdf` 2.16 → 2.51, `opt_demo.pdf` 0.95 → 1.45 ms, the boundary +0.35 to
+0.64, each confined median out of its band (1.48 .. 2.40, 1.39 .. 2.19, 0.61 .. 1.00) where each
in-process one is in.

## What is left

1. **The open's difference between the trees**, read again with both arms naming their worker by
   `PDF_VIEW_WORKER` on a quiet machine. It is a regression until that A/B clears it.
2. **The open's own boundary**, +0.35 to +0.64 ms on BPC, `bug1815476.pdf` and `opt_demo.pdf`, the
   one family of figures still out of band with its in-process arm in: what the open's two
   exchanges (`Restrict`, `Open`) and the descriptor's crossing cost is to be profiled as the turn
   was here.
3. The forward turn's remaining +0.77 to +1.25 ms is inside its bands; the reference to a held
   object ADR 4272 named stays the cut for its 0.34 to 0.65 ms of crossing and decode if a band
   later asks for it.
