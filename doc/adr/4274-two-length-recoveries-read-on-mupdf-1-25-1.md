# 4274 — Two `/Length` recoveries, read on `mupdf` 1.25.1

Session 2459. Status: **accepted**. Context: `pdf-transform`'s `foreign_corpus` `HELD` table, ADR
4266 (the same walk on this machine), ADR 4273 (the references, legible).

**What was asked.** Two `HELD` entries, `multiple-filters-length-zero.pdf` and `issue1045.pdf`,
named `mupdf` 1.28.5's short recovery of a stream whose `/Length` cannot be used, with 1.28.4 as the
control. This machine's `mupdf` is Debian's 1.25.1.

**What 1.25.1 does.** Round 2457's run of the walk on this machine (`mutool version 1.25.1`)
names neither document in any lane's "drew differently" list, though both fall in the stride-8
sample (sorted positions 376 and 872). Drawn by hand, `mutool draw` warns "PDF stream Length
incorrect" on the first; on the second it repairs the file, reports a syntax error in `56 0 R` and
ignores that object. Source and derived pages are drawn identically, as 1.28.4 draws them.

**Decision.** Each note now names the versions it was read on: 1.28.5 departs, 1.28.4 and 1.25.1
draw both identically. The entries stay, because a 1.28.5 reader still needs them, and the clauses
(§7.3.8.1, §7.3.8.2) are unchanged. Nothing is pinned or installed.
