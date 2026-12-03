# Test evidence since the last audits: round 2488

Baseline: `8e95d7424`, branch `round-2488`. This round was read-only: nothing was built and no `cargo`
command ran. The scope is the test code added or changed in `git diff a9e3fe024..HEAD -- 'crates/*/tests/*'
'crates/*/src/**/tests*' ':!*/fixtures/*'`: 122 files, about 15 000 added lines. The questions are
the ones `CLAUDE.md` principles 5 and 1 ask:
- Is each expected value derived from the clause or reference its comment names?
- Does each test fail when the behaviour it guards breaks?
- Does any test pass by skipping?
- Is any test flaky by construction?

Findings are in
[`2488-test-evidence-since-the-last-audits-audit/findings.json`](2488-test-evidence-since-the-last-audits-audit/findings.json),
in the 2038 schema with `severity` and `fix_group`, as 2308, 2311 and 2314 have them. The census
tables are the `census-*.tsv` files beside it.

## Method

1. **Census, by five Sonnet subagents**, over the whole diff, split into five lists:
   - A: pdf-model, pdf-syntax, pdf-font and xfa-form.
   - B: pdf-vfs, pdf-fuse, the two FFI crates, pdf-sandbox and confined-transport.
   - C: pdf-transform.
   - D: pdf-signature, pdf-pki, and the signature and revocation tests of viewer-core and viewer-host.
   - E: the rest of the viewer crates.

   Each wrote one row per new test, or per group of related assertions: source class and flags,
   classed as 2314's classes plus `SKIP-PASS`, `FLAKY` and `CHOICE-UNMARKED`. That is 371 rows in
   all. The subagents recomputed values where it was cheap:
   - The §7.6.4.3.2 Algorithm 2, 4 and 5 keys in `encryption_fixtures.rs` and `fresh_copy_save.rs`.
     They are computed in the test, not copied from qpdf or PDFBox.
   - Type 1 and Type 2 charstring bytes.
   - XFA 3.3 Example 7.14's geometry.
   - TS 119 312 Table 6's 2026 row.
   - RFC 4648 section 10's vectors.
   - Table 106's `TD` leading, and page counts.

   All of these agree.
2. **A grep of the added lines** for skips, clocks, sleeps and the names of other implementations.
   It found 57 lines (`scratch`, not kept). Every site was read at its source.
3. **My reading**, at source:
   - Every row the census flagged `FLAKY`, `CANNOT-FAIL`, `clause-WRONG` or new `SKIP-PASS`.
   - The `OTHER-IMPL` rows, to separate a fixture a tool made from an expected value a tool made.
   - A seeded random tenth of the rest. The ten files `shuf` drew were `the_kio_worker.rs`,
     `quorra-confined/tests.rs`, `window_checks.rs`, `refused_glyphs.rs`, `verbs.rs`,
     `archive/drawn_through_the_intent.rs`, `archive/claimed_edition.rs`, `redact.rs`,
     `revocation_fetch/tests.rs` and `encryption_fixtures.rs`. I read one or more new tests in the
     first five myself. The rest are census rows only.

## Findings

No expected value in the window was taken from another implementation's output. No finding is
high severity.

| id | sev | where | what |
|---|---|---|---|
| X01 | medium | `confined-transport/tests/exchange_gate.rs:22` | Two 200 ms sleeps are the only ordering. A late thread makes the first assertion vacuous and then hangs `join`. A thread woken before the closure's store fails the last assertion. |
| X02 | low | `pdf-vfs/tests/a_replace.rs:104` | Catching a 256 MiB write by polling `/proc/<pid>/fd` and asserting `caught` is a race against the disk. |
| X03 | low | `pdf-model/tests/walks_on_own_threads.rs:104` | The stacking control relies on rayon happening to steal. Nothing forces it. |
| X04 | low | five sites | New skip-reads-as-pass sites: dbus-absent KDirNotify checks, a corpus-absent confined test, launch_path's XFA-read mode, a source walk that drops unreadable directories, and a one-group machine. This is 2311-T06's family. |
| X05 | low | `viewer-qt/src/host/tests.rs:993` | "§14.11.2.1's largest box, 14 400 units" is ISO 32000-1 Annex C, not ISO 32000-2. At `/UserUnit` 10 it is 2000 inches, not 200. |
| X06 | low | `pdf-font/src/upstream_defect/tests.rs:322` | The t08 reproducer passes on any error, so a broken fixture keeps "defect present" green. |
| X07 | low | five tests | Choices pinned unmarked: the black opaque background (Table 338 gives no colour), a 16-name bound, the `~2` suffix, bidi `_`, top-left registration. |
| X08 | low | `pdf-signature/src/verdict/level/tests.rs:1014` | `Answer::Indeterminate` decided by `Certificate` is pinned, and the comment does not derive it. |

## What the census flagged and I did not file

- **The fixtures OpenSSL made** are signatures, certificates and CRLs: `level/tests.rs`,
  `locations/tests.rs`, `fetched_revocation.rs`, `fetched_crl_signer.rs` and `fetch_revocation.rs`.
  Census D marked 13 rows `OTHER-IMPL`, and they are inputs. Each expected value read at source is
  a field the generator was told to write, or a verdict the clause decides from the input. That is
  not principle 5's forbidden move. The one place where the expected value *is* OpenSSL's
  composition is 2468-S10, already filed.
- **`oracle.rs` and `text_extraction.rs`'s ratchet lists** do this by design. The renderers'
  consensus is evidence about our reading, recorded with the clause each disagreement turns on.
  These are list moves, not expected values. The machine-dependence of `READ_AGAINST` is stated
  in the file.
- **`foreign_corpus.rs`'s `checkbox_no_appearance.pdf` entry** is argued from Table 224. poppler is
  the instrument of a foreign-to-foreign walk, as its header says.
- **`hostile_budgets.rs`'s `elapsed < LINEAR`** has a 30 s bound that tells linear from 2^40 under
  load. The comment says what it is not. A regression hangs, and nextest's timeout catches it.
- **The viewer-qt print polls** (10 s and 2 min) are hang guards, not timing claims.
- **`raster_golden.tsv`'s regenerated digest column** and the corpus-count floors
  (`accessibility_census.rs`, `JUDGED_FLOOR`, `CROSS_AXIS_FLOOR`) are change detectors, as
  2314-T09 recorded. The census floors are `#[ignore]`d ratchets.
- **`applicability/tests.rs:468`**: 3072-bit RSA PKCS#1 v1.5 as `LEGACY`. This is the scheme row
  (`ts_119_312` table, line 73), not Table 6's key-length row. It holds.
- **Weak but intended**: `status == 0 || 3` in `verbs.rs`, and the two refusal classes in
  `repaired_operators.rs`. Each names both outcomes.

## Suggested fix groups, in order

1. **G1 flaky by construction**: X01 first, because it can hang a suite, then X02 and X03.
2. **G2 skips**: X04, folded into 2311-T06's single construction.
3. **G3 one-sided assertions**: X06 and X08.
4. **G4 comments and citations**: X05 and X07, one line per test.

## Not reached

- Census E did not read `rich_media_activation.rs` or `rendition_operations.rs`. I read the first
  and `rich_media_snapshot.rs` (X07). Census E read `protocol/tests/frames.rs` and
  `menus_and_keys.rs` only by excerpt.
- Only the added lines of each file were in scope. Unchanged tests in a changed file were not
  audited.
- In the random tenth, `drawn_through_the_intent.rs`, `claimed_edition.rs`, `redact.rs`,
  `revocation_fetch/tests.rs` and `encryption_fixtures.rs` rest on census rows. I did not reread
  them.
