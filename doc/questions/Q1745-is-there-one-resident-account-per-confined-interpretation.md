# Q1745 — Is there one resident account per confined interpretation?

Source: review 2498, entry `2498-R13`; open questions Q1715 and Q1719; CLAUDE.md principle 3;
ADRs 1810, 2532 and 2546.
Status: **open**. It is answered when
`A1745-is-there-one-resident-account-per-confined-interpretation.md` exists beside this file.

## Why it needs the owner

`MAX_LIST_BYTES` is 2 GiB because two gibibytes "leaves the other half for what is alive beside the
list at its largest" of the confined worker's 4 GiB (ADR 1810). The hostile-input audits show that
other half is claimed, uncharged, by at least five residents that can each reach a gigabyte:

- distinct image rasters (Q1715);
- a raster's transient second copy;
- font outlines and tables (Q1719);
- graphics states and Indexed tables cloned per `q`;
- a decode chain's transient.

The two open questions each recommend a bound derived from the worker. Q1715 charges rasters into
`MAX_LIST_BYTES`. Q1719 raises FONT_BUDGET to a figure derived from the worker. Answered one at a
time, they divide the same 4 GiB twice, and a page can fill both. Both questions undo written
decisions, so the joint answer is the owner's.

## Options

1. **One account.** `pdf-model` keeps one resident account per confined interpretation. Its total
   is the worker's ceiling less a stated headroom. It has lines for the list, distinct rasters (once
   each, by `Arc` identity), fonts' resident bytes, colour tables and the state stacks. Past the
   total, the page is refused by name. `pdf-font` and `pdf-colour` report their sizes and never hold
   the account. Q1715 and Q1719 are answered as lines of it.
2. **Separate bounds that sum to the worker.** Each bound has its own figure (for example list
   2 GiB, rasters 1 GiB, fonts 512 MiB), and the sum is argued once. A page heavy in one kind is
   refused while the others sit empty.
3. **Answer Q1715 and Q1719 separately**, as each recommends, and accept that the worker may still
   be killed by the address-space limit, rather than refused by name, when both fill.

## Recommendation

Option 1. The worker's ceiling is one number, so one account derived from it is the clear
construction, and a refusal stays one report. ADRs 2532 and 2546 already put presses and meshes
into the list's bound, which is option 1 in part.

Meanwhile the tree keeps today's behaviour. Q1715 and Q1719 stay open, and so does `2498-R13`.
