Status: complete
Given: 2026-12-03, in conversation — transcribed by the round
Owes: implement one unified resident memory account per confined interpretation in `pdf-model` derived from the worker's ceiling less headroom, with lines for display list, distinct image rasters (once per `Arc`), resident font bytes (alongside per-part caps from Q1719), colour tables, and state stacks, refusing by name past the total (closing 2498-R13, Q1715, and Q1719)

> Q1745: agreed with your recommendation

Reading: Option 1 is chosen, jointly answering Q1715 and Q1719 (with Q1719 Option 3's per-part caps applied where font parts are built). Maintain a single resident memory account per confined interpretation in `pdf-model` derived from the confined worker's 4 GiB ceiling minus stated headroom, charging display list, distinct rasters once by `Arc` identity, resident font bytes, colour tables, and state stacks, and refusing by name past the total. `pdf-font` and `pdf-colour` report sizes and never hold the account.
