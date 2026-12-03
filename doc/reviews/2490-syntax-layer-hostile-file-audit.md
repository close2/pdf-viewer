# Review 2490 — the syntax layer, audited whole for what a hostile file can make it do

2026-12-03. A read-only audit of `crates/pdf-syntax` on main at `8492b4860`, worked in the
worktree `pdf-viewer-audit`. Nothing was built or run. Each finding is evidence from reading the
code, and each names the failing test or measurement a fix round writes first. Findings:
[`2490-syntax-layer-hostile-file-audit/findings.json`](2490-syntax-layer-hostile-file-audit/findings.json),
`2490-N01` to `N14`: 5 high, 8 medium, 1 low.

## The question

CLAUDE.md principle 3 asks for explicit memory and time budgets against decompression bombs,
xref cycles and pathological content. Principle 2 asks for incremental parsing. This review asks
what a small file controls that no budget bounds. It checks:

- every length, count and offset before use;
- recursion depth on every nested structure;
- cycle detection wherever references are followed;
- one decode budget per document;
- the rebuild's work on a file full of `obj` tokens;
- encryption's derivation;
- laziness at open;
- the immutability of `Document`.

## What was read

**Read here, at the lines each finding cites:**

- `document/objects.rs`: `get`, `resolve`, `load`, and the per-thread loading guard.
- `document/parsing.rs`: the indirect `/Length`.
- `document/decoding.rs`: `chain_over` and `ChainBudget`'s use.
- `filter.rs`: `ChainBudget`, `Pump::new` and `Pumping::of`.
- `document/object_streams.rs`, whole: the pairs, the expansion, and the recovery with its budget.
- `document/repair.rs`: `load_by_header` and the memoised header scan.
- `document.rs`: open, rebuild-and-retry, the caches and the budgets.
- `repair.rs`: the log's cap.
- `xref.rs`: `walk_revisions`, the `/Prev` walk's guards, the cross-reference stream's capacity
  and `/W`, `scan`, and `object_header_offsets`.
- `parser.rs`: `Limits`, the stream extent, and `find_endstream`.
- `crypt/public_key.rs`: `scan` and `byte_strings`.
- `document/encryption.rs`: `direct`, and the embedded-file scan and its trigger.
- `version.rs`: `stated_versions`.
- `serialize/closure.rs`: the `/Size` loop.
- `fuzz/fuzz_targets/document.rs`, and CI's fuzz lines.

**Three Sonnet censuses** went over every file of the crate, and their full lists are this round's
scratch:

- every allocation sized from file bytes;
- every recursion and every reference-following walk;
- every loop over a file-controlled count.

Findings that rest on a census line and were not re-read here say so in their `source`.

**Not read:** `filter.rs`'s decoders past their bounds, the CCITT, LZW and JPEG internals, `date.rs`,
`text_string.rs`, the lexer beyond the string loop, `write.rs`, and most of `serialize.rs` and
`linearize.rs`, where only the censuses' lines were looked at.

## What holds

These bounds were checked and hold:

- **The parser's nesting depth.** `Limits::max_depth` is checked in `Parser::enter`.
- **The `/Prev` chain.** It has a visited set, 1024 sections and an entry budget of 2^23 in-use
  entries.
- **Object streams.** One inside another is refused, and `/N` is capped.
- **Reference chains.** `resolve` caps a reference-to-reference chain at 64.
- **The logs.** The repair log keeps a bounded number of sites per class.
- **The decoders.** The predictor rows are sized by the data, and RunLength, LZW and inflate check
  their bound as they go.
- **The /R 6 hash.** Algorithm 2.B ends by 287 rounds.
- **The tree and linearizer walks.** Each carries a depth cap or a visited set.
- **Immutability.** `Document` changes only its memos and its log, which is what the immutability
  rule permits.
- **2307-S05.** It is half fixed: a chain is now charged as a whole (`ChainBudget`), and the chain's
  length is not capped (N07).
- **Prior findings.** 2471-M01's exponential `direct` is the census's DAG blow-up, and it is not
  re-filed.

## The findings, by what a hostile file buys

**A stack overflow (N01).** A chain of streams whose `/Length` names the next recurses through
`Document::get` once per stream. The loading guard catches cycles and not depth.

**Quadratic time on the launch path:**

- **N02.** The rebuild scan parses every candidate to its end, and on a file of `1 0 obj<<>>stream`
  or `1 0 obj (` that end is the end of the file.
- **N03.** An object stream's pairs are matched to their ends by a linear search each, and pairs at
  one offset parse one member once per pair.
- **N04.** The embedded-file scan parses the object at each of up to 2^23 entries, all of them
  possibly at one offset.

**A budget that does not count what it was built for (N05).** The recovery's 64 MiB budget counts
only the decodes that succeed. The ones that fail, which are the bombs it names, cost it nothing.

**No per-document decode budget (N06).** Q1711 asks for its shape.

**Allocations past the confined worker's address space:**

- **N07.** A link for every stage of an uncapped `/Filter` array.
- **N10.** Reservations kept by `walk_revisions`, and one table clone per revision in
  `stated_versions`.

**Declared counts and copies:**

- **N08.** The `/Size` loop.
- **N09.** Deep-clone amplification wherever resolved values are kept.
- **N12.** Suffix copies retained in an unbudgeted object cache.

**N11.** A `/W` sum that overflows: a panic under overflow checks.

**N13.** The linearizer's per-page re-walk.

**N14.** No fuzz run reaches any of these bounds. The fix is a deterministic hostile-shape suite.

## Fix groups, in order

1. **G1-recursion-and-stack** (N01, N11). Each is small, and each ends a crash class.
2. **G2-linear-scans** (N02, N03, N12). The launch-path quadratics: one pass of `endstream`
   positions, `partition_point`, and stream data as views of the file.
3. **G3-syntax-budgets** (N05, N04, N07, then N06 after A1711).
4. **G4-declared-counts** (N08, N10, N09).
5. **G5-writers** (N13).
6. **G6-instruments** (N14). It grows with each group: every group's first test goes into
   `tests/hostile_shapes.rs`.
