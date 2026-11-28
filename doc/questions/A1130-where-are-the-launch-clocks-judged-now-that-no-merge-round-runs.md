Status: complete
Given: 2026-11-28, in conversation — transcribed by the round
Owes: set PDFVIEWER_LAUNCH_CLOCKS in the post-merge train inside its existing clock hold so launch wall-clock checks are judged at every merge (declining gracefully when machine load exceeds the ceiling)

> all others agreed (Q1130: Option 1)

Reading:
Option 1. Have the post-merge train set `PDFVIEWER_LAUNCH_CLOCKS` inside the clock hold it already takes so launch wall-clock regressions are caught at merge time across all crates (including unexpected ones such as the script worker), while declining gracefully as "not judged" when machine load exceeds the ceiling.
