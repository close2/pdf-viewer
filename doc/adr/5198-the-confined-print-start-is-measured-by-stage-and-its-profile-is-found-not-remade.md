# 5198 — The confined print's start is measured by stage, and its profile is found, not remade

Session 2624. Status: **accepted and built** (`confined::StartTimes`, `Confined::start_times`, the
report's `worker` object, `abi::confine::container_sid` and `profile_exists`). Principle 2; RFC
0017 section 4.4; `doc/todo/35`'s printer item 3; ADRs 5157, 5159.

## Context

Record 2619 saw a confined dry run of one page take about 6 s on the two-core Windows 11 notebook
(i7-3540M) where the in-process one was instant, and nothing said where the time went. A print's
start is latency the person who pressed print waits through.

## Measured

`--report json` now carries `worker`: `profile_us` (the container's profile made or found),
`created_us` (the process created suspended, put in its job object and resumed, the profile
included), `hello_us` (resumed to its hello: the program loaded, its policy and token read back)
and `served_us` (the job, its calls into the print system answered by the broker). One page, a
dry run, `form-in-form-without-resources.pdf`, wall time from PowerShell:

| on the notebook | profile | created | hello | served | wall | in-process wall |
|---|---|---|---|---|---|---|
| before: warm, three runs | 15–18 ms | 21–26 ms | 8–9 ms | 18–23 ms | 83–84 ms | 41–43 ms |
| after: warm, four runs | 0.8–1.1 ms | 6.5–6.7 ms | 6.5–7.0 ms | 17–18 ms | 54–55 ms | 33–40 ms |
| a copy run for the first time | 1.1 ms | 655 ms | 11 ms | 20 ms | 755 ms | — |

- **What was ours**: `CreateAppContainerProfile` was asked every job and answered
  `ERROR_ALREADY_EXISTS` after 15 to 18 ms. The SID is now derived from the name (a hash, no
  system state), and `GetAppContainerFolderPath` answers whether the profile exists — on the
  notebook it answered `0x80070002` for a name never made and after `DeleteAppContainerProfile`,
  and the folder once made — so the profile is made only where it is missing. The start's
  overhead over the in-process job fell from about 42 ms to about 21 ms.
- **What is not ours**: the first run of a program copied outside Microsoft Defender's exclusions
  spends 0.65 to 0.8 s in `CreateProcessW` of the worker (`created`), and `quorra-print` itself
  1.3 to 1.4 s before its first line, the same with or without a container — the antivirus
  reading a new 19 MB image once. A copy inside the exclusions started cold in 264 ms. Record
  2619's 6 s was such a first run of freshly linked programs, on a cold cache; it does not recur.
- CI's numbers are its own run's `worker start` lines (the confinement step prints three).

## Decision

1. The profile is found before it is made, as above.
2. The stages stay in the report, so a regression is legible as its stage. No gate holds them yet:
   a band needs CI's spread first, which the next CI runs give.
