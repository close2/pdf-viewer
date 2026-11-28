# 2307 — A security audit of the untrusted-input boundaries

Round 2307, read-only, on main at `71bc0ea6d`. It audits `CLAUDE.md` principle 3 route by route: no
untrusted input reaches unsafe code, the renderer is confined and is *given* things only by the
broker, explicit budgets guard against bombs, cycles and pathological content, and every parser is
fuzzed. The findings, in 2038's schema with a severity, a failing test and a fix group added, are in
[`2307-security-audit/findings.json`](2307-security-audit/findings.json). Nothing was fixed, and no
`cargo` command ran.

## Method

- **The adversary changes with the boundary.** Inside a confined worker it is the document. On the
  host's side of every pipe it is a subverted worker. For the IPP and form submissions it is the
  network peer. Each decoder was read for four things: lengths and counts used before they are
  checked, allocation before validation, recursion without a bound, and work in proportion to
  something nobody checked.
- **Evidence is by reading.** A finding names the lines and the failing test a fix round writes
  first. Where a finding rests on reading alone and could be wrong (S04, S06, S07's redirect
  behaviour, S17), its `source` or `remaining` field says so.
- **Three censuses went to Sonnet subagents**, and their tables are kept beside this round's notes
  rather than in the tree: the fuzz targets against the public decoders, the third-party `unsafe`
  that receives untrusted bytes, and the budget inventory. Each flag they raised was re-read here
  before it became a finding. Two of their flags were not taken: the absence of a cycle check for
  forms is ADR 0793's decision, and Type 3 re-entry is already refused.

## Routes read, and what each holds

| route | verdict |
|---|---|
| `confined-transport` frame, host, greeting, ceiling, ring, stream | The ring (sealed memfd, slot rule) and the stream (`read_frame_within` against a credit budget, ADR 3902's clock) hold. The frame layer allocates a claimed length of up to 2 GiB before reading (**S02**), and the host answers resource requests without a count (**S03**). |
| `viewer-confined` protocol: `wire.rs`, `display_list.rs`, `payload.rs` | Careful. `Reader::list` refuses a count past the bytes left and reserves at most `RESERVE`. Nesting is bounded by `MAX_GROUP_DEPTH`. Images are checked by `is_consistent`. The luminance grid uses `checked_pow` and push-as-you-read. That drawing a list has no cost bound is ADR 0650's recorded decision (`quorra-confined.rs:78-80`), so it is not refiled here. |
| `pdf-media-worker` wire and client | Counts are bounded by `MAX_ACCESS_UNITS`/`MAX_UNITS_PER_RUN`, sizes by `MAX_*_UNIT_BYTES` with `checked_add` against the file, and pictures by `MAX_PICTURE_PIXELS`. The deadline is file-controlled (**S16**). Seven decoders have no fuzz target (**S12**). |
| `pdf-script-worker` wire, form wire, client | Every list and text is bounded before it is reserved (`MAX_NODES`, `MAX_PATH_STEPS`, `MAX_VALUE_BYTES`, `MAX_SENTENCE_BYTES`). |
| `pdf-sandbox` parent-side protocol | The payload is bounded by `bounds.response` before `vec!`. Derived sizes are recomputed. No fuzz target (**S12**). |
| `quorra-sound` wire | Bounded (`MAX_SAMPLES`, `MAX_TEXT`, chunked reads). No fuzz target (**S12**). |
| `pdf-font` provider (the broker's font port) | No path crosses in either direction. No fuzz target, and no memo or count on the host's side (**S03**, **S12**). |
| `pdf-transform` broker (`confined.rs` fences) | Every read, document, descriptor and tool is fenced to what the command line names. A tool request must equal the declaration field for field. The beside-the-document read follows symbolic links (**S14**). |
| `pdf-sandbox` lockdown | On Linux, a failed seccomp install is an error the worker must stop on. Landlock is best-effort and reported. Off Linux the shortfall is said (`Confinement::shortfall`). |
| `viewer-host::submit` (forms, trusted lists) | `check_url` runs before the agent exists. The agent has `max_redirects(0)`, its own `ring` provider, a global timeout and `RESPONSE_LIMIT`, as A130 and ADR 1327 require. |
| `viewer-host::print_submission` (IPP, new in round 2302) | No document chooses the printer or the job. The URI comes from the host, and `PrintGrant` comes only from `Event::Printing`. The `ipp` client does not carry `submit`'s checks: it follows redirects, and an `https` hop panics (**S07**). Its reply is unbounded (**S08**). It truncates lengths with `as u16` (**S09**). Nothing calls it outside its tests yet. |
| `unsafe` and `forbid` | Every library root that touches PDF bytes forbids. The five lifting crates match the sweep's list and A979's resolution, with `inherited-descriptors` taking the helpers' close. Three binary roots forbid nothing (**S11**). Third-party `unsafe` that receives document bytes without written accounting: zlib-rs and zune-jpeg (**S10**). |
| New dependencies (round 2302) | `ipp` writes no `unsafe` and links no C. It sees the spool as an opaque payload and parses the printer's reply in safe Rust over `bytes`/`http`. `enum-as-inner` and `enum-primitive-derive` are proc-macros, compile-time only. The `_unchecked` accessors `enum-as-inner` emits are never called. `doc/stack.md:29` records all three accurately. |
| Which process holds the document | Only `quorra-confined`. `quorra`, `quorra-qt`, `quorra-gtk` and the C ABI parse in process (**S01**). |

## Budgets

The inventory is: `Limits` (stream 1 GiB, depth 256, arrays 2^20, dictionaries 2^16, strings 2^26),
xref sections 1 024 and entries 2^23, reference depth 64, page tree depth 1 024 with 2^20 nodes,
outlines 32 deep with 2^16 items, form depth 64, soft-mask depth 4, state depth 256, 2^16 operands,
the display-list budget of 2 GiB charged every 64 operators, image samples 2^28, the confined
decoder's pixels 2^28 and samples 2^26 under `RLIMIT_AS` of 1, 4, 0.096 and 0.25 GiB by profile,
CFF's million charstring operations, XFA's 256 deep, 2^20 elements and 32 MiB, XMP's 8 MiB,
scripts' 100 ms, 40 M steps, 512 recursion and 16 MiB, and media's run, movie, unit and picture
bounds.

Four of them do not hold:

- form invocation is bounded by depth alone (**S04**, the most serious finding here);
- the filter chain is charged per stage (**S05**);
- a failed object stream is decoded again on every lookup (**S06**);
- variable text's font decode ignores the document's limits (**S15**).

Two more count the wrong quantity: the image bound counts pixels rather than bytes (**S17**), and
the video deadline is the file's own (**S16**).

## Routes not read

- The per-filter internals beyond their budget checks.
- `pdf-signature`/`pdf-pki` DER and CMS. These are fuzzed by eleven targets.
- XFA and FormCalc, where round 2304 is working.
- `geospatial/`, where round 2305 is working.
- `redact/`, where round 2306 is working.
- `viewer-ffi`'s 771 `unsafe` lines (a C ABI, on the allowlist, which receives no PDF bytes from C).
- `pdf-vfs-ffi`.
- The device backends' refusal paths for a worker-supplied list.
- The script engine's own limits inside Boa.

## Suggested fix groups, in order

1. **G2-content-budgets**: S04, then S16. A small document holding a thread forever is the cheapest
   denial there is.
2. **G1-transport**: S02 and S03, in one round with one test file of fake workers.
3. **G3-syntax-budgets**: S05, S06, S15 and S17.
4. **G4-network**: S07, S08, S09 and S14. Put IPP behind `submit`'s agent before the print panel
   wires it.
5. **G6-unsafe-and-fuzz**: S11, S12 and S13.
6. **G5-decision**: S01 and S10. These are owner questions with a measurement each, not fix
   rounds, asked as `doc/questions/Q1128` (S01) and `doc/questions/Q1129` (S10).
