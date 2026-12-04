# 4413 — A dictionary shares its map and copies on write

Session 2518. Status: **accepted**. Context: review 2498's construction C1 and entry R04; ADR 2588;
ISO 32000-2 §7.3.10; `CLAUDE.md` principles 2 and 3.

**The decision.** `pdf_syntax::Dictionary` holds `Arc<BTreeMap<Name, Object>>`. A clone is a
reference-count increment; `insert` copies the map first if another handle shares it
(`Arc::make_mut`), and `remove` does so only where the key is present. The field is private, so no
caller changed.

**Why.** §7.3.10 makes an indirect object one object that any number of references may name, and
`Document::get` answers from its cache by value. With an owned map every answer was a deep copy, so
a loop that resolves a file-chosen number of references and keeps the answers held the dictionary
that many times: review 2498 counts twenty-one findings of this shape (R04). Sharing makes k
references k handles and one map, whatever the loop does with them. ADR 2588's per-walk memo of a
page's `/Resources` met the same cost for one entry; this answers it for every dictionary, and keeps
2588's rule that sharing follows the reference — two equal dictionaries written separately stay two.

**Value semantics are unchanged.** A caller that edits a dictionary it fetched edits its own copy:
the map is copied on the first write while the cache still holds it, and `pdf_syntax::Document`
stays immutable. `object.rs`'s `an_edit_through_one_handle_is_not_seen_through_another` holds both
directions.

**Measured before anything was built on it** (review 2498: "`Dictionary` comes first, measured on
launch_path and turn_path before it merges"). Callgrind, `pdf-model`'s `callgrind_interpret` in
release on page one of the six launch documents, main against this change alone:

| document | main | shared map | change |
|---|---|---|---|
| `PDF20_AN001-BPC.pdf` | 11 741 321 | 11 421 915 | −2.7% |
| `Well-Tagged-PDF-WTPDF-1.0.pdf` | 49 459 322 | 47 593 752 | −3.8% |
| `ISO_32000-2_sponsored_EC3.pdf` | 170 789 181 | 169 081 679 | −1.0% |
| `bug1815476.pdf` | 89 314 879 | 88 777 849 | −0.6% |
| `xfa_filled_imm1344e.pdf` | 5 411 740 | 5 366 825 | −0.8% |
| `opt_demo.pdf` | 4 444 723 | 4 297 255 | −3.3% |

The one allocation more per dictionary the parser builds (the `Arc`'s box) is outweighed on every
launch document by the copies `get` no longer makes. The clock gates' readings are in the record of
session 2518.

**The cost.** One pointer more per lookup; a writer that edits a fetched dictionary pays one map
copy at its first write, which it paid before at the fetch; and one allocation more per dictionary
with entries, an empty one holding none (ADR 4416). The launch walk counts eleven of its twelve
instruction figures below their bands and the twelfth inside, while `Well-Tagged-PDF-WTPDF-1.0.pdf`'s
open reads 0.941 MiB against main's 0.812 and a band of 0.7 .. 0.9, though its live heap is lower
than main's; ADR 4416 has the breakdown.

**The test.** `pdf-syntax` `tests/hostile_shapes.rs`, `a_dictionary_named_many_times_is_held_once`:
one dictionary of 2^16 entries fetched 2^16 times with every answer kept, under the C8 harness's
counting allocator and a 64 MiB ceiling. On main the child aborts at the ceiling.
