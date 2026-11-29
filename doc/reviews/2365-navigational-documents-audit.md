# 2365 — The navigational documents, audited against the tree

A read-only review of main at `e686f9c17`, worked in the worktree `pdf-viewer-audit5`. Nothing was
built and no gate ran. The question was whether the documents a new reader is sent to first —
`CLAUDE.md`, `doc/PLAN.md`, `doc/crate-map.md`, `doc/state-of-play.md`, `doc/HANDOVER.md`,
`doc/environment.md`, `doc/stack.md`, `doc/scope-ratifications.md` and the reading lists
`tools/round.sh` prints — describe the tree and the machine as they are, and which statement in
them would send a round the wrong way.

The findings are in `2365-navigational-documents-audit/findings.json`: 10 findings, 2 high,
2 medium and 6 low. Reviews 2307 to 2346 were checked for overlap; 2312-A03, A06, A10 and A13
(the pdf-model row's omissions, two false dependency claims, the retired-sentence gate, row length)
are not filed again.

## What was checked, and how

| question | method | result |
|---|---|---|
| every member has a row | first-column names against every `Cargo.toml` under the three globs | 53 of 55; `pdf-media-worker` and `quorra-sound` have none (B04) |
| rows match manifests and crate comments | internal dependencies tabulated per member; dependency and "only" sentences in each row checked | B05, B06 |
| layer violations the map denies | normal edges against PLAN.md §3's crate graph and the `pdf-*` / `viewer-*` / `raster/*` / `tools/*` order | none beyond 2312-A01's `pdf-transform` → `viewer-core`; the three rasterisers hold §3's rule |
| state-of-play describes today | 30 code-checkable claims from 21 sections (flags and defaults, key bindings, types, tests, constants) | 30 true; the opening paragraph's owner direction is stale (B01) |
| "what is", not history | regex census, hand-classified, of the four documents and two secondaries | five firm history sentences (B09); environment.md's dated incidents are trap-style and allowed |
| counts that a command should print | the same census | B08; HANDOVER and state-of-play carry none |
| dead links and paths | about 2 300 links, paths, ADR and Q/A references in twelve files | one dead path, `doc/md/rfc/rfc5639.txt` (B07); every ADR and Q/A reference resolves |
| CLAUDE.md's machine against the machine | cgroup files, `/proc/swaps`, quotas, `lsblk`, `lspci`, the user's Cargo configuration, `with-gpu-lock` | quotas, disks, CPUs, linker, `sccache`, ICD files and the lock path hold; memory and swap do not (B02), the lock is a queue (B10) |

## Findings

- **B01 (high).** `doc/state-of-play.md:14` tells a reader the owner's *current* target is the
  2026-10-14 "code improvements/refactoring ... until I say otherwise". A681 (2026-10-27) replaced
  it with ledger, XFA, PDF/A and robustness slots. The paragraph is also history in a "what is"
  document, by its own words not a capability.
- **B02 (high).** `CLAUDE.md:60-62`: "`MemoryHigh=66G`" and "**no swap** — a walk past the cap is
  killed, not slowed". The slice has no memory.high, a 70 GiB max, 16 GiB of swap allowed and a
  32 GiB zram device active; its Delegate is no (user@1001.service carries the delegation). Owner's
  file, so Q1296.
- **B03 (medium).** PLAN.md §7 points at environment.md for the machine and counts packages with
  `pacman -Q`; environment.md's machine section is the notebook's — Arch, Radeon 890M, user `AI`,
  "Hand a run on the real GPU to the user". Only CLAUDE.md carries the override.
- **B04 (medium).** No crate-map row for `pdf-media-worker` or `quorra-sound`, both confined
  parsers or players of untrusted media, and no gate runs the comparison the map's preamble says is
  one command.
- **B05 (low).** "`xmp.rs` ... the one module in the tree that parses XML" — five modules tokenize
  XML with `xmlparser`.
- **B06 (low).** `pdf-script-worker`'s dependency list omits `inherited-descriptors`;
  `confined-transport` "no vocabulary" beside its `pdf-sandbox` edge; `pdf-render`'s crate comment
  omits `render-raster` among its backends.
- **B07 (low).** `doc/stack.md:136` cites `doc/md/rfc/rfc5639.txt`, which is not held;
  `rfc8032.txt`, cited from `ed448/vectors.rs`, is absent too.
- **B08 (low).** Counts in prose: the MP4 subset's "about 900 lines" (1468 today), per-version
  `unsafe` counts, "**Six** device decisions", an 11 ms figure with no ADR, and conformance's
  "146 times over 36 distinct clause numbers, and until this".
- **B09 (low).** Five before/after sentences in PLAN, state-of-play and stack ("now", "no longer",
  "Moved out of", "were built").
- **B10 (low).** CLAUDE.md calls the device lock an exclusive `flock`; `with-gpu-lock` has served
  waiters from a ticket queue since 2026-11-18, and a bare `flock` jumps it.

## Fix groups, in order

1. **The machine (B02, B03, B10)** — the owner's edit to CLAUDE.md, then environment.md's machine
   section rewritten for the VM and PLAN.md §7's package command. First, because these sentences
   decide how a round sizes a walk and whether it uses the device.
2. **Navigational documents (B01, B08, B09)** — one documentation round with the two sweeps the
   findings name.
3. **Crate map (B04, B05, B06)** — two rows, three sentences, and the population test.
4. **Held documents (B07)** — fetch two free RFCs and a test that every `doc/md/` path cited exists.

## What was not read

`doc/scope-ratifications.md` and `doc/stack.md` were read for links and counts, not clause by
clause; state-of-play's sections at lines 30, 80, 165 and 1477 contributed no spot-checked claim;
`doc/todo/` beyond 02 and 65's pointer, and `raster/`'s own documents, were not audited.
