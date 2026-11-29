# 3967 — A page label's numeric portion is bounded, and decimal past it

Session 2349. Status: **accepted** as a documented choice. Context: review 2340 finding O03; ISO
32000-2 §12.4.2 Table 161; Annex C Table C.1; `CLAUDE.md` principle 3.

Table 161's `/St` "shall be greater than or equal to 1" and has no upper bound, and Annex C says
integers "can often be expressed within 32 bits". So `/S /A /St 4294967295` is a conforming range
whose first label, in Table 161's repeated letters, is 165 million characters, rebuilt on every
query; Roman numerals reach 4.3 million `M`s. The budget is therefore this program's.

The bound is on the value, per style, so that the rendering grows with it and a range is checked at
its last page alone: decimal writes every value (ten characters at most); Roman numerals end at
3999, past which the seven numerals have no symbol and only a run of `M` grows (the longest spelling
below it is fifteen characters); letters end at 64 repeats, the value 1664. No numeric portion is
then longer than sixty-four characters, and a label list at the page tree's bound of 2^20 pages
holds at most 64 MiB of numerals. A value past its style's end is written in Table 161's decimal
style — the first row, legible, and at most ten characters — with the prefix unchanged, and
`index_of` reads that spelling back only where the style could not write the value. The bound is
logged once per document as `model/page-label-past-a-bound` (a range's last page is the one before
the next range, the last range's is the page tree root's `/Count`); the archive maps it as a bound
of this reader, with no requirement row.

**Cost**: a conforming document numbering a range past the 1664th page in letters, or past 3999 in
Roman numerals, shows decimal there instead of the producer's style, and says so.

Test: `page_label::tests::a_huge_start_does_not_build_a_huge_label`.
