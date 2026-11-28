# 2313 — A security audit, second pass: the C ABI, the device's refusals, and the decoders' internals

Round 2313, read-only, on main at `89f3cf96b`. It audits the routes review 2307 listed as not read,
the same way: what binds to what, with a hostile document or a hostile worker as the adversary.
The findings, in 2038's schema with a severity, a failing test and a fix group, are in
[`2313-security-audit-2/findings.json`](2313-security-audit-2/findings.json): 13 findings, none
high, 3 medium, 10 low. Nothing was fixed, and no `cargo` command ran.

## Method

- **Five censuses went to Sonnet subagents**, one per route, each asked for file:line, the exact
  code and a failing test, and to calibrate every clean answer with the line that makes it hold
  (trap 13). Every flag that became a finding was re-read here; the notes stay beside the round.
- **Evidence is by reading.** Where a finding rests on a reading that a run could overturn (S01's
  default wgpu handler, S03 and S05's cost, S06's two-SOF disagreement, S08's hayro behaviour),
  its `source` or `remaining` field says so.

## Routes read, and what each holds

| route | verdict |
|---|---|
| `viewer-ffi` (395 entry points) and `pdf-vfs-ffi` | No `unsafe { }` block: every `unsafe` is an entry point's or one of three helpers' signature, held there by each crate's `tests/unsafe_position.rs`. Every handle goes through `as_ref`/`as_mut` and answers `NullArgument`; all 14 `from_raw_parts` sites check null with a non-zero length; the one count product is `checked_mul` (`page_reads.rs:75`); no string is built with `CString::new`; `pdf-vfs-ffi`'s reads are clamped by `Handle::read`. Interior NUL passes to C (**S10**), six slices span the caller's claimed capacity and three `with_capacity(count)` can abort (**S11**), and two consuming calls leak on an early refusal (**S12**). |
| Device backends and a worker's list | No `unsafe` in `render-raster`, `render-gpu` or `viewer-device` (each forbids; the brief's counts were the `forbid` lines and prose). The resource budget (512 MiB, charged by every upload), the frame budget (lowered to `max_buffer_size`), target size, atlas tiles, ramp stops, outline coordinates, group depth 16 and clip depth 4 096 all refuse before allocation with a typed error. Image and mesh texture dimensions are never compared to the device's limit (**S01**). That drawing a list has no cost bound is ADR 0650's decision, not refiled. |
| Filters: LZW, Flate, ASCII85, ASCIIHex, RunLength, predictors | Hold. `max_stream_len` is checked inside each loop; LZW's table is fixed and its chain walk bounded; inflate grows by `reserve_exact` under its ceiling; predictor rows are `min(row_len, data.len())` with saturating arithmetic. |
| CCITT (`pdf-ccitt`, model and sandbox glue) | Holds: `columns x rows > 2^28` refused before allocation, every row consumes a bit, runs bounded by `room`. |
| JBIG2 and JPX glue | JBIG2 holds (`checked_add` throughout, page bound before decode; hayro-jbig2 itself not read). JPX prices channels, not components (**S08**). |
| DCT glue | `MAX_SAMPLES` on zune's header before decode. The first-scan walk allocates per stuffed byte before it (**S02**); the banded decoders trust the other header walk (**S06**); `cut` decodes past the end of its data (**S07**). |
| Boa in the script worker | Holds as designed. Loop 100 000 per frame, recursion 512 counting native re-entry, stack 10 240, steps and 100 ms checked at each yield of `evaluate_async_with_budget`; `eval` and `Function` pass the same depth check; the engine links only into `pdf-script-worker`, under `RLIMIT_AS` 96 MiB, with the host's 250 ms kill and `MAX_DEATHS` 4. Work inside one native call is the process's to bound (ADRs 1590, 1602), so it is not refiled; one reader lacks the others' cap (**S13**). |
| DER and CMS (`pdf-pki`, `pdf-signature`) | No `unsafe` (the counts were the `forbid` lines), no `unwrap` outside tests. The TLV reader holds: 2 MiB input, 1–4 length octets, sub-slices rather than allocations, depth 16 for nesting and for indefinite lengths. Integers cap at 8 192 bits, RSA exponents at 256, path search at 8/64/256. High tag numbers misframe (**S09**). Unfuzzed but read clean: `timestamp`, `ess`, the document layer's bounded reads. Work is unbounded across calls (**S03**, **S04**, **S05**). |

## Corrections to review 2307's inventory

Its "scripts' … 16 MiB" is `Budget::buffer_bytes`, the `ArrayBuffer` ceiling; the script worker's
memory bound is the 96 MiB address space of `Profile::Script`. The code says so already; only the
record's sentence was short.

## Not taken

- The in-process decoder's abandoned threads (`pdf-sandbox/src/in_process.rs`, `MAX_ABANDONED`):
  the module documents the refusal that follows, with a sentence.
- A panic across `extern "C"`: the workspace builds with panic=abort, so every panic of the
  in-process library aborts the host whatever the ABI does; that is 2307-S01's subject.
- Handle tagging in the C ABI: "freed exactly once" is the stated contract.

## Routes not read

- render-gpu (vello)'s draw path past its target-sized textures and buffers; the video textures.
- The third-party decoders' own loops: hayro-jbig2, hayro-jpeg2000, zune-jpeg, zlib-rs, regress.
- XFA, FormCalc, `geospatial/` and `redact/`, where rounds 2304–2306 are working.

## Suggested fix groups, in order

1. **G7-device-refusal**: S01. A typed refusal before `create_texture`, and a recording handler on
   every device, so that a wide image falls to the CPU lane rather than panicking a headless run.
2. **G8-decoder-internals**: S02, then S06, S07 and S08, one test file of hand-built codestreams.
3. **G9-signature-work**: S03, then S04, S05 and S09; one per-document budget for verifications
   and entries visited.
4. **G10-c-abi**: S10, S11 and S12, with the header's sentences changed in the same round.
5. **G11-script**: S13.

No question for the owner: each finding has a fix that the principles already decide.
