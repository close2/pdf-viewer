# 3934 — The script stage's first run is counted, beside its clock

Session 2322. Status: **implemented.** Context: review 2309 (finding P03), ADRs 1620, 2666, 2944, 3933.

## The gap

The launch gate counts the open (`open_kinstructions`) and the first frame (`frame_kinstructions`) under
callgrind, figures no machine can move. The script stage had only clocks, `script_spawn_ms` and
`script_first_run_ms`, and the clock half was judged at no merge (review 2309, P01). So when the first run's work
more than doubled (ADR 3933), nothing that is read at every run saw it for nine days.

## Where it cannot be counted

The obvious count is the worker itself under callgrind. It does not run there. The worker confines itself before
it reads anything, and under valgrind the confinement fails: valgrind does not handle Landlock's system calls
(it reports system call 444 as unhandled), and it keeps descriptors of its own above the `RLIMIT_NOFILE` the
worker lowers to, so the worker's `setrlimit` is refused and it exits with no greeting. Its `RLIMIT_FSIZE` of
zero would also stop callgrind writing its profile. A worker built to skip its confinement when counted is a
program no window starts, and a path past the confinement in a confined program is the thing not to have.

## The decision

The first run is made by a program of its own, `pdf-script-worker`'s example `script_first_run`, and counted
there. It opens the document, hands its view state a runner (`HereRunner`) and runs RFC 0008 section 6.5's open
sequence (`ViewState::run_open_scripts`, which a viewer calls at its first present), so the same first trigger is
raised. The runner builds the `Request` as the worker's host does (`Request::of`, at a fixed moment so that the count
is not a function of the date), and makes its first run in one function, `the_script_stage_s_first_run`, never
inlined: the realm constructed under `Budget::FIELD_EVENT` with the bridge installed, and the run — what the worker's
`answer` does with it. `launch_path` runs the example under callgrind with `--toggle-collect` on that function, so
collection is on inside it alone, and the figure is what it executes in the example's own object, as ADR 2666
counts the others; the whole collected total, the C library's allocation under it included, is printed beside it.

What is left out, and stays the clocks': the process's start, its confinement, the greeting, and the frames both
ways. That is the part a source change in the realm does not move.

**Not a phase of the launch gate's own test binary.** That was built first, and it moved the figures beside it:
linking the engine into the test binary doubled its `.data.rel.ro` (410 032 to 824 456 bytes), which the dynamic
loader writes at every start and which `smaps_rollup` counts as anonymous, so every row's `open_anon_mib` rose by
about 0.4 MiB and five rows read past their bands in one run. A count that shifts the memory figures of every row
is an instrument in the measurement. The example costs the gate's build line `--example script_first_run`
(`tools/state.sh`, `tools/batch.sh`, `tools/bands.sh`); without it the count is printed `NOT COUNTED`, as a missing
`valgrind` is.

The example says how many runs it made and whether the first finished. A row banded on a first run that ran none,
or did not finish, is a complaint, because it would count less and read as a win (trap 16).

**The band** is `opt_demo.pdf`'s, where the clock is banded, by the counted figures' rule (the observed range
widened by one per cent each side, rounded outwards); every other row is `none`, as its clock is. The readings are
in the check file beside the band.
