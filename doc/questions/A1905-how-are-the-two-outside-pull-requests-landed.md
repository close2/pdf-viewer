Status: complete
Given: 2026-12-05, in conversation — transcribed by the round
Owes: rebase PR #3 (macOS Seatbelt confinement + `darwin-sandbox` + 20 ms polled physical-footprint ceiling, with its limits documented in its ADR) and PR #4 (Boa Promise job queue + unhandled rejection reporting) onto `main` preserving the contributor's authorship, resolve conflicts and renumber ADRs, gate on Linux and CI `macos-latest`, push to `main`, and close each PR on GitHub with a short thank-you comment naming the landing commits

> Q1905: 1) yes  2) agreed 3) agreed 4) yes

Reading: All four recommendations are accepted:
1. Outside contributions may be merged under Apache-2.0 section 5, with no separate contributor agreement.
2. Option (a): rebase the contributor's commits onto `main` preserving authorship, resolve conflicts (including ADR renumbering and recent script-engine changes), gate fully on Linux plus CI's `macos-latest` check for #3, and push to `main`.
3. Accept #3's partial macOS confinement (20 ms polled memory kill and Seatbelt `(deny default)` blocking filesystem/network) with its limits documented in its ADR.
4. Once each PR's work lands on `main`, close the PR on GitHub with a short thank-you comment naming the commits that landed it.
