# 3959 — The load ceiling counts the cores this process may run on

Session 2347. Status: **accepted**. Context: review 2346 finding Q02; ADR 0916 (one runnable task
per physical core is where contention starts); ADR 1226.

Both clock gates set their load ceiling at the count of distinct `(physical_package_id,
core_id)` pairs over every CPU `sysfs` lists. The server VM lists 48 vCPUs, each its own core,
while this user's slice runs on CPUs 0-31 (`Cpus_allowed_list`, `cpuset.cpus.effective`,
`nproc` all read 32). The ceiling was therefore 48. That is half again above the CPUs a child can
be scheduled on, and it is the regime ADR 0916 measured as a 43% slower warm open. The launch gate
declined no figure for load in a week of trains. The machine's band fingerprint already said 32
processors, so the gate's two readings of the machine disagreed.

The cores counted are now the CPUs in the process's affinity mask (`/proc/self/status`'s
`Cpus_allowed_list`, which a cgroup `cpuset` and a `taskset` both narrow), each core counted once
however many of its threads are in the set. The count is never more than
`std::thread::available_parallelism`, which also reads a `cpu.max` quota. On the server VM that
makes the ceiling 32. On the notebook, with every CPU allowed, it stays at twelve. The code is
shared in `tools/conformance/test-support/physical_cores.rs`.

What this does not settle: the load average is the whole machine's, so other users' tasks on CPUs
32-47 still count toward it. That errs toward declining a figure, never toward judging one taken
under contention. Test: `physical_cores::tests::the_cores_counted_are_no_more_than_the_cpus_this_process_may_run_on`.
