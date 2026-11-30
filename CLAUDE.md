# Project: PDF Viewer

A PDF viewer in Rust, targeting Acrobat-class fidelity, with the goal of being the
noticeably fastest PDF viewer available — and clean enough to be taught from.

> **New here?** Run `tools/round.sh <kind>`: it prints what a round reads, in order.
> `doc/HANDOVER.md` is the index for any file that list did not give you, and
> `doc/state-of-play.md` is what the program already does.

**This file holds the principles and nothing that a command can print** — a fact that can be
counted is written down as the command that counts it, and `tools/state.sh` is that command. Where
a number appears below it is the standard's, not ours.

| moved out of this file | now in | opened when |
|---|---|---|
| the stack table, and why `rustybuzz` is not in it | [`doc/stack.md`](doc/stack.md) | you are choosing or questioning a dependency |
| the working agreements, the machine, the agent user, the display | [`doc/environment.md`](doc/environment.md) | you are about to run something |
| the ratification of each exclusion and each authoring-line amendment: date, question and answer, ADR pointers, reopening trigger, construction | [`doc/scope-ratifications.md`](doc/scope-ratifications.md) | you are about to declare a clause out of scope, touch an exclusion or an amendment, or ask what a construction on the near side is |

## The machine: the server VM (`quorra@agents`)

Development moved from the owner's notebook to this VM on 2026-11-03, and `doc/environment.md`
describes this VM: the agent user, the display, the walks, the locks, `sccache` and measuring. This
section is the short form of its machine facts; where the two disagree about the machine, **this
section is the machine**, and the disagreement is a defect in that file.

- **Repository**: `github.com/close2/pdf-viewer`, checked out at `~/pdf-viewer`, user `quorra`. Push
  is over the SSH deploy key `~/.ssh/id_ed25519`; GitHub rejects force-pushes on protected history.
  Commits and tags are **unsigned** (`commit.gpgsign = false`) — never enable signing. CI:
  `gh run list -R close2/pdf-viewer`, `gh run view <id> -R close2/pdf-viewer --log-failed`.
- **The GPU is shared, and the code that uses it holds the lock — for the device work only.** A
  physical AMD Radeon RX 580 (Polaris, RADV, `/dev/dri/renderD128`) is shared with a second agent
  user (`spacescuffle`), serialised on an exclusive `flock` of `/run/lock/gpu.lock` behind a ticket
  queue in `/run/lock/gpu.queue`: `with-gpu-lock` and the code's own lock (`gpu_lock.rs`, ADR 3093)
  each write a ticket there and take the `flock` only once theirs is the earliest live one, so
  waiters are served in arrival order — and a bare `flock` of the file jumps that queue, which is
  why nothing here takes one. The device is
  selected with `WGPU_BACKEND=vulkan VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/radeon_icd.json`, and
  software Vulkan with `WGPU_BACKEND=vulkan VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json`.
  **Both halves are needed** (ADR 2663): an ICD path naming no file leaves Vulkan without a driver,
  and wgpu then falls back to OpenGL on the hardware card without a word — so a "software" run
  without `WGPU_BACKEND=vulkan` is a hardware run, and the adapter a gate prints is the record of
  which device it drew on, never the environment it was given.
  wgpu picks the hardware adapter when none is pinned, so an unpinned GPU run counts as hardware.
  **Use the device, and hold it briefly.** Stated by the project owner on 2026-11-03: "please use
  the GPU, do not try to avoid it! All other processes on this server need it maybe a few percent
  of the time. Just give other processes a chance to get a short slot between you tasks. (I.e.
  don't block the GPU for hours). the other processes do the same. So it is possible (but probably
  even unlikely) that you might have to wait a few seconds for a GPU task, but do not avoid using
  the GPU."
  And, of rounds that held the lock for an hour and more around builds, gates and suites, on the same
  day: "yes! fix this. the other process was starved and only locked the GPU when it really needed
  it!" So **the code locks the device section**: `raster_gpu`'s section hook, which the tests and
  the clock gates install (`tools/conformance/test-support/gpu_lock_hook.rs`), takes the lock for a
  hardware device's life, from bring-up to drop — on this card another process's allocation while a
  job is in flight corrupts the job and can reset the card, so a device's allocations are device work
  too (ADR 2675) — and a clock gate holds it around a child's device section and
  starts its clock inside it (ADR 2664); the file is `PDF_VIEWER_GPU_LOCK` in `tools/places.sh`.
  **A shell never wraps a build, a gate or a suite** in `with-gpu-lock`; `with-gpu-lock <command>`
  is for a one-off command that is itself only device work and holds no lock of its own (a
  `vulkaninfo`, an example that brings the device up). A run that waited seconds for the lock is
  still a reading, and nothing moves to the software adapter to avoid the device;
  `PDF_VIEWER_GPU_LOCK_LOG=<file>` makes every hold a line, and `tools/gpu-holds.sh <file>` sums them.
- **Processor and memory**: CPUs `0-31` of one EPYC socket, NUMA node 0, in slice
  `user-1001.slice`; the slice itself is `Delegate=no`, and the delegation is the user manager's
  (`user@1001.service`, `Delegate=yes` over the `cpu`, `memory` and `pids` controllers). Memory is
  a hard `memory.max` of 70 GiB with no `memory.high` below it (`MemoryHigh=infinity`), and swap is
  allowed up to 16 GiB (`memory.swap.max`) on a 32 GiB zram device — so a walk past the cap first
  slows into compressed swap, which takes memory to hold, and is then killed. Read them, never
  remember them: `systemctl show user-1001.slice -p Delegate -p MemoryHigh -p MemoryMax -p
  MemorySwapMax`, `systemctl show user@1001.service -p Delegate -p DelegateControllers`,
  `cat /proc/swaps` and `cat /sys/block/zram0/disksize`.
- **Storage — hot builds on the fast disk, everything large and cold under `~/scratch`.** Both disks
  carry a per-user quota (`quota -s` is the check; `df` shows the whole filesystem). `/` is NVMe, and
  this user's share of it (350 GiB hard) holds the checkout, the worktrees and the build directories
  (`tools/places.sh`'s `PDF_VIEWER_FAST`, default `~/fast`), and `sccache` (`~/.cache/sccache`, 50 GiB
  cap): a build is many small random writes, which the slow disk serves worst. `~/scratch`
  (`/scratch/quorra`, a single rotating SMR disk, 1.2 TiB hard) holds corpora and the corpus cache, fuzz
  corpora, census and conversion outputs, logs, arms exports, the orchestration's files
  (`~/scratch/agent`) and `~/scratch/handover`. A build directory past 100 GiB is pruned between rounds.
  Linking is `clang` + `mold` (`~/.cargo/config.toml`).

## Non-negotiable principles

These are stated by the project owner and override convenience, velocity, and any
default habit. When a suggestion conflicts with one of these, say so explicitly rather
than quietly compromising.

### 1. Quality first — no shortcuts

- No placeholder implementations, no `todo!()` left in merged code, no "we'll fix it
  later" paths. If something cannot be done properly now, it is not started now.
- No silent error swallowing. Every error is typed, propagated, and handled somewhere
  deliberate. No `unwrap()` outside tests and provably-infallible cases (and then with a
  comment naming why it cannot fail).
- Every public item documented, with `#![warn(missing_docs)]` enforced.
- `clippy::pedantic` clean. Warnings are errors in CI.
- If a shortcut is genuinely the right call, it is documented as a deliberate decision
  with its cost written down — never taken silently.

### 2. Fast — including startup

- Performance is a feature owned from day one, not an optimization phase later.
- Parallelism (rayon) and GPU offload (quorra, `render-raster`, on wgpu; vello's `render-gpu`
  is the cross-backend comparison) are used wherever they genuinely help.
- "Genuinely" is decided by measurement, never by assumption. For an interactive viewer,
  *latency* usually matters more than throughput — a parallel path that improves
  throughput while worsening time-to-first-page is a regression.
- Perf gates run at every merge: cold open, time-to-first-page, page-turn latency, memory
  high-water (`launch_path` and `turn_path`, `doc/todo/02` §2). A regression fails the gate.
- Remember where the time actually goes: parsing, xref resolution, and font loading
  usually dominate time-to-first-page — not rasterization.

#### Startup time is a first-class requirement

Launch latency is what a user judges the program by before it has rendered anything, and
it is the easiest thing to lose gradually to unnoticed initialisation. Rules:

- **Nothing eager.** Anything not needed to show page one is deferred until first use
  (`OnceLock`, not startup). No system font enumeration unless page one names a font it does
  not embed, no full page-tree walk unless page one needs it, no configuration or recent-file
  scanning, no thumbnail generation on the launch path.
- **No parsed data at startup.** The Arlington-generated tables are compiled-in `static`
  data, so the object model costs zero parse time at launch. Any future data resource
  follows the same rule.
- **Incremental parsing.** Opening a document reads the trailer and the objects page one
  needs — not the whole file — and defers what page one does not need: a 500-page document
  must reach its first page no slower than a 5-page one.
- **Page one goes to the GPU by default, and GPU bring-up is therefore on the critical path
  by choice.** Stated by the project owner: drawing the first page on the graphics device is
  what is wanted, so showing page one from the processor while the device initialises on
  another thread is *not* the rule here. The obligation that follows: **creating the device and
  compiling the pipelines is now part of time-to-first-page, so it is a number to measure and to
  keep small** — tens to hundreds of milliseconds of it are the driver's, which is exactly why
  it may not be left unmeasured. Three requirements follow:

  - **The graphics library must return a usable device before it is warm.** Shaders
    compile in the background and the first frames go through whatever is ready; a
    library that blocks until every pipeline exists has put the driver's worst case in
    front of the first page.
  - **Nothing on the launch path waits for warmth.** No `wait_until_warm` before the
    first present, no probe frame, no pipeline pre-compilation "to be safe".
  - **Cold bring-up is its own gate**, separate from time-to-first-page, so that a
    regression in the driver, the adapter selection or the shader set is legible as
    itself rather than as a slower page.

  **The CPU backend keeps its other two jobs, and takes page one only where it is
  predicted the faster lane.** It is the correctness oracle — the whole cross-backend
  comparison rests on it — and it draws a frame the graphics device refuses (a coverage or
  budget refusal, not a swapchain state), reported out loud. It is not a way to hide the
  device's bring-up: the device comes up whatever page one costs, so a processor frame drawn
  only to cover that wait is the unnecessary work this rule exists to prevent. **Where the page
  itself is past what a frame was budgeted to be, the faster lane draws it, page one included.**
  Stated by the project owner on 2026-10-12: "yes, you are allowed to print the first frame on
  the CPU instead of the GPU. (The limitation was just to avoid 'unnecessary' work and assumed
  that the only reason to draw on the CPU was to avoid the cost of setting up the GPU
  pipeline)". The device draws every frame it is predicted to draw inside the warning bound,
  and past it the lane with the smaller prediction draws, said out loud in the title and on the
  terminal (ADR 1831, `doc/questions/A393`).
- **No heavy runtime.** No async runtime unless something genuinely requires one; a
  thread pool for rasterisation is not a reason to pull in one.
- Cold-start and time-to-first-page are gates with numbers attached, measured with a cold
  page cache; `doc/checks/launch-path.toml` holds the band on each.

### 3. Secure from the start

- Untrusted input never reaches unsafe code. `#![forbid(unsafe_code)]` on every crate
  that touches PDF bytes; this is compiler-enforced, not a convention.
- Multi-process sandbox: renderer runs unprivileged under seccomp-BPF + Landlock, with no
  filesystem and no network access. **It may be *given* things, and that is not the same
  sentence**: the broker — which already opens the document and passes it across as a descriptor
  — may answer a description the renderer sends with a resource it opened itself. The renderer's
  system-call set does not change, no host may change it, and the renderer can still name no path.
  Every such port is off by default and turned on by a host, never by a document. Stated by the
  project owner, who answered `doc/questions/Q24` with "yes, take the suggested wording"
  (`doc/questions/A24`, `doc/todo/59`).
- Memory safety is not enough. Explicit memory and time budgets guard against
  decompression bombs, xref cycles, and pathological content — Rust does not prevent
  resource exhaustion.
- Fuzzing from the first parser commit. Every crasher found becomes a permanent
  regression test.
- Any C dependency (notably JBIG2 / JPEG2000, both historically severe attack surfaces)
  must be isolated in the sandboxed process and justified in writing. **One exception is named**:
  TLS for a transmission a person allowed — `ring`, the provider under `rustls`, runs in the
  unconfined host, with the URL's host checked before it enters the TLS stack — until a pure-Rust
  provider is stable, and revisited then (`doc/questions/A130`, ADR 1327).

#### A document's restrictions are the reader's to set, and they have levels

Stated by the project owner. This is about the permissions a *document* asserts over the
person reading it — Table 22's `/P` flags, §12.8.2.2's `/DocMDP`, §12.8.6's usage rights —
and not about the sandbox, which is the opposite direction and is not negotiable.

- **They are low priority**, and **it shall always be possible to turn them off.** A
  restriction a reader cannot switch off is a restriction imposed on the reader by somebody
  else's file, and this program is the reader's.
- **The finished product has four levels**: `off`, `on`, *ask before the operation*, and
  *warn before the operation*, and the interface that offers them is in scope to build.
- **The shape they attach to is settled.** Whenever a restriction is implemented or
  touched, the *policy* is asked once, in a place a host can supply — not hard-coded as a
  refusal at the point of the operation, and not decided inside `pdf-model` where no host
  can reach it — so the four levels and their controls attach to that one place without
  revisiting the decision. A refusal that cannot become an "ask" is the thing to avoid.

### 4. Exemplary — a project others can learn from

The aim is for this codebase to be worth showing to students as an example of how to
build an application cleanly.

- Architecture is legible: clear layer boundaries, no circular dependencies, each crate
  with one stated responsibility.
- Names say what things are. Comments say *why*, never *what*.
- Every non-obvious decision gets an ADR in `doc/adr/` — the reasoning matters as much as
  the result.
- Prefer the clear construction over the clever one.

### 5. The specification is the only source of truth

Stated by the project owner, and absolute:

> Never use the other libraries as source of truth. The truth is the spec only. If we have
> the same results as the other libraries, we can assume that we understood the spec
> correctly — but if not, we don't try to match what the others do, we find out what the
> spec says.

poppler, mupdf, ghostscript, pdf.js and Acrobat are **evidence about our reading**, never
the definition of correct. The direction of inference runs one way: agreement raises
confidence that we understood the specification; disagreement is a question to take back to
the specification, never a target to move toward.

**An erratum the standard's working group agreed is the standard**: where one — published on
pdf-issues.pdfa.org, or recorded as agreed in `pdf-association/pdf-issues` — corrects a clause, the
corrected text governs and the printed text is recorded as retired (the owner, 2026-11-24; ADR 3581).

In practice:

- A test's expected value must be derivable from the specification, and its comment must
  say *from where*. "This is what poppler produces" is not a justification for anything.
- When another implementation disagrees, find the clause. Either we misread it, or they
  did, or it is genuinely unspecified — and those three have different consequences.
- Where the specification genuinely defines nothing (a `Text` annotation's icon is the
  standing example: §12.5.6.4 requires "predefined icon appearances for at least the
  following standard names" and states not one line of their artwork), say so plainly, make
  a deliberate choice, and document it *as a choice*. Presenting a de-facto convention as
  though it were derived is the failure mode this rule exists to prevent.
- **"The specification defines nothing here" is itself a claim about the specification, and
  it decays.** `DeviceCMYK` → RGB was recorded as a silence on §8.6.4.4's "the concentrations
  of these process colourants", while §10.4.2.5 defines that conversion outright and §10.4.2.1
  ranks it below §10.3's ICC route (trap 6). Before recording a silence, read the *titles*
  around the subject in `doc/md/`; it takes a minute.
- Curve-fitting to another renderer's output is forbidden outright. An implementation is
  correct for all valid PDFs or it is not correct; tuning constants until a corpus matches
  produces neither correctness nor knowledge.

#### What *done* means

**Every PDF that exists renders as its producer specified.** That is the target. It follows
from "Acrobat-class fidelity" at the top of this file, not from anything the standard
permits us to skip.

Scope is therefore stated the other way round from the usual: **everything is in scope
except a closed list of exclusions, decided once, each with a reason.** A clause may not be
declared out of scope after the fact because it turned out to be hard — that is the
corpus-going-quiet failure wearing better clothes.

In scope, without exclusions:

- **Clauses 7, 8, 9 and 11** — syntax, graphics, text, transparency. These decide whether a
  page is correct. Complete means complete, including encryption and every filter.
- **Clause 12, everything that displays** — every annotation subtype's appearance including
  synthesised ones, form field appearance construction, optional content, outlines,
  destinations, page labels.
- **What a reader does with an open document**: selecting its text, filling a field, adding an
  annotation or a markup. A viewer that can only look is not the target and never was.
- **Clause 10 where it applies to a screen**, and the standard decides which clauses those are
  rather than this file: **§10.6's halftones are inapplicable on the standard's own condition**,
  and **§10.5's transfer functions are in scope** — they decide what a screen shows, and a corpus
  document drew wrong while this entry called them inapplicable. Flatness and smoothness are
  **not** inapplicable either: §10.7.2 makes ignoring flatness an explicit permission, and
  §10.7.3 says "[e]ach output device may have internal limits" on smoothness — a clause that
  permits is a clause that has been read, and it is a stronger answer than one that does not
  apply. The reading, with the standard's words under each clause number, is
  `doc/todo/13-the-transfer-function.md` and §10.5's ledger row.

  **The lesson is the project owner's**: the restrictions in this file were drawn early, around
  the most important functionality, and they come off step by step as each is read against the
  standard rather than staying because they are written down. An entry here that says a clause
  does not apply is a *claim about the specification*, and it decays exactly the way a ledger
  row's does.
- **Clause 14** — output intents, and tagged PDF as far as accessibility needs it.
- **The normative annexes**: **D** (character sets and encodings), **E** (extending PDF), **F**
  (linearised PDF), **I** (versions and compatibility), **K** (XFA), **L** (structure element
  nesting), **O** (fragment identifiers) and **Q** (a method for determining transparency) — the
  ledger carries a row for each, because a requirement is a requirement wherever the standard
  prints it. The rest say *informative* on their own title line and state nothing. Annex O's
  `shall`s are addressed to "the PDF processor"; `tools/state.sh annex-o` counts where they
  stand, and `doc/todo/39` and ADR 0209 say what each of the remainder needs.

The exclusions, closed, each with its reason (the ratification of each — its date, its question and the owner's answer, its ADR pointers, the trigger that reopens it, and the construction behind each amendment — is in [`doc/scope-ratifications.md`](doc/scope-ratifications.md)):

- **Clause 13, the playing of video and the rendering of 3D artwork** — a media engine, not a rendering question. What a still page shows of a media object, the media file saved or handed to this machine's own player (`ask` by default, under *A document's restrictions are the reader's to set*), and **audio and video decoded and presented by this program** — decoded in a confined worker of its own started on first play, the host given samples and frames and never the document's bytes, video opened by the owner's `doc/questions/A1006` in RFC 0015 section 6's order with interlaced H.264 left on the hand-off by name — are in scope; rendering U3D or PRC artwork stays excluded, each until the trigger written beside its ratification is met.
- **JavaScript and script-driven form behaviour beyond this document and this viewer** — a script runs only as far as it reaches *this document's* field values and appearance properties and *this viewer's* state, in a confined worker of its own under a memory and a wall-clock budget, and only at the level the reader sets under *A document's restrictions are the reader's to set* (`off` by default). Every call that leaves the process, any effect that would mutate `pdf_syntax::Document`, ISO 21757-1's 3D API and XFA under Annex K stay excluded.
- **Authoring content from nothing** — we do not compose pages: no layout engine, no text-setting, no chart drawing, no "HTML to PDF". No clause whose subject is deciding what marks a page should contain falls on this project.

  **Assembling documents from existing documents is in scope**: splitting, merging, reordering, rotating, extracting and optimising operate on content some producer already specified, every content stream in their output is a producer's, and the writer this requires emits structure, never content.

  The boundary line that keeps the exclusion enforceable: **does the operation invent marks?**
  It is about the **provenance of the marks**, not about the operation of writing. Rotate does
  not invent (it writes an integer the producer's renderer already honours); a watermark stamp
  *does* (it composes new content over pages), which is why qpdf's `--overlay`/`--underlay` and
  Stirling's watermarking are **deliberately not in this suite** despite being conventional —
  taking them later must be its own argued amendment, not scope creep. Variable-text field
  appearances (`crates/pdf-model/src/variable_text.rs`) sit on this line, sanctioned by
  §12.7.4.3's own requirement. Four amendments, each ratified by the owner, place four
  constructions on the near side:
  - **A page composed solely of content the document already holds.** An archival conversion may *append a page* to carry what its target will not otherwise admit, where the alternative is losing that content outright; nothing may be put on it whose content did not come from the file. A page may also state what an archival conversion removed, in facts computed from the file and a fixed vocabulary naming the requirement and the loss; it carries no other text.
  - **A producer's own marks written onto a page the producer wrote** — **clause-driven relocation of producer-written appearance streams**: a clause requires the move and fixes the position, so the operators that place the marks decide nothing a reader sees; it **stops where the marks become this program's invention**, and the watermark, the redaction's overlay text (`/OverlayText`) and its fill (`/IC`) stay on the far side, while the producer's own `/RO` form is drawn over the region once its content is removed.
  - **A page photographed as this reader draws it, where no reader could read its text.** An archival conversion may replace a page's content with one image of the window's own rendering of it where an unembedded `Adobe-Identity` font left text that nothing in the file names, and only there, last in the owner's order and refused by name under the conditions the ratification document lists; it chooses no font and composes nothing, and it is carried as the named loss `text-as-image`.
  - **A page laid out by a producer's own XFA template.** Where a form's XFA template is not XFAF — Table 29's `/NeedsRendering` is true, or the template states grammar XFA 3.3 excludes from XFAF — the pages it generates, laid out by XFA 3.3's own layout and binding rules from the template and the document's own data, are on the near side: every mark is one the template names, a normative reference's layout algorithm stands where a clause's position would, nothing the template and its data do not state is placed, and a page so laid out is said to be generated. It is built after the ISO 32000-2 ledger rows reach their final states, in `doc/todo/78`'s order; until then a `/NeedsRendering` document shows the page its producer wrote for processors that decline, and says so. **XFA's static half is in scope** as it was, every mark still the AcroForm widget's, because the AcroForm of a conforming hybrid file *is* the form.

  What a *user* does to a document already open — an annotation added, a field filled — is not authoring, and it is written back by §7.5.6's incremental update: the new objects and a new cross-reference section appended, never a rewrite of what was there. The producer's bytes stay in the file, byte for byte, under whatever the user added.

  **`pdf_syntax::Document` stays immutable, and that is not a style preference.** An edit is a
  log beside the document rather than a change to it — the pattern `view.rs` already uses for
  §12.6.4's actions — so `interpret` remains a pure function of what the file says, what the
  viewer state is, and what the user did. The oracle's whole comparison rests on the first of
  those three being a function of the bytes alone, and an editor that mutated the document
  would cost it silently.

Revisit an exclusion by argument, never by attrition.

One honest limit on "as its producer specified": where the standard defines nothing — an
annotation icon's artwork, how a fractional page becomes a whole number of pixels — done
means a documented choice, not a match with anyone.

**ISO's own conformance clause is the floor, not the goal.** §6.3.2.1 lets any processor
choose which subsets it supports; that is what the standard owes a thumbnail generator, and
adopting it as our definition of done would hand the project an escape hatch. It stays useful
for one thing — **ranking**. §6.3.2.2 places three obligations on a rendering processor:
render the page contents as defined, respect the default or user-specified optional content
configuration (§8.11), and draw the appearance stream of every annotation whose flags call
for one (§12.5.3, §12.5.5). Where that ordering disagrees with the corpus's, the
specification's wins.

#### Two questions, two denominators

"Every PDF renders correctly" contains two claims, and conflating them is how a project comes
to treat a corpus as a specification:

| | asks | denominator | instrument |
|---|---|---|---|
| **Coverage** | which of the standard's requirements are implemented | the specification | the conformance ledger |
| **Robustness** | what share of the files that actually exist render correctly | the world | corpus + oracle |

Real files are malformed, truncated and written by twenty-year-old generators; the standard
describes *valid* files and says nothing about the rest. The corpus and the oracle are the only
instrument for the second question, and no amount of clause coverage answers it. Equally, a
corpus cannot rank a requirement no document exercises, and it declares success the moment the
last file goes green.

**Work is chosen from both, never one.** A session that ships code while leaving the clauses
it touched `unreviewed` has answered only the robustness question.

#### The specification appears in the code

- **Every item implementing a normative requirement cites its clause** — `ISO 32000-2
  §9.6.5.4` — in its doc comment, its module comment, or the comment above the block.
- **Quotation marks mean verbatim.** A load-bearing normative sentence goes in as a rustdoc
  blockquote, exact, under its clause number, so that the conformance checker can verify it
  against `doc/md/`. Anything less than verbatim is prose *without* quotation marks:
  paraphrase is fine and often clearer, paraphrase that claims to be a quote is not.
- **Quote the rule, cite the rest.** The load-bearing sentence, or an algorithm's steps, sit
  beside the code; the clause number carries the remainder. Copying the standard wholesale
  would drift from `doc/md/` and would bury the *why* comments principle 4 asks for.
- **Every clause a change touches leaves the conformance ledger non-`unreviewed`.** This
  binds new and modified code. The existing tree is retrofitted clause-family by
  clause-family as work reaches it, never as a separate marathon.

The ledger's format, statuses and checker are infrastructure and live in `doc/PLAN.md` §5a.

### On the tension between 2 and 4

The project owner has noted that speed and exemplary clarity partly conflict. They
conflict less than they appear to, and the resolution is a rule:

**An optimization must be justified by a benchmark and explained by a comment.**

Clean architecture at the top, optimized code in measured hot spots, with every
optimization carrying (a) the benchmark number that justifies it and (b) a comment
explaining what it buys and what it costs in readability. Optimized code that is
*explained* teaches more than naive code does — a student learns both the technique and
the discipline of proving it was needed. What is forbidden is unexplained cleverness and
speculative optimization of code nobody measured.

Where the conflict is real and unresolvable, clarity wins in cold paths, speed wins in
hot paths, and the choice is written down.

## Where knowledge lives

A rule about these documents, and it is the project owner's:

> **A fact that can be counted is not written down. What is written down is the command that
> counts it.**

It binds *derived* facts — counts, rates, gate results, "N of M", session numbers, dates. It
does not bind, at all, the things no command can produce: the principles above, the argument
for a decision, a trap, a clause reading. Those are the project's memory and they are why this
works; deleting one is the only unrecoverable mistake a round can make.

The sharpest consequence: **a round asked to measure something must not be able to read the
answer in a document.** A table of gate numbers is what lets a round write "unchanged" without
running anything. So the numbers are not in the instruction files — `tools/state.sh` prints
them — and session bookkeeping is one file per round under `doc/history/`, which no round reads
to do its work. ADR 0281 has the argument, ADR 0232 its predecessor.

**The same rule points the other way, at the prose beside the code: a comment carries the
current reason and nothing about how it got there.** A comment states why the code is as it is
*today* and cites by number the ADR that argued it; it does not say what the comment used to say,
which session changed it, or that an earlier reading was wrong. A retired sentence is deleted
rather than annotated, because when a correction is appended the first sentence a reader meets
is the retired one, and **the reading cost of a function becomes the history of that function**. The
four navigational documents — `doc/PLAN.md`, `doc/crate-map.md`, `doc/state-of-play.md`,
`doc/HANDOVER.md` — are written the same way, as *what is*. `tools/comment-history.py` sorts
what `grep -rE "hundred-and-|session" --include=*.rs crates tools` finds, and three gates
(`spelled_ordinals`, `round_numbers`, `ledger_notes` in `tools/conformance/tests/`) hold the
history at zero. What this does **not** bind: `doc/adr/`, `doc/history/` and `doc/reviews/` are
*records*, they keep their chronology, and rewriting one for tidiness is the single thing a
record may not have done to it. Nor does it bind a trap or a habit, each of which **is** an
incident with a rule attached — there the history is the lesson, and deleting it deletes the
reason anybody believes the rule. ADR 1023 states the rule, ADR 1005 §2 priced it, and
`doc/reviews/984-direction-and-boundaries.md` Finding 2 measured what it costs.
