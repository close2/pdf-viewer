# 2698 — The settled rows read again from §7.4, and a rise held in both writing modes

2026-12-10, `pdf-viewer-lane7` on branch `round-2698` (4a802f3c6, `main`).

**The order.** `reading_order -- 7 8 9 11` from §7.4 (rank 46 on this base, the brief's rank 75 before the earlier
rows moved) to §11.6.7 (rank 87), commit 9e99e0efc's 42 rows: each clause read in the PDF, quotations checked against
it, named items and claims against the tree.

- **§9.6.5**: "All four names Table 112 permits" — `/BaseEncoding` permits three (MacRoman, MacExpert, WinAnsi).
- **§9.6.5.1**: StandardEncoding is not from Table D.2; `encoding.rs` takes it from the CFF standard encoding.
- **§9.6.5.3**: "StandardEncoding is accepted beside 9.6.5.1's three" — `type3.rs::predefined` refuses it (Table D.1,
  ADR 3753), and `PERMITTED_ENCODING_NAMES` holds three; a named `/Encoding` is a tolerance, Table 110 types it a
  dictionary (ADR 0892). `repair_classes.rs`'s test of the StandardEncoding case now named.
- **§9.8**: "§9.8.1's row names the ten unread entries" — it names none; pointed at ADR 0267 and `doc/todo/21`.
- **§11.4**: "Table 147's subtype" — Table 147 is viewer preferences; the subtype is Table 145's `/S /Transparency`.
- **§11.6.4.2**: "nothing in this tree reads /Background at all" — `pdf-colour` reads it for a shading pattern; the
  `sh` arm drops it (`content/pattern/shading.rs`), and `the_sh_operator_ignores_a_background_and_owes_no_report`
  holds that, now named. §8.7.4.2's row "owes" nothing for axial and radial; it says why they keep the page.
- **§11.3.7.1**: "the clause's NOTE about anti-aliased edges" — §11.3.7.1 has no NOTE; it is §11.3.7.2's NOTE 1.
- **Quotations**: §9.4.4 "t x", and a typeset formula in quotation marks; §9.6.5.1 "for" for "[f]or"; §11.3.5.3
  "C , M", "Hue ,"; §11.3.7.3 and §11.4.1 elisions; §11.4.4 "q j"; §11.4.5 a formula the standard prints with a roman
  a; §11.6.4.4 "-one", "( true )". Two remaining misses are the pdf.js manifest's words (§11.3.5) and `doc/md/`'s
  "imp licit" (§11.6.7), which the citation gate compares against.
- **Corpus counts, crawl figures, timings and other renderers' rasters gone**: §9.3.3, §9.4.4, §9.6, §9.6.5.3,
  §9.7, §9.7.5, §9.7.5.1, §9.7.6, §9.8.3.1, §9.10, §11.3.5, §11.3.5.2, §11.3.5.3, §11.3.7.2, §11.3.7.3, §11.4,
  §11.4.1, §11.4.3, §11.4.4, §11.6, §11.6.7.
- **Code lists** named where items live in 24 rows; tests the notes name added to §11.3.5, §11.4.3, §11.6.7.
  Read and true: §7.4, §9.3, §9.4, §9.7.4.1's note, §9.7.6, §11.4.8, §11.5.2, §11.6.4, §11.6.4.1, §11.6.5.
- **§9.3.7**: new `content/text.rs` test, the rise unscaled in both writing modes; with `glyph_to_text` given
  `rise * size` it failed (`f: 30.0` for 3 at 10 pt).

No status moved.

**Gates.** `final.sh` over `pdf-model`, with `platform-check --lint x86_64-pc-windows-gnu` added (as 2694's):
fmt 0, clippy 0, bins 0, nextest 0 (3445 run, 3445 passed; `audit-diff.py`: failed 0, expected 0), doc 0, windows 0.
No fuzz check (no public type changed). Conformance failed this paragraph alone, and is 0 after it. The end stamp
differs from the start's by one count in this record, edited while the run began.

**Left, in order.** (1) `reading_order -- 7 8 9 11` from §7.3 (rank 88 on this base, f56417405). (2) The §11 rows
here were read against code by their named items and claims more than formula by formula.
