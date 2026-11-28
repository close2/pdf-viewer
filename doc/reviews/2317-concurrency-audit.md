# 2317 — A concurrency audit: threads, locks, channels and nested parallelism

Round 2317, read-only, on main at `6485f55b4`. It audits how the tree's threads meet: every rayon
region and thread pool, every lock and file lock, every channel between threads and processes, the
shared statics and atomics, and what a window's event thread waits for. The findings, in 2038's
schema with a severity, a failing test and a fix group, are in
[`2317-concurrency-audit/findings.json`](2317-concurrency-audit/findings.json): 10 findings, 2
high, 2 medium, 6 low. Nothing was fixed, and no `cargo` command ran.

## Method

- **Four censuses**: the parallel regions were listed here by `grep` (314 sites, of which about 90
  are outside tests and examples); locks, channels and shared state went to three Sonnet
  subagents, one each, asked for file:line and the verbatim lines. Every flag that became a finding
  was re-read here; flags that did not survive the re-reading are listed under *Not filed*.
- **Evidence is by reading** the code and the rayon-core 1.13.0 source the lock file pins. C01's
  chain is the one the code admits; that it is the chain behind ADR 3912's overflow is a hypothesis
  its failing test is written to settle.
- Earlier audits (2307 to 2313) were checked for overlap. 2313 read `MAX_ABANDONED`'s documented
  refusal; C07 is the race in front of it, which that review did not consider.

## 1. Nested parallelism

**Pools and stacks.** Three processes build rayon's global pool with a stated 2 MiB stack
(`RASTERISING_STACK`): `viewer-confined`'s worker (`worker.rs:205`), `pdf-vfs`'s worker
(`serve.rs:231`) and `quorra-transform-worker` (`:149`). Every other process — the unconfined
windows, the tests, the corpus walks, `safedocs` — takes rayon's default, which is the standard
library's spawned-thread default (2 MiB, or `RUST_MIN_STACK`). The script realm is a named thread of
16 MiB (`REALM_STACK`). Two test-only pools exist (`strips.rs:1868`, `:1927`; `dispatch.rs:1056`).

**What bounds the depth, and why it does not hold on a pool thread.** `MAX_FORM_DEPTH` (64) is a
bound on stack, argued in `content.rs:117-140`: a level costs at most about 9 KiB, so 64 levels and
the 30 KiB beneath them fit under half of a 2 MiB thread. That argument counts *one* interpretation
per stack. A rayon thread that waits on a nested region does not block: rayon-core's
`wait_until_cold` runs `find_work`, which takes any job of its own deque, another worker's, or the
injector, and executes it on top of the waiting frame. Where the interpretation itself runs on a
pool thread, every nested region inside it is a point where a whole second interpretation can be
stacked above the first, and that one can do the same; nothing bounds the number of levels but the
number of queued outer jobs. The nested regions reached from inside an interpretation are
`divide/pipeline.rs`'s `hear`, which calls `rayon::yield_now()` deliberately (its comment names "a
corpus sweep reading pages on the pool" as the caller), the image decoders' `par_chunks` and
`beside`'s `in_place_scope` (`image/dispatch.rs:1013`, `convert.rs`, `combine.rs`, `unpack.rs`),
the transparency grid (`transparency/into_parent.rs:258`), and render-cpu's strip passes after it.

**Where an interpretation runs on a pool thread**: `pdf-transform`'s render plan (`render.rs:630`,
one page per item, inside `quorra-transform-worker`'s 2 MiB pool), the corpus walks' outer
`par_iter` over documents (`pdf-vfs/tests/read_corpus.rs:1485`, `corpus-classes/src/lib.rs:325`,
`tools/safedocs/src/survey.rs:91`), and the tests that render over a `par_iter`. The viewer's own
render thread, the confined viewer worker's main thread and its drawer are not pool threads: from
those a nested region blocks rather than steals, and `worker.rs:66-70` is right for them. Its
sentence that "the interpretation … runs on the process's main thread" is copied by reference into
`quorra-transform-worker`, where it is not so. **C01.**

**ADR 3912's chain**, as the code admits it: `examine(A)` on a pool thread → `renders` → `produce`
→ `pdf_transform::apply` → `render` → `job.page` → the interpreter → a nested region (an image's
`par_chunks`, a transparency grid, `hear`'s `yield_now` on a page of 1 MiB or more) → rayon runs
`examine(B)` on the same stack → … The read-ahead changes which documents are queued when, which is
why the overflow follows a scheduling change and not a document.

## 2. Locks

No `.lock().unwrap()` outside tests; poisoning is recovered with `PoisonError::into_inner` nearly
everywhere, and where it is swallowed (`pdf-font`'s memos, `confined-transport/link.rs`) the cost is
a cache miss. No two locks were found taken in opposite orders. The one file lock is the test
support's GPU lock (`File::try_lock` with the ticket queue); its in-process `HELD` mutex is held
through the queue's wait, which only threads that would wait for the lock anyway can meet.

A guard held across a blocking call that matters: `Canceller::reap` holds the worker's mutex across
`child.wait()`, and `cancel`/`kill` take the same mutex (**C02**); `pdf-vfs`'s `Confined` holds its
host's mutex across the whole exchange, and `canceller()` takes it (**C03**). Deliberate and
documented, not filed: `pdf-sandbox`'s one connection serialises decodes (`lib.rs:475`); the script
realm's mutex across `recv` serialises one realm's requests, and its asker is `Nobody` or the
worker's wire, never a window; `pdf-script-worker`'s state mutex across a conversation is reached
from one thread.

## 3. Channels and workers

Every channel is std `mpsc`, unbounded except the video's `sync_channel(3)`. Release builds abort on
panic (`Cargo.toml:762`), so a thread's panic there ends the process; dev, test and fuzz builds
unwind, and there a panic that leaves a waiter waiting is a hang where a failure was owed. Two
waiters keep their own sender alive and so never see the producer's death (**C05**, **C06**);
`loading.rs`'s `Ended` drop guard is the construction both lack. The confined host's reads have no
deadline by decision (`host.rs:572-576`) and rely on the canceller, which is what C02 and C03 break.
The windowed host holds every command while its worker is busy (**C10**).

## 4. Shared state

No `static mut`. About a hundred non-`SeqCst` atomics: counters, tickets, and flags whose data
travels by a channel or a lock; no flag was found publishing a buffer, and no load-then-store used as
a lock except `ABANDONED` (**C07**). Process-wide caches key on content, name or path, never on an
object number, so no cross-document collision was found; one memo grows with every name a document
states (**C09**). Per-document caches (objects, decoded streams, fonts, masks) are outside this
audit's question except where they are shared between threads, and there they are behind one lock
each, documented.

## 5. The window's thread

Every wait the window's thread makes on the opening is bounded by `WARN` or `GLIMPSE_AFTER`
(`loading.rs:111-135`). What it can still wait on without bound is a join at drop: the device's
render thread (`renderer.rs:366`) and the video thread (`viewer-host/video.rs:1444`), each of which
can be inside a device wait with no timeout (**C04**). The confined preparation thread is **C08**.

## Not filed

- `viewer-device/renderer/window.rs:507-509`: a render thread that has ended is not told from an
  empty channel. Documented as a decision, and in release a thread's end is a panic, which aborts.
- `pdf-script-worker/client.rs`'s state mutex across a conversation, the script realm's mutex across
  `recv`: single-threaded by construction (section 2).
- `confined-transport/link.rs`'s `ASKING` across a blocking `recvmsg`: worker-side, and a worker is
  killable from the host.
- The accessibility bridge's `Relaxed` pending flag: the requests travel by the bridge's own lock;
  a stale flag delays a request to the next one.
- `pdf-font`'s `LOADED`/`STYLES` duplicates from a read outside the lock: bounded by the thread
  count, and the census did not show a byte bound is owed here rather than in the font budget.
- The subagent's flag that pointer moves pile up in the confined window: only a click in measuring
  mode is held as a point; commands are C10.

## Not read

`pdf-fuse`, `viewer-accessibility`'s bus thread, `viewer-ffi`'s session threads beyond their spawn
sites, `tools/pdfref`, and `submit.rs`/`archiving.rs`'s discarded join handles (the census flags an
`outstanding` count that a panicking job never lowers, in unwind builds only; not re-read here).
