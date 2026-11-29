# 3989 — A converted file's trailer names no object that does not exist

Session 2355. Status: **accepted**. Context: ADR 2358; round 2352's A04 (`pdf-archive`'s
`table/file_structure.rs`); ISO 32000-2 §7.3.9, §7.3.10; ISO 19005-4 section 6.1.3.

Round 2352 made the validator read `/Info` through `table::states`, so a trailer stating
`/Info 9999 0 R` with no object 9999 states no information dictionary, and section 6.1.3 has
nothing to find. That reading is the clause's: §7.3.9 treats a reference to a nonexistent object
as the null object, and a null-valued entry as an omitted one. The source then conforms, the
converter takes its identity route (`copy_the_source`, ADR 1006's reason), and the output kept the
dangling key. Before 2352 the validator failed the row, the metadata remedy ran (ADR 2358) and the
rewrite dropped the key; `an_information_dictionary_stating_nothing_goes_and_states_nothing` has
failed on main since.

The output conforms either way, so the clauses do not decide this; the choice is ours. An archival
file is read long after its producer has gone, and a reference to nothing asks every later reader
to know §7.3.9's rule. So **the conversion writes no trailer key whose reference names no object**,
whether or not a remedy ran. The rewrite's trailer already states `/Info` only where it names a
dictionary (`crate::information::stated`), so the fix is in the one place that bypasses it: a
conforming source whose trailer has a key that resolves to null is rewritten rather than copied
(`archive::copied_whole`). The test keeps its assertion.

**The exception is a signed source.** A rewrite moves every byte a signature covers (ADR 1006), and
a valid signature is worth more than removing a key that already states nothing. Such a source is
still copied byte for byte, and the copy conforms.

**Cost**: a conforming source with a dangling trailer key is now rewritten, where before it was
copied. It is written out as any source that needed a remedy is, with every byte offset moved.

Test: `pdf-transform --test archive`'s
`an_information_dictionary_stating_nothing_goes_and_states_nothing`.
