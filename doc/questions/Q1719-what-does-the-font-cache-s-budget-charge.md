# Q1719 — What does the font cache's budget charge?

Source: review 2492, findings `2492-U05` and `2492-U06`; CLAUDE.md principle 3; FONT_BUDGET's
documentation (`crates/pdf-model/src/content/font.rs`).
Status: **open**. It is answered when
`A1719-what-does-the-font-cache-s-budget-charge.md` exists beside this file.

## Why it needs the owner

FONT_BUDGET (2 MiB per open document) is documented as a bound on font *programs*. Its comment
declines to charge a Type 3 font at all, "because inventing a number for the other kind would
make the constant mean two things". So the cache charges a program's decoded length and nothing
else. A Type 3 font costs 0 and is never evicted. A small program keeps, uncharged:

- its CMap tables;
- its /ToUnicode (gigabytes, by U02);
- its inverse code table;
- an outline cache that can reach terabytes (U05).

A document therefore chooses how much the 2 MiB bound actually holds. Changing what the constant
means undoes a written decision, so it is the owner's.

## Options

1. **Charge resident size.** FONT_BUDGET charges each kept font what it holds: program, tables,
   Type 3 dictionaries, and outline bytes as they are added. It is raised to a figure derived
   from the confined worker, as `MAX_LIST_BYTES` is. One bound, and the constant changes meaning.
2. **Two bounds.** FONT_BUDGET stays a bound on programs. A second per-document bound, on resident
   font bytes, charges the rest, and a Type 3 font is charged its dictionaries there. The written
   meaning is kept, at the price of two figures to argue together.
3. **Bound each part where it is made, and leave the cache alone.** Cap destinations (U02), names
   (U03) and outlines per font (U05). The cache's charge stays as it is. This bounds a font's
   size but not how many fonts a document keeps, so U06's Type 3 case stays open.

## Recommendation

Option 1, with option 3's per-part caps done first, because they are needed in every case. One
bound derived from the worker is the shape ADRs 1810, 2532 and 2546 gave the list.

Meanwhile the tree keeps today's behaviour, and U05 and U06 stay open.
