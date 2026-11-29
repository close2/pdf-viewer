# 3960 — A key stated twice in one fixed-document row is an error

Session 2347. Status: **accepted**. Context: review 2346 finding Q05; CLAUDE.md principle 1 (no
silent error swallowing); `crates/pdf-model/tests/fixed_documents.rs`'s own rule that a line it
cannot read is an error rather than a skipped line.

Two rows of `doc/checks/fixed-documents.toml`, 5097148.pdf and 3867366.pdf, had lost their
`[[document]]` header. The parser's `assign` overwrote a field already set, so each headerless
row replaced the row above it, and 4605499.pdf and 7311536.pdf page 9 were dropped from the
check without a word. A regression of either fix would have passed. `assign` now refuses a field
the row has already stated, naming the line and asking whether a header is missing. The two
headers are restored, so the four rows are all checked. Test:
`fixed_documents::tests::a_key_stated_twice_in_one_row_is_an_error`.
