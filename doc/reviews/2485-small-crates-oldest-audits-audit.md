# 2485 — The small crates with the oldest audits, audited

This is a read-only audit of main at `c24e19005`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`, and read round 2465's uncommitted branch only for `give_back`.

The subject is five small crates whose last audit is the oldest in the tree: `pdf-ccitt`,
`inherited-descriptors`, `viewer-display-link`, `corpus-classes` and `pdf-spec`. The questions
were these:

- In `pdf-ccitt`, is each of Table 11's parameters read against §7.4.6 and T.4/T.6? Are the counts
  bounded before allocation? Is damage handled as the clause says, and reported?
- In `inherited-descriptors`, does every `unsafe` state its invariant? Is any descriptor leaked or
  closed twice, `give_back` included? Are the callers the ones `tests/callers.rs` names?
- In `viewer-display-link`, is the Objective-C `unsafe` justified, and are its threads ended?
- Are `corpus-classes` and `pdf-spec` still used, with one responsibility each? Is their data free
  of parsing at startup?

The findings are in `2485-small-crates-oldest-audits-audit/findings.json`: `2485-O01` to `O09`,
1 medium and 8 low.

## What was read

- **`pdf-ccitt`, whole**: `lib.rs` (1-540), `bits.rs` (1-199), `codes.rs` (1-330, its tests by
  name), and `tests/coding.rs` by test name and 416-450. Table 3b and Table 4 were checked code by
  code against T.4. Tables 2 and 3a were checked only through the crate's prefix-free and
  round-trip tests, not digit by digit.
- **The caller, `pdf-ccitt`**: `pdf-sandbox`'s `decode.rs` 560-680 (`ccitt`, `CcittRows`) and
  `pdf-model`'s `image/ccitt.rs` 1-62 and 166-260 (parameter resolution).
- **The clause**: ISO 32000-2 §7.4.6 and Table 11, read in `doc/md/`.
- **`inherited-descriptors`, whole**: `lib.rs`, `shared_mapping.rs`, `Cargo.toml`, and
  `tests/callers.rs`'s assertions. Also `confined-transport`'s `ring.rs` 325-365 (the worker's
  map) and the lines around its `memfd_create` (270-283). On round 2465's branch: the
  `give_back` diff and `pdf-sandbox`'s `worker.rs` 60-80 and 235-250.
- **`viewer-display-link`, whole**: `lib.rs`, `macos.rs` and `Cargo.toml`. Also ADR 2857 lines
  34-40, and `viewer-qt`'s `tests/unsafe_position.rs` 160-215.
- **`corpus-classes`, whole**: `lib.rs`, `Cargo.toml` and its users' manifests. Also
  `pdf-syntax`'s `error.rs` 55-95.
- **`pdf-spec`**: `lib.rs` and `Cargo.toml` whole, `model.rs` by item, `build.rs` by function, and
  `tests/arlington.rs` 261. Also every consumer that `grep` finds, and `pdf-archive`'s
  `table/file_structure.rs` 80-95.

Not read: `pdf-spec`'s `build.rs` bodies and `model.rs` bodies line by line, `pdf-ccitt`'s fuzz
target, the seven helpers' `main`s (`tests/callers.rs` holds their position), and `viewer-ui`'s
`cadence.rs` use of the link beyond its two references.

Earlier findings were not filed again: 2038-G091/T06/T152 (fixed), 2312-A06, 2315-E16, 2307-S11,
2317-C01, 2365-B04/B06, 2387-Y07 and 2474-G04.

## What holds

- **`pdf-ccitt` reads Table 11 right.**
  - `/K` is read by its sign, and only by its sign.
  - `/EndOfLine` patterns are always accepted. With `/EndOfLine` false, `/DamagedRowsBeforeError`
    is inert, and it is also inert for Group 4.
  - `/EncodedByteAlign` aligns before each line's end-of-line codes. That serves both places a
    producer puts the fill.
  - `/Columns` defaults to 1728. The caller admits the next multiple of 8 and nothing wider.
  - `/Rows` is overridden by `/EndOfBlock`, through `ccitt_rows`. EOFB is two end-of-line codes and
    RTC is six, each with its tag bit in mixed coding.
  - `/BlackIs1` is one exclusive-or, in the caller, where the sample is.
- **Concealment follows the clause sentence by sentence.** A damaged row's end is the next
  end-of-line code. The row is filled from the previous row, or with white after a damaged row or
  before the first row. The concealed count travels to the shortfall sentence that is drawn beside
  the image. Every other damage ends the decode with the rows before it delivered.
- **Allocation is bounded.** `pdf-sandbox` refuses `columns × max(height, rows)` past
  `MAX_PIXELS` before packing. The crate's own line vectors grow by at most one element per
  codeword read. The crate forbids `unsafe`.
- **Trailing zero bytes are damage by an argued choice.** `bits.rs`'s `exhausted` and ADR 1349
  read §7.4.6's EOD sentence that way, so they are not a finding.
- **`inherited-descriptors` on main.** Each `unsafe` states an invariant. `close_range` runs before
  anything owns a descriptor, and `tests/callers.rs` pins the seven helpers and the one mapper.
  The ring's worker deliberately keeps its descriptor (`Writer::map`'s doc). The host maps only the
  size it sealed with `F_SEAL_SHRINK|GROW|SEAL`. On the 2465 branch, `give_back` takes ownership
  by value, so it cannot close a descriptor twice.
- **`viewer-display-link` starts no thread.** `Link` holds an `Rc`, so it is neither `Send` nor
  `Sync`. Drop invalidates the link, which releases the target and the shared state, and there is
  no retain cycle. The crate is the fifth name on the allowlist that may lift the `unsafe`
  denial, and it reads no PDF bytes.
- **`corpus-classes` is used by two sweeps only.** It is a dev-dependency of `pdf-vfs` and
  `viewer-confined`, so it is on no launch path.
- **`pdf-spec`'s tables are `static`.** It has no runtime dependency.

## Findings

| id | sev | where | what |
|---|---|---|---|
| O01 | low | `pdf-ccitt/src/lib.rs:512` | Vertical mode accepts a1 == a0 for a real a0 (T.4 4.2.1.3.1). This emits duplicate changing elements and reports no damage. |
| O02 | low | `corpus-classes/src/lib.rs:239` | Classes are chosen by the substring "encrypt", so §7.6.5 `RecipientRequired` is classed "encryption unimplemented". |
| O03 | low | `corpus-classes/src/lib.rs:226-231, 332-336` | An unreadable file gets no class. A poisoned mutex silently empties a root. |
| O04 | low | `viewer-display-link/src/macos.rs:40, 47, 68` | Three `unsafe` attributes in `define_class!` have no SAFETY comment. |
| O05 | low | `viewer-display-link/src/macos.rs:116` | "a minimum of 60 lets it settle there" sits over `minimum: 80.0`. ADR 2857 says "would". |
| O06 | medium | `pdf-spec` (manifest, lib.rs:1, crate-map:31) | "Object model validation" has no validating consumer. Only a dev-dependency example reads it. |
| O07 | low | `pdf-spec/src/lib.rs:25-27` | Counts are written down. The tree says both 3973 and 3983 key rows. |
| O08 | low | 2465 branch, `pdf-sandbox/src/worker.rs:247` | A failing `give_back` drops the remaining strays through `OwnedFd::drop`. The crate header still names two items. |
| O09 | low | `inherited-descriptors/src/shared_mapping.rs:80-83` | The copy's argument is byte validity. The hazard is a data race, and that is the part not argued. |

## Fix groups, in order

1. **G1 ccitt-two-dimensional-bound** (O01). Require `a1 > at` once `a0` is real. Add one test in
   `tests/coding.rs`.
2. **G5 give-back-at-merge** (O08). Fix this with round 2465's merge, before its branch lands.
3. **G4 pdf-spec-statement** (O06, O07). Restate the responsibility, or build the resolver, and
   replace the counts with the command that counts them.
4. **G2 corpus-classes-typed-classes** (O02, O03). Match `SyntaxError`'s variants. Give an
   unreadable file the class Unopenable, and say so when the mutex is poisoned.
5. **G3 display-link-comments** (O04, O05). Add the three SAFETY comments and correct the sentence.
6. **G6 ring-copy-argument** (O09). Write a new ADR beside 3515, then change the comment or the
   copy.
