# 2480 — The FormCalc interpreter and the XFA barcodes, audited

Round 2480 was read-only. It audited main at `ada37dbd2` and worked in the worktree `pdf-viewer-audit`.
The brief asked for two audits. The first reads `pdf-formcalc` as an interpreter of hostile scripts:
its budgets, its arithmetic against XFA 3.3 chapter 25, what a script can reach, where it runs, and
whether its errors are typed. The second reads `xfa-barcode` against each symbology's public source,
the bounds on its inputs, and the authoring line. XFA 3.3 is cited by printed page and paraphrased,
and the symbology standards by clause. The findings are in
[`2480-formcalc-and-xfa-barcodes-audit/findings.json`](2480-formcalc-and-xfa-barcodes-audit/findings.json),
in 2038's schema. There are 11 findings, none high: 4 medium and 7 low. Nothing was fixed, and no
`cargo` command ran. No earlier review had audited either crate. Review 2318 left both out by name,
and so did 2374. Review 2314's T02 (a FormCalc test's citation) is not filed again.

## What a script can reach, and where it runs — holds

- **Reach.** The evaluator reaches the form only through its `Host` trait: `resolve`, `value` and
  `assign`. It holds no document, reads no file and has no dependency. Method calls, `.*`, variables
  holding references, and every built-in but `Sum`, `HasValue`, `Concat` and `Replace` are refused by
  name as `Stop::Unsupported`. A script therefore reaches field values and nothing else. In the
  worker, the host is a conversation over the two pipes (`pdf-script-worker/src/worker/form.rs`).
  That conversation refuses `..` and `.#`, and it caps a path's steps and a name's bytes. The form
  stays on the host's side, and the host applies its own limits to each assignment. Nothing leaves
  the process, and nothing mutates `pdf_syntax::Document`.
- **Where.** `run_counted` runs only in the confined script worker, under `Profile::Script`'s lockdown
  (`RLIMIT_AS`, seccomp, Landlock), with a per-trigger deadline enforced by the trusted host. The
  reader's level reaches form scripts through `viewer-host`'s policy runners (`Warning` wraps
  `run_form_script`). This round did not trace the `off` default through `viewer-host`, which the
  security audits 2307 and 2313 own.

## pdf-formcalc

**The budgets.** The parser bounds nesting (`MAX_NESTING` 64) and the depth of operators in the tree
(`MAX_OPERATOR_DEPTH` 200). The evaluator charges a step per expression and per iteration, and it
bounds call depth (16) and the length of any one string (1 MiB). That holds a single tree, a single
value and a single loop. Three gaps remain:

- **F02.** The memory ceiling is per value. A variable read copies the value, so a 450 KB script can
  hold about 30 GiB of copies inside the step budget. In the worker, `RLIMIT_AS` turns that into a
  lost worker, not a typed `Stop`.
- **F03.** A step can copy 1 MiB or clone a function's whole syntax tree, so the step budget does not
  bound time. Only the host's deadline does.
- **F04.** The stack bound is proved for one tree on a 256 KiB thread, and the 16 permitted nested
  calls compose 16 such trees. The product is unmeasured.

**The arithmetic.** The promotions (pages 1061–1062), the operators' null rules (pages 1062–1064),
`if`'s 0 with no `else` (page 1072), the `for` loop's re-evaluated end and step (page 1072),
`foreach`'s 0 when never entered (page 1073), and the four built-ins (pages 1090, 1117, 1122 and
1132) were each read against their page, and they agree, with these exceptions:

- **F01.** An overflowing literal (`1e999`) and the `for` loop's step arithmetic produce an infinity
  that pages 1057 and 1062 make an error exception.
- **F05.** `foreach … in ()` is accepted, though page 1073 says the list cannot be empty.
- **F06.** The eight-digit `\U` escape of production 7 is split, which silently changes the string.
- **F07.** `break` and `continue` do not give the loop the value 0 that pages 1071–1072 assign them.
- **F08.** The refusal table names three functions chapter 25 does not document, and it cites the
  wrong pages for them.
- **F10.** `HasValue` reads white space as Unicode does, not as production 3 does.

The documented departures (string order by code point, page 1063) were not filed again. Neither were
the documented readings (`inf` as a keyword, a null in a relational comparison).

**Errors.** **F09.** Every host error becomes `Unsupported`, so a budget or a refused assignment is
told to the reader as a missing feature.

## xfa-barcode

**Code 39** (`code39.rs`). Table E.1's 44 patterns, the modulo-43 value order, the 128-entry
full-ASCII table, the one-narrow-space gap (MIL-STD-1189A paragraph 5.2.2) and page 440's width
limits were each checked entry by entry, and all agree. The quiet zone is left out deliberately, and
page 418's note bears that out: XFA does nothing to express or enforce positioning or quiet zone
requirements. **F11.** Code 39 is the one symbology with no bound on input length.

**Data Matrix** (`data_matrix.rs`). The 24 square sizes were checked against the ECC 200 table:
data and error codewords, regions, and the 144-square symbol's ten interleaved blocks of 156 or 155.
So were the 253- and 255-state randomisations, the Base 256 length field, the ASCII, C40, Text, X12
and EDIFACT value tables, the field polynomial `0x12D` with roots α¹…αⁿ, the utah placement with its
four corners, and the finder pattern. Every one agrees. Input is bounded at `MOST_BYTES`, before any
work is done.

**PDF417** (`pdf417.rs`). Table 5's four sub-mode columns and their latch and shift values were
checked value by value, and so were Byte Compaction's 901/924 rule and Annex C's conversion, Numeric
Compaction's leading 1 and 44-digit groups, the Symbol Length Descriptor, Table E.1's levels, the
row-indicator formulas (clause 5.11.3), the cluster order, Compact PDF417's widths (Annex G) and the
row height. All agree. Annex A's 2 787 entries were not compared one by one. A test holds each entry
to clause 5.3.1's shape and cluster formula and holds the entries distinct, and every symbol is read
back by an independent decoder.

**No finding claims that a barcode encodes data other than its input.** The reasons are the
round-trip tests, the module-by-module agreement above, and the refusals (`Unencodable`, `Capacity`)
for whatever cannot be carried.

**The authoring line holds, by construction.** The crate has no caller on main. ADR 2877 says the
dynamic half's drawing piece does not exist yet, so no barcode mark is drawn anywhere. The crate
returns only the modules or elements of the symbol the template types. It composes no human-readable
text and no quiet-zone fill.

## Fix groups, in order

1. **G1-formcalc-budgets**: F02, F03, F04. Shared strings and `Rc` function bodies take most of F02
   and F03 together. F04's test comes first, because it may show nothing to fix.
2. **G2-formcalc-semantics**: F01 first, then F05, F06, F07, F08, F10.
3. **G3-formcalc-host-errors**: F09.
4. **G4-barcode-input-bounds**: F11. This must land before the drawing piece calls the crate.

## What was read, and what was not

**Read whole.** `crates/pdf-formcalc/src`: `lib.rs`, `value.rs`, `lex.rs`, `parse.rs` and `eval.rs`,
2 249 lines. The variant doc comments of `parse.rs` lines 140–200 were skimmed. `crates/xfa-barcode/src`:
`lib.rs`, `code39.rs`, `data_matrix.rs` and `pdf417.rs`, 2 136 lines, plus the head and tail of
`pdf417/annex_a.rs`.

**Read in part.** `pdf-formcalc/tests/chapter_25.rs` lines 295–394. The test names of
`xfa-barcode/tests/*`. `fuzz/fuzz_targets/xfa_barcode.rs`. `pdf-script-worker/src/worker/form.rs`
lines 1–60 and 236–298. The relevant greps of `client.rs`, `form_wire.rs` and `wire.rs`.
`pdf-sandbox/src/lockdown_linux.rs` lines 185–215. XFA 3.3 pages 418, 424–427, 439–442, 612,
616–620, 1054–1057, 1061–1077, 1090, 1117, 1122, 1132 and 1143–1149. ADRs 2482 and 2877, in part.

**Not read.** The rest of the tests of both crates. `pdf-formcalc/tests/cascade.rs` and
`hybrid_form.rs`. The calculation cascade in `pdf-model/src/xfa/calculate*`. The `off` default in
`viewer-host`. The 929 Annex A rows themselves. No subagent was used.
