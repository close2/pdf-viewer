# RFCs — proposals, not decisions

`doc/adr/` records decisions after they are taken; this directory holds **proposals before
anyone has decided anything**. An RFC is a document the project owner can mark up, accept,
amend or decline — it argues for a direction, it does not record one. Once a proposal is
accepted and work begins, the decisions that come out of it get ADRs like any other work;
the RFC stays here as the argument that started it.

## Conventions

- **The owner is the decider.** An RFC's status changes only by the owner's word, never by a
  round's judgement that the argument looked finished.
- **Status field**, at the top of every RFC: `draft` (being written), `proposed` (ready for
  the owner), `accepted`, `declined`. A declined RFC stays in the tree — the argument against
  is worth as much as the argument for.
- **Every RFC carries**: a motivation (what demand or gap it answers, with evidence), prior
  art (who else does this and how), a proposed design (or, for a survey, the material a design
  would start from), an easy/difficult assessment against this tree's architecture, and open
  questions the owner should rule on.
- **An RFC is not bound by the project's current rules.** Stated by the owner for this series:
  where a standing rule — an exclusion in `CLAUDE.md`, the immutability of a type, a scope
  boundary — is relevant to a proposal, the RFC *names it as a current restriction with its
  original rationale*, and then proposes what the unconstrained design would be. The owner
  amends rules by argument; an RFC that pre-trims itself to fit the rules has hidden exactly
  the argument the owner wanted to see. (The rules still bind *implementation* until amended —
  an accepted RFC that needs an amendment says so, and the amendment is its own decision.)
- **Registers stay separate.** Market research, tracker mining and other products' feature
  lists are evidence about *demand and convention*. They say nothing about rendering
  correctness, where principle 5 (the specification is the only source of truth) governs
  exactly as before. An RFC citing what Acrobat does is arguing about what users expect, never
  about what a page means.
- Numbering is sequential and four-digit, like the ADRs'. A number may be reserved for a
  round before its document exists.

## Index

| RFC | title | status | owner round |
|---|---|---|---|
| [0001](0001-the-survey.md) | The survey — what PDF tools provide, what users ask for, and where the gaps are | proposed | 784 |
| [0002](0002-the-transform-suite.md) | The transform suite | accepted (2026-09-01; §13 open, defaults in ADR 0800) | 785 |
| [0003](0003-file-system-faces.md) | File-system faces — a KIO worker and a FUSE filesystem over one core | accepted | 786 |
| [0004](0004-print-and-print-preview.md) | Print support and print preview | draft | 786 |
| [0005](0005-text-editing-without-reflow.md) | Basic text editing, without reflow | draft | 786 |
| [0006](0006-pdf-a-validation-and-conversion.md) | PDF/A: validating a document, and converting one | ratified (2026-09-09, A46; validator first, PDF/A-4 certified first) | 895 |
| [0007](0007-a-refusal-is-a-question-somebody-can-answer-in-advance.md) | A refusal is a question somebody can answer in advance — a remedy configuration, and an API for external tools | accepted (2026-09-12, A54–A60; the third amendment in ADR 1014) | 954 |
| [0008](0008-a-script-is-a-document-acting-on-its-reader.md) | A script is a document acting on its reader — what running one would mean, where the line is, and which engine | proposed (eleven questions in §10; `doc/questions/Q193` points at them) | 1296 |
| [0009](0009-what-each-exclusion-protects-and-what-lifting-it-would-mean.md) | What each exclusion protects, and what lifting it now would mean — printing finished, clause 13's still page, XFA's sentence, the authoring line step by step | proposed (nine questions in section 11; `doc/questions/Q254` points at them) | 1358 |
| [0010](0010-a-windows-native-host-in-dotnet-on-the-c-abi.md) | A Windows-native host in .NET, on the C ABI | proposed (four questions in section 8; `doc/questions/Q501` asks the framework) | 1606 |
| [0011](0011-xfa-a-static-forms-behaviours-and-a-dynamic-forms-layout.md) | XFA in two halves — a static form's behaviours, and a dynamic form's layout | proposed (three questions in section 12; `doc/questions/Q639` asks the authoring amendment) | 1773 |
| [0012](0012-the-decoders-tier-c-would-take-audited-and-the-surface-it-would-need-sized.md) | The decoders Tier C would take, audited, and the surface it would need, sized | accepted (2026-10-27, the owner's answer to Q649 in chat; Tier C stays closed, ADR 2428) | 1783 |
| [0013](0013-the-game-like-lane-a-page-resident-as-triangles-on-the-hardware-rasteriser-priced.md) | The game-like lane — a page resident as triangles on the hardware rasteriser, priced | proposed (one question in section 8; `doc/questions/Q662` asks it with the figures) | 1796 |
| [0014](0014-a-profile-answers-each-site-in-order-and-states-what-it-could-not-keep.md) | A profile answers each site in order, and states what it could not keep — the ordered answer, the statement page, the converted attachment, the operator's own profile, `no-data-loss` and `state-every-loss` | proposed (five questions in section 9; `doc/questions/Q706` asks them) | 1840 |
| [0015](0015-the-out-of-scope-rows-planned-what-playing-and-rendering-clause-13-would-take-done-safely.md) | The out-of-scope rows, planned — what playing and rendering clause 13 would take, done safely, part by part | proposed (six questions in section 12; `doc/questions/Q946` asks them) | 2124 |
| [0016](0016-a-portable-conformance-suite-expected-outcomes-from-the-clause-alone.md) | A portable conformance suite — expected outcomes from the clause alone, any processor through an adapter, and a first slice of 17 tests built | proposed (three questions in section 10; `doc/questions/Q948` asks them) | 2126 |
| [0017](0017-a-windowless-printer-for-windows-the-oracles-page-compressed-and-checked.md) | A windowless printer for Windows — the oracle's page in native XPS, rasterised only where XPS cannot hold it, and checked before it is sent | accepted (A1762 answered section 9; route revised in 2519; Q1835 open) | 2504 |
