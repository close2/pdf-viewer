# 2467 — The ledger rows changed since the clause audits, audited

A read-only audit of main at `9ebee2e2c`. It built nothing and ran no gate. I worked in the worktree
`pdf-viewer-audit`.

The question is whether each row of `doc/conformance/ledger.toml` that changed since the last clause
audit (review 2282, at `a4dfab698`) still holds: 55 commits, 72 rows, 18 of them moved to
`implemented` (§12.10, §12.10.4, §13.2, §13.2.5, §13.4 and thirteen rows of §13.7). For each row:
does its status stand against the clause's words, do the cited items exist and say what the row
claims, is each new quotation verbatim against `doc/md/`, do the cited tests take their expected
values from the clause, and does an agreed erratum change the reading (ADR 3581). The findings are
in `doc/reviews/2467-ledger-rows-since-the-clause-audits-audit/findings.json`, ids `2467-L01` to
`2467-L06`: **6 findings: 1 medium and 5 low.** None repeats a finding of reviews 2128 to 2282 or
2307 to 2313; L02 is 2282-B01's class at a site in `pdf-model` that did not exist then.

## The findings

| id | severity | one line |
|---|---|---|
| L01 | medium | §13.4 moved to `implemented` on "the clause's last shall" while /Rate's magnitude is said and not honoured. Table 307 defines it as "The initial speed at which to play the movie", default 1.0, so the row is `partial` until it is built or a departure is argued. |
| L02 | low | Table 335's /View that references no object is not read as null (§7.3.10). The first of /Views is not taken, and that view's snapshot is never displayed. |
| L03 | low | §12.7.3's note still says "/XFA is the one entry not read" and is "excluded by name", which contradicts K.1's row. The XML entity test added to the row exercises nothing of §12.7.3. |
| L04 | low | The doc comment of `rich_media::invoked_view` opens with `is_rich_media`'s sentence. |
| L05 | low | §12.10.4 says 9814 and 9821 are "excluded by name", and only 9814's refusal is asserted. |
| L06 | low | `doc/errata-read.md` disposes of the approved §13.7 errata (#163, #166, #58, and #145 and #127) as "inside the exclusion". The rows they touch are `implemented`, and no verdict was taken again. |

## Method

1. **Rows and citations by command.** The 72 changed rows come from comparing the ledger at
   `a4dfab698` with HEAD, field by field. Every `code` and `test` citation of a changed row was
   resolved to a file and, for an item, to a `fn` of that name: all resolve.
2. **Quotations.** I took every double-quoted span that is new in a changed row's note (29 of them)
   and searched for it in `doc/md/` after normalising whitespace, quote marks and emphasis. All 29
   are verbatim. The same matcher, run first over every quoted span with apostrophe pairing, did
   report misses, so it can fail. Quotations in code were not checked: `cargo test -p conformance`
   is that check, and this round runs no `cargo`.
3. **Status reading.** I read the 18 rows that moved against `doc/md/` §13.2.5, §13.4, §13.7 and
   §12.10.4, together with the commits that moved them (`1b8658486`, `4c2d361bb`, `dfdfb8c51`,
   `5e025741d`, `69ae222f4`, `bb1bfea6c`, `da46f2a0a`). The code was read where a note's claim
   decides the status: `rich_media.rs`, `rich_media/views.rs`, `deprecated.rs`'s /Rate and
   `epsg/mod.rs`'s method table.
4. **Test evidence.** Two Sonnet subagents surveyed the tests. One took the 55 cited geospatial
   tests: each one's stated source, tolerance and whether it compares to a printed value. The
   other took the 151 tests newly added to the other rows: relevance, source and substance. The
   first found no expected value taken from PROJ, GDAL or any other implementation, and found the
   0.015 m ground budget equal to ADR 1587's half a thousandth of a second. The second flagged
   about 58 tests as weakly relevant or unsourced. I checked four of those flags. Two were wrong:
   `press_transfers.rs:312` quotes §10.5 verbatim, and `every_warning_is_told.rs` is the
   /HideWindowUI rule's own gate. So no finding is filed from that census alone. L03's test is the
   one I confirmed.
5. **Errata.** I read the errata site's clause 13 page (`doc/errata/site/docs/32000-2-2020/`) and
   its clause 12 page for §12.10.4. No approved erratum touches Table 307 or §12.10.4's projected
   system. Table 335's are a cross-reference (#127), a reworded default (#145) and /Scripts' row,
   and none changes what L02 reads. The approved §13.7 errata were verdicted while the rows were
   excluded (L06).

## The status words

Several rows are `implemented` while a sentence of the clause rests on an exclusion: §13.7.2.2.2's
/Scripts on the JavaScript entry, and the `3D` configuration across §13.7.2 on the clause 13
entry. §13.6.2, §12.5.6.24 and §12.6 already wear the word this way, so this is the ledger's
reading and not a finding. A heading over settled children is hand-written under ADR 1599, and
§12.10 and §13.7 follow that rule. **What does not follow it is L01.** A table entry's meaning
with no modal verb is still the producer's specification. `doc/habits/reading-the-specification.md`
says as much of defaults, and Table 307's /Rate has both a meaning and a default.

## Every changed row

| row | status | fields changed | verdict |
|---|---|---|---|
| 7.3.8.1 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 7.3.9 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 7.4.8 | implemented | code, note, test | holds: the YCCK test moved with `DCTDecode` into `pdf-sandbox` under the same name and the same assertion (a citation repointed to moved code) |
| 7.4.10 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 7.5.5 | departed | test | holds: tests added by fix rounds exist and exercise the row |
| 7.5.6 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 7.5.7 | implemented | note, test | holds: note restated with the work; added quotations verbatim |
| 7.6.4.3.2 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 7.6.6 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 7.7.2 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 7.7.3.2 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 8.6.5.5 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 8.6.5.8 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 8.10.1 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 8.11.3.3 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 8.11.4.3 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 9.3.5 | implemented | code, test | holds: note restated with the work; added quotations verbatim |
| 9.6.3 | implemented | code, test | holds: note restated with the work; added quotations verbatim |
| 9.9.1 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 9.10.2 | implemented | note, test | holds: note restated with the work; added quotations verbatim |
| 10.5 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 10.6.5.6 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 10.8.3 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 11.7.4.2 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 11.7.5.2 | implemented | note, test | holds: note restated with the work; added quotations verbatim |
| 12.2 | departed | note, test | holds: note restated with the work; added quotations verbatim |
| 12.4.2 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 12.5.3 | implemented | note, test | holds: note restated with the work; added quotations verbatim |
| 12.5.6.2 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 12.5.6.23 | departed | code, note, test | holds: note restated with the work; added quotations verbatim |
| 12.7.3 | implemented | code, test | **L03**: the note still says `/XFA` is not read, against K.1; the added XML entity test exercises nothing of 12.7.3 |
| 12.7.4.1 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 12.7.8.3.2 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 12.7.8.3.3 | departed | note, test | holds: note restated with the work; added quotations verbatim |
| 12.7.8.3.4 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 12.8.1 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 12.8.2.3 | implemented | test | holds: tests added by fix rounds exist and exercise the row |
| 12.8.3.4.5 | implemented | note, test | holds: note restated with the work; added quotations verbatim |
| 12.8.3.4.6 | implemented | note, test | holds: note restated with the work; added quotations verbatim |
| 12.8.4.3 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 12.10 | partial → implemented | note, status | holds: settled heading over 12.10.1 to 12.10.5, one `departed`, hand-written `implemented` as ADR 1599 allows and 12.6 does |
| 12.10.4 | partial → implemented | code, note, status, test | holds, with **L05** (9821 untested); the 55 cited tests take printed values from Guidance Note 7-2, Professional Paper 1395 or Karney; self-consistency tests are disclosed where no example is printed |
| 13.2 | partial → implemented | note, status | holds: aggregate, every child settled |
| 13.2.4.2 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 13.2.5 | partial → implemented | code, note, status, test | holds: /F 3's scrolling interface is built in every window that shows pictures; MH/BE handling is section 13.2.2's |
| 13.4 | partial → implemented | code, note, status, test | **L01**: `implemented` over /Rate's unhonoured magnitude |
| 13.7 | out-of-scope → implemented | code, exclusion, note, status, test | holds: settled heading; the 3D configuration and /Scripts rest on the clause 13 and JavaScript entries, as 13.6.2 does |
| 13.7.1 | out-of-scope → implemented | code, exclusion, note, status, test | holds: states no requirement |
| 13.7.2 | out-of-scope → implemented | code, exclusion, note, status, test | holds: as 13.7 |
| 13.7.2.1 | implemented | note | holds, with **L06**: note restated with the work; added quotations verbatim |
| 13.7.2.2 | out-of-scope → implemented | code, exclusion, note, status, test | holds: as 13.7 |
| 13.7.2.2.1 | out-of-scope → implemented | code, exclusion, note, status, test | holds, with **L06**: Sound and Video configurations read and played as the note states; quotations verbatim |
| 13.7.2.2.2 | out-of-scope → implemented | code, exclusion, note, status, test | holds, with **L02** (a /View naming no object does not fall back to the first view) |
| 13.7.2.2.3 | out-of-scope → implemented | code, exclusion, note, status, test | holds: Sound and Video configurations read and played as the note states; quotations verbatim |
| 13.7.2.2.4 | out-of-scope | note | holds: note restated with the work; added quotations verbatim |
| 13.7.2.2.5 | out-of-scope → implemented | code, exclusion, note, status, test | holds: Sound and Video configurations read and played as the note states; quotations verbatim |
| 13.7.2.2.6 | out-of-scope → implemented | code, exclusion, note, status, test | holds: Sound and Video configurations read and played as the note states; quotations verbatim |
| 13.7.2.3 | out-of-scope → implemented | code, exclusion, note, status, test | holds: Sound and Video configurations read and played as the note states; quotations verbatim |
| 13.7.2.3.1 | implemented | code, note, test | holds, with **L06**: note restated with the work; added quotations verbatim |
| 13.7.2.3.2 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 13.7.2.3.3 | out-of-scope → implemented | code, exclusion, note, status, test | holds: Sound and Video configurations read and played as the note states; quotations verbatim |
| 13.7.2.3.4 | out-of-scope → implemented | code, exclusion, note, status, test | holds, with **L06**: Sound and Video configurations read and played as the note states; quotations verbatim |
| 13.7.2.3.5 | out-of-scope → implemented | code, exclusion, note, status, test | holds, with **L02** and **L04** (`invoked_view`'s doc opens with another function's sentence) |
| 13.7.2.3.6 | out-of-scope | note | holds: note restated with the work; added quotations verbatim |
| 13.7.2.3.6.1 | out-of-scope | note | holds: note restated with the work; added quotations verbatim |
| 13.7.2.3.6.2 | out-of-scope | note | holds: note restated with the work; added quotations verbatim |
| 13.7.2.3.6.3 | out-of-scope | note | holds: note restated with the work; added quotations verbatim |
| 14.4 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| 14.11.5 | implemented | code, note, test | holds: note restated with the work; added quotations verbatim |
| K | implemented | code | holds: citation repointed to the moved code, same requirement |
| K.1 | implemented | note | holds: note restated with the work; added quotations verbatim |
| K.2 | implemented | code | holds: citation repointed to the moved code, same requirement |

## Fix groups, in order

1. **movie-rate** (L01): build /Rate's magnitude in the movie players, or return §13.4 to `partial`
   with it named. A departure would need the owner's word.
2. **rich-media-null-reference** (L02): one helper that resolves Table 335's /View and the
   /Views elements through §7.3.10.
3. **ledger-notes-restated** (L03, L04, L06): take the §13.7 errata verdicts again and cite them in their rows; restate §12.7.3's /XFA sentence against K.1 and cite a
   test that reads /XFA; move the stray doc sentence.
4. **geospatial-exclusions-held** (L05): add 9821's assertion and the by-name route's test.

## Not read

- The code behind the 54 rows whose only change is added tests or restated notes. Those were read
  through the citations, the subagent census and four spot checks. Reviews 2307 to 2313 and the
  fix rounds that added the tests already read that code.
- Every claim in §13.2.5's and §13.4's notes about the windows (GTK, Qt, the C ABI). No window was
  driven, and no `cargo` command ran.
