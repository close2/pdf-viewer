# Q1746 — Do resource cuts join the repair channel and its closing gate?

Source: review 2498, entry `2498-R10` (findings `2492-U13`, `2495-L08` and the silent cuts beside
six others); ADR 3477; CLAUDE.md principle 1.
Status: **open**. It is answered when
`A1746-do-resource-cuts-join-the-repair-channel-and-its-gate.md` exists beside this file.

## Why it needs the owner

ADR 3477 records the owner's decision that every repair the reader makes reaches the validator on
one channel (`pdf_syntax::repair`). A closing gate fails if any repair class has no validator
mapping. The hostile-input audits ask, every one of them, for "a typed cut" at each new bound, and
each names a different home:

- `Unsupported` in the interpreter;
- `owed` sentences in forms;
- `truncated: bool` fields;
- notes in fonts.

A cut is not a repair. The file may be valid, and the reader stopped because of its own budget.
But the validator must hear of it, because a verdict over a reading that stopped early is not a
verdict over the file. Putting cuts on 3477's channel widens a ratified decision and its gate.

## Options

1. **Cuts on the same channel, as their own family.** A `Cut` carries a static `BoundClass` beside
   `RepairClass`. The gate requires a validator mapping for each cut class, and the mapping says
   "not fully read", never "breaks the base standard".
2. **A second channel for cuts.** Repairs and cuts stay apart, and the validator reads two places.
3. **No shared channel.** Each crate keeps its own report, and the validator asks each crate.

## Recommendation

Option 1. It gives one place to read, it keeps 3477's gate as the check that nothing is silent, and
it keeps a cut distinct from a repair in type and in its verdict.

Meanwhile the tree keeps today's behaviour, and U13 and L08 stay open.
