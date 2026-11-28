# 2312 — An architecture and teaching audit against principle 4

Round 2312, read-only, on main at `89f3cf96b`. It audits `CLAUDE.md` principle 4 and "On the
tension between 2 and 4": legible layers with no upward edge, one stated responsibility per crate,
names that say what a thing is, comments that say why and carry no history (ADR 1023), and every
optimisation carrying its number. The findings, in 2038's schema with a severity, a failing test and
a fix group added (as 2307's), are in
[`2312-architecture-audit/findings.json`](2312-architecture-audit/findings.json): 14 findings, 6
medium and 8 low. Nothing was fixed, and no `cargo` command ran.

## Method

- **Every manifest was read, not `cargo metadata`.** A Sonnet subagent parsed the 55 members'
  `Cargo.toml` files (path and `workspace = true` entries, target-gated tables included) into an
  edge list, checked it for cycles, and checked each dependency sentence of `doc/crate-map.md` and
  `doc/PLAN.md` §3 against it.
- **Four more censuses went to Sonnet subagents** — file and function sizes against `doc/todo/74`,
  performance-motivated sites against their comments, public modules against their outside
  callers, and every name the six teaching walks cite. Their tables are kept beside this round's
  notes, not in the tree. Each flag became a finding only after it was re-read here, and the
  optimisation census was mostly wrong when read (A14).
- `tools/god-census.py` was run (Python, no build) for the impl-block table todo/74 orders by.

## What holds

| question | verdict |
|---|---|
| cycles | None among normal and build edges, none with dev edges included (236 edges). |
| PLAN.md §3: the rasterisers depend on `pdf-render` alone, `render-raster` also on `raster-gpu` and `raster-scene` | Holds for normal edges. Dev edges reach `pdf-model` and `pdf-syntax` for tests, which the sentence does not speak to. |
| `pdf-signature` "over `pdf-syntax` and never `pdf-model`" | Holds; `pdf-model` depends on it for `/DocMDP` and usage rights (ADR 1020), and the manifest says so. |
| `viewer-core` names no toolkit | Holds; it has no external normal dependency at all. |
| no `render-*` normal edge to the parsers; no shipped crate's normal edge to `tools/*` | Holds. |
| `forbid`/`deny(unsafe_code)` on every library root | Holds (`tools/hayro-compare`'s binaries are 2307-S11's). |
| comments that say *what* | None found: a search for comments opening on an imperative verb ("// Get", "// Loop", "// Increment" …) found 9 lines, each a *why*. |
| teaching walks name things that exist | 1 225 names checked across six walks; one stale (A07). |
| optimisations carry a figure | Held in every site read but two (A14). |

## Findings

| id | sev | one line |
|---|---|---|
| A01 | medium | `pdf-transform` depends on `viewer-core` for `Secret`; the password type lives in the application, above the crate that consumes the password. |
| A02 | medium | `pdf-transform` is two crates: `archive/` (the PDF/A converter) is 73% of its lines. |
| A03 | medium | `pdf-model`'s row names neither `xfa/` (13 078 lines) nor `media/` (9 310) nor `submission`. |
| A07 | medium | The signature walk teaches a `/SigFlags` gate the code says it does not have, through a function that no longer exists. |
| A08 | medium | todo/74's "Next" points at a built item; the census's six largest impl blocks and 94 long functions are unnamed. |
| A10 | medium | ADR 1023's retired-sentence class ("used to", "an earlier version of this") has no gate over source; ~126 lines. |
| A04 | low | `pdf-render` exports everything twice and 45 root items no other crate names; its row omits half its modules. |
| A05 | low | `pdf-syntax`'s crate comment says "an object graph and nothing more" over 7 165 lines of writers. |
| A06 | low | Two false crate-map claims: `inherited-descriptors`' dependencies, and "the only place a JPX codestream is looked at". |
| A09 | low | 20 structs named `Walk`, and the god census sums them into one type. |
| A11 | low | Eight session ordinals in `Cargo.toml` comments, which the ordinal gates do not read. |
| A12 | low | The examples directories are instrument stores; `raster`, the crate a caller names, has no example. |
| A13 | low | Fourteen crate-map rows exceed 2 000 characters in one cell. |
| A14 | low | Two optimisation sites without their number. |

## A teaching reader at three entry points

- **Open a document.** `pdf_syntax::Document::open` is easy to find and well introduced, by a
  crate comment that then understates the crate (A05).
- **Draw page one.** `quorra.rs`'s `main` is the launch path's optimisations, each explained and
  measured; a student reads it after `doc/teaching/how-a-page-lands-on-the-screen.md`, not first.
  The walk's own running example is the way in, and it is an instrument among 144 (A12).
- **Fill a field.** The form-field walk resolves every name. The drift risk is real but unmeasured
  by any gate: `appearance.rs` has 12 commits and `native_window.rs` 14 since the walk was last
  edited, and the page walk's `content.rs` 30. A07 is what that drift looks like when it lands.

Where a student gets lost is not a single function but the crate map: a row of 7 000 characters
(A13) is where the omissions of A03 and A04 hid.

## Fix groups, in order

1. **G1-teaching** (A07, A12, A13): the signature walk corrected and the teaching gate given a
   bare-identifier check first, because a walk that teaches the opposite of the code is the one
   defect here a student would carry away.
2. **G5-comments** (A11, A10): two gate extensions, the first one line, then the sweep crate by
   crate.
3. **G2-layers** (A01, A06, A02, A03): `Secret` moved, the false sentences corrected, and the two
   ADRs on `archive/` and `xfa/` written before either grows.
4. **G3-size** (A08, A09): todo/74 §17 from the census, which with A02 is one decision about
   `pdf-transform/src/archive/`.
5. **G4-surface** (A04, A05).
6. **G6-optimisations** (A14).

## Not read

The bodies of the 94 long functions and 101 large files; `viewer-qt`, `viewer-gtk`, `kio/` and
`hosts/windows/` beyond their manifests; 414 of the 421 optimisation sites the census flagged; the
ADR behind every manifest comment. Rounds 2298, 2304, 2305 and 2306 were working in
`pdf-archive`, `pdf-font`, `pdf-render`, `pdf-model/src/xfa`, `pdf-model/src/geospatial` and
`pdf-transform/src/redact` while this ran; their files are audited as of `89f3cf96b`.
