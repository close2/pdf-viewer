# Round 2306 — an element a redacted copy partly lost is split

Lane 4. Subject: the owner's A1111 ("split"), owed since round 2290 (ADR 3862, Q1111). ADRs
3925–3928.

- **The probe first** (`a_tagged_form_on_pages`, two pages drawing one tagged form, a region over
  part of a described sequence on page one): before, the element lost `/ActualText`, `/Alt`, `/E`
  and `/T`, kept `/ID`, and gained a reference to the copy, whose entry named it.
- **The split** (ADR 3925, `redact/traces/split.rs`): where the element and every element below it
  hold only sequences of forms a reached copy copies, and every reached sequence is in a copy with
  an entry of its own, the producer's elements stay as written; a new element after it in its
  parent's `/K`, without `/ID`, `/K`, `/Pg` and (where reached) the descriptions, names the copies'
  sequences, a kid element mirrored under it; the copies' entries name the new elements. The
  probe showed why the kid is mirrored: a kid's sequence found under the producer's element
  brought its `/ActualText` back into page one's text. The parent and its ancestors still lose
  their descriptions. A copy that lost the subtree whole splits nothing: the producer's element
  stands (two tests of ADRs 3846 and 3862 now expect the description kept).
- New elements are named by numbers past `next_object_number`, which `Assembly::replace` maps; a
  copy's reference fills a `null` once the copy has a slot.
- **Found on the way**: `/Phoneme` was kept on a reached element (ADR 3926); a single kid named by
  reference in `/K` was read as a direct dictionary, so its restatement went nowhere (ADR 3927; the
  nested probe's paragraph kept its `/Alt`). Both fixed with tests.
- **The sweep** (ADR 3928): not closed. An `OBJR` to a whole XObject (`/StructParent`) over an
  image the region cleared keeps its element's `/Alt`, in place or copied.
- Ledger: 12.5.6.23 stays `departed`; `split.rs` and six tests added to the row.

**Gates.** Over `-p pdf-transform -p pdf-model -p conformance`: fmt 0; clippy 101 three times
(`similar_names`, `too_many_lines` twice, `map_unwrap_or`, four in the tests), fixed, 0;
`pdf-sandbox` 0; nextest 5119 run, 5119 passed; `audit-diff` 0 failed, 0 expected; rustdoc of
`pdf-transform` 0; `cargo test -p conformance` 0 (485 passed); fuzz 0; launch (`tools/state.sh --round 2306 launch`) 0: 36 figures banded, 0 outside, after about two hours queued for the clock lanes.

## Habit

Read the redacted page's text in a structure test, not only its tree: the mirrored kid was found
by a text extraction, after every assertion on the structure had passed.
