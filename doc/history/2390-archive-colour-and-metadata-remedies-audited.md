# 2390 — The archive converter's colour, transparency and metadata remedies audited

A read-only round on main at `14e5d9775`. I worked in the worktree `pdf-viewer-audit6`. It built
nothing and fixed nothing. It read `pdf-transform`'s colour and graphics preparation and decision,
the blend-mode, JPEG 2000 and image rewrites, and the metadata packet's preparation. It read them
against ISO 19005-2 §6.2.3–6.2.10 and §6.6, ISO 19005-4 and ISO 32000-2. The review is
`doc/reviews/2390-archive-colour-and-metadata-remedies-audit.md`, and its findings are in
`doc/reviews/2390-archive-colour-and-metadata-remedies-audit/findings.json`: 7 findings, 1 high,
5 medium and 1 low.

- **Q01.** At part 2 a mixed page's `DeviceN` `/DefaultCMYK` redraws CMYK by §10.4.2.5's formula,
  as a statement, not a loss.
- **Q02.** A CMYK intent turns every grey into the press's black. No `/DefaultGray` is written.
- **Q03.** A supplied RGB intent's sentence claims the drawing did not move.
- **Q04.** `/Alternates` is removed as mechanical, but this viewer draws alternates.
- **Q05.** The kept JPEG 2000 box ignores precedence, so it can be one nobody drew.
- **Q06.** A one-sided zone is called a disagreement, contrary to Issue #251.
- **Q07.** `xmpMM:History` records some losses and not others of the same kind.

Held: the intent dictionary, blend modes, `/OPI`, the trailer `/ID`, and dates as written. One Sonnet
subagent took the census of which losses reach `xmpMM:History` (Q07). No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
