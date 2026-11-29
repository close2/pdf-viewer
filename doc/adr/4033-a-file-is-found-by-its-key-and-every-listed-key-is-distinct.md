# 4033 — A file is found by its key, and every listed key is distinct

Session 2382. Status: **accepted**. Context: review 2378 finding A06; ISO 32000-2 §12.6.4.4
Table 205 `/N`, §12.3.5.1 Table 153 `/D`, §7.11.3 Table 43.

Three lookups took the first file whose display string matched: GoToE's `/N`, a collection's `/D`,
and `Command::Extract` behind every panel row. A catalog `/AF` file whose `/UF` equalled a tree key
could stand in for the tree's entry, and the second of two files sharing a name could not be saved.

`/N` is "the name of the file in the EmbeddedFiles name tree" and `/D` "identifies an entry in the
EmbeddedFiles name tree", so both now ask `pdf_model::attachment::named`, which reads the tree
for that key and nothing else.

The panel's list keeps its strings as keys and makes them distinct: a name met again in
`attachments_in_view`'s order becomes `name (2)`, `name (3)`. Tree keys come first and so stay as the
tree states them, collection item lookups by key are untouched, and the row's label is still the
file's own `/UF`. **Rejected**: an identity of object numbers carried through `Command::Extract`,
the confined protocol, the C ABI and WinUI — the same reachability at four interfaces' cost.

Tests: `action::tests::a_named_child_is_the_tree_entry_and_not_a_file_of_the_same_name`,
`attachment_offers::two_files_of_one_name_are_both_reachable`.
