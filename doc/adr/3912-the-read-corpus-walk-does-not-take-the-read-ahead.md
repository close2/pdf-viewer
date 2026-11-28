# 3912 — The read-corpus walk does not take the awkward-classes read-ahead

Session 2302. Status: **accepted**. Nothing is built: `crates/pdf-vfs/tests/read_corpus.rs` and
`corpus-classes` are unchanged.
Context: ADR 3898 ends: "the other walks that classify through `corpus_classes::population`
(`pdf-vfs`'s `read_corpus` among them) pay the same cold reads. The construction is theirs to take,
measured on their own run".

## Measured

Each run is one walk under `tools/bounded.sh --lock`, with four rayon threads. "Cold" means
`POSIX_FADV_DONTNEED` was applied to every root's sample inside the hold, just before the test ran.

| run | read-ahead | result | walk |
|---|---|---|---|
| cold, sample evicted before queueing | no | passed | 1 350.7 s |
| cold | no | passed | 1 088.3 s |
| warm, straight after a run | yes | passed | 875.4 s (population chosen in 12.3 s) |
| cold | yes | **died**: a rayon thread overflowed its stack | population chosen in 100.9 s |
| cold | yes | **died** the same way | population chosen in 114.5 s |

The answers (42 `vfs-read:` lines, minus the timings) are identical in every run that finished.

## Decision

The read-ahead is not taken here, for two reasons.

**The second run is not many times faster.** A warm run is 875 s against 1 088 s cold, so the walk
is 1.24 times faster at best. ADR 3898's walk was 45 times faster warm. Its time was the
classifier's cold reads, and this walk's time is its own work. Each of 1 166 documents is mounted
through the confined worker, and every file of RFC 0003's layout is listed, `stat`ed and read: 14 747
files and 1 228 MiB, with pages drawn and extracted on both sides of the comparison. That is where
the 875 s goes. The cold reads are at most the remaining 213 s, and reading the sample ahead costs
about 90 s of them.

**Two cold runs with the read-ahead died, and both without it passed.** Each time, a rayon thread
overflowed its stack after the population was chosen (`fatal runtime error: stack overflow`). No
backtrace names the document. The read-ahead's threads had finished by then, and the walk's code
path does not change. What changes is when each document reaches which thread. `render-cpu`'s
rasterisation runs its own `par_iter` inside the walk's outer `par_iter`. While a rayon thread waits
on nested work it can run another stolen job on top of its stack, so depth depends on scheduling.
That is a hypothesis this record does not prove. It is written down because a walk that can die
under a scheduling change is a robustness question of its own, and it belongs to the round that owns
the walk.

## Consequences

`read_corpus` stays as it was. Its own work is where a shorter walk would come from. The stack
overflow is reported by round 2302 as a finding for a round on `pdf-vfs`'s walk: reproduce it,
name the document, and bound the recursion or the nesting.
