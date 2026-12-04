# 4414 — An array is a shared slice

Session 2518. Status: **accepted**. Context: review 2498's construction C1 and entry R04; ADR 4413;
ISO 32000-2 §7.3.6 and §7.3.10; `CLAUDE.md` principles 2 and 3.

**The decision.** `pdf_syntax::Object::Array` holds `Arc<[Object]>`. A clone is a reference-count
increment. An array a caller builds is a `Vec` and becomes the variant with `into()`; one a caller
edits is copied out with `to_vec()` and put back the same way, or edited in place through
`Arc::make_mut` where its length stays, so no edit is ever seen through another handle.

**Why.** ADR 4413's reason, for the other container: §7.3.10 lets any number of references name one
indirect array, and an owned `Vec` made every answer of `Document::get` a deep copy of it, and every
clone of a dictionary's value a deep copy of an array inside it. A shared dictionary whose entry was
an owned array still copied that array wherever a caller cloned the entry: 2496-B07's inherited
`/V` of 2^16 integers, re-stated at each of 4096 levels, and 2491-Q12's direct `/Indexed` colour
space, cloned out per operator.

**The construction sites.** The variant is public, so every site that built one changed — a
mechanical `into()` at each, and `to_vec()` where a reader went on to push, insert, retain or resize.
No reader changed what it computes.

**Measured** the way ADR 4413 was, on page one of the six launch documents, main against both
changes together:

| document | main | shared map and array | change |
|---|---|---|---|
| `PDF20_AN001-BPC.pdf` | 11 741 321 | 11 242 728 | −4.2% |
| `Well-Tagged-PDF-WTPDF-1.0.pdf` | 49 459 322 | 47 734 325 | −3.5% |
| `ISO_32000-2_sponsored_EC3.pdf` | 170 789 181 | 171 708 955 | +0.5% |
| `bug1815476.pdf` | 89 314 879 | 88 404 716 | −1.0% |
| `xfa_filled_imm1344e.pdf` | 5 411 740 | 5 350 512 | −1.1% |
| `opt_demo.pdf` | 4 444 723 | 4 258 043 | −4.2% |

The one rise is not the array's: diffing the ISO 32000-2 profiles by function against the
dictionary step alone, 2.7 M of its 2.6 M difference is rayon's `steal` and `find_work`, which a
parallel run spends or not by scheduling, while dropping objects fell by 1.8 M and `malloc` rose by
0.4 M — the `Vec`'s copy into the `Arc`'s allocation where the parser builds an array.

**The test.** `pdf-syntax` `tests/hostile_shapes.rs`, `an_array_named_many_times_is_held_once`: one
array of 2^16 integers fetched 2^16 times, every answer kept, under a 64 MiB counting ceiling.
