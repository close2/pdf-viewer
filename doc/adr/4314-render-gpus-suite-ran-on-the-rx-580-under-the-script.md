# 4314 — render-gpu's suite ran on the RX 580 under the script

Session 2486. Status: **accepted**. Context: ADR 2675 (the scripted run each hardware suite owed after
the card's resets), ADR 2668 (`tools/hang-capture.sh`), ADR 0004 (hardware and software adapters agree
byte for byte, so goldens are shared), ADR 4317 (vello's hold); audit findings 2479-K02 and 2479-K14.
It cites no clause and moves no ledger row.

## 1. The suite, in parallel

`cargo nextest archive -p render-gpu` was built outside any lock, then run as
`tools/hang-capture.sh --command --no-radv-debug --wall 300 … -- cargo nextest run --archive-file …`:
RADV, `RADV_DEBUG` unset (trap 318: hang mode serialises every submission and would be a second
change to the run), every test process's hold on the script's private lock, nextest's own
parallelism. The shared lock was held 33 s, the run itself 21 s.

- **49 of 50 passed, 1 skipped; no hang.** The kernel's log since the run began has no entry; no hang
  marker was left; `vulkaninfo --summary` on RADV exited 0 afterwards.
- `tools/gpu-holds.sh` on the run's `holds.log`: 49 holds, all `vello-device`, longest 4 005 ms,
  total 20 453 ms, longest wait 19 928 ms (the processes queueing on the private lock among
  themselves, which is the serialisation ADR 2675 asks for).
- The one failure is `hardware_and_software_adapters_agree_exactly`, and it is the script's
  environment, not the card: the script names only the radeon ICD, so the test's software adapter
  does not exist ("no software Vulkan adapter").

## 2. ADR 0004 on Polaris (2479-K14)

The same test alone, under the same script, with `VK_ICD_FILENAMES` naming the radeon and the lavapipe
ICDs (one process, so nothing of its own contends; the script held the shared lock 2 s): **passed**,
and not vacuously — the test prints when its "hardware" adapter is a software one, and it printed
nothing. So `test_scenes::basic` drawn by vello on the RX 580 (RADV) and on lavapipe agrees byte for
byte: ADR 0004's claim holds on a second vendor. It remains one scene.

Its early return where the default adapter is software is unchanged; making a vacuous run fail on a
machine with a card is left to a round that can say how a test knows the machine has one.
