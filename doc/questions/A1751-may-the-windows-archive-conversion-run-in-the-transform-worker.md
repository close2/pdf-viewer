Status: complete
Given: 2026-12-03, in conversation — transcribed by the round
Owes: move the GUI window's PDF/A archive conversion onto `quorra-transform-worker` through the broker transport in every window (enabling it in the confined window too, one conversion at a time per window with a stop that terminates the worker, and falling back to in-process only if the worker is missing and the user explicitly accepts that warning), updating ADR 1954 and closing finding 2500-W01

> Q1751: agreed

Reading: Option 1 is chosen. Run the window's PDF/A conversion in `quorra-transform-worker` behind the broker's fence in every window, giving the GUI the confinement and cancellation the CLI already has and enabling PDF/A conversion in the confined window. If the worker binary is missing, state so explicitly and run in process only if the user accepts.
