# Q1711 — What shape is the per-document decode budget?

Source: review 2490, finding `2490-N06` (with `N05` and `N07`); CLAUDE.md principle 3; ADRs 0306,
0354 and 0437.
Status: **open**. It is answered when
`A1711-what-shape-is-the-per-document-decode-budget.md` exists beside this file.

## Why it needs the owner

Principle 3 asks for explicit memory and time budgets against decompression bombs. Today
`Limits::max_stream_len` (1 GiB) bounds **one chain** (`ChainBudget`). The memo stops one stream
from costing twice. Nothing bounds a page or a document that names many streams, each of which
inflates to the bound and is then refused. A kilobyte of double Flate reaches 1 GiB, so a 1 MB
file buys a thousand gibibytes of inflation on page one.

A plain total over the document's life would bound that. It would also refuse a large valid
document: a scanned book decodes far more than any fixed number over a reading session, and every
page it decodes is wanted. So the budget's shape is a choice between costs, and it is the owner's.

## Options

1. **A budget on wasted work.** Each document counts the bytes inflated by decodes that ended
   refused (TooLarge, Corrupt), up to a few times `max_stream_len`. Past it, a further chain that
   is going to be refused is refused at once, by name. Successful decodes are never charged.
2. **A plain total.** All decoded bytes per document are counted, with a large figure (for example
   16 GiB), and the document is refused by name past it.
3. **A wall-clock budget per page** in `pdf-model`, leaving the syntax layer per-chain.

## Recommendation

Option 1. It bounds exactly what a bomb buys, and a valid document never pays for it, because a
valid document's decodes succeed. It composes with N05's fix, which charges the recovery for
refused decodes as well.

Meanwhile the tree keeps the per-chain bound, and review 2490 N06 stays open.
