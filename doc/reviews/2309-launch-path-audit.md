# Review 2309: the launch path against "nothing eager"

Round 2309 is a read-only audit of main at `71bc0ea6d`. It built nothing, ran no gate and took no clock.
The evidence comes from four places:

- reading the code;
- the band files, and `git log` of them;
- the launch logs earlier rounds and the post-merge train left under `~/scratch/agent/`;
- `git log -p` of the crates on the path.

The findings are in [`2309-launch-path-audit/findings.json`](2309-launch-path-audit/findings.json),
in 2038's shape. Each one names the measurement a fix round takes first and the deferral that fixes it.

## Summary

There are ten findings: two high, five medium and three low. The two high findings are about the gate, not
about the path:

- **2309-P01.** The clock half of the launch gate has not been judged at any merge since rounds
  stopped having a merge round. The train runs the counted half only, and `tools/state.sh`'s own
  comment still says the merge judges the clocks.
- **2309-P02.** That is how the script worker's first run doubled and sat outside its band for
  about nine days without being judged.

On the path itself, very little has crept in since 2026-11-01. The sound, video and poster work is lazy
by construction. The eager work that page one does not need is older:

- `Chrome::new` sits in front of the window chain (2309-P05).
- The panel's lists are taken on the UI thread before page one's render is asked for (2309-P06).

Both sit in the span that no banded figure covers (2309-P04).

## 1. Page one's path, traced

`quorra.rs` `main`, in order:

1. `arguments()`. It reads no configuration file, no recent-files list and no directory. It stats a
   path only for a flag that was typed.
2. `Hearing::of_a_playing_window()`. This was added on 2026-11-20 and is **P07**.
3. `Loading::start`, which opens the document and anticipates page one on a thread of its own
   (ADRs 1531, 1855).
4. `spawn_instancing`, which starts the driver loader on a second thread (ADR 0185).
5. `Chrome::new()`, which parses the chrome's faces on the main thread. This is **P05**.
6. `App::new`. It builds only fields: the media, trust-list and clipboard state are `None`, empty, or
   one channel.
7. `EventLoop::new`, then `resumed` brings up the window, the surface and the device.
8. `take_the_opening` joins the document thread and starts the preparation thread (the outline and
   the page tree, ADR 1543). It then handles `Event::Opened`, whose `gather` takes the panel's lists
   (**P06**).
9. The first `Resize` arranges the page, raises `/PV`, and, where a sound helper was found, scans for
   posters (**P08**). It then asks for the render.
10. The first present, then `Command::Presented`. Scripts, signatures and rich media all come after it.

The following were cleared:

- The system-font enumeration (`substitute.rs`) is behind a `OnceLock` and runs only for an
  unembedded font outside the standard 14.
- `Pages::new` uses `/Count` and does not walk the tree.
- The outline and `page_indices` are filled by the preparation thread.
- AccessKit is attached after the launch timeline closes.
- No script worker starts before the frame, which the gate counts.
- `quorra-confined` spawns the one `pdf-view-worker` page one needs and starts with `chrome: None`.

The preparation thread runs beside page one's draw on purpose (ADR 1543), and the first-page child
contains it.

`PageLabels::read` is deliberate and counted, but it is linear in the label ranges rather than in what
page one needs (**P09**).

## 2. What crept in since 2026-11-01

A Sonnet census read `git log -p` over `viewer-ui`, `viewer-host`, `viewer-core`, `viewer-device`,
`render-raster` and `viewer-confined`, and I checked the rows that matter against the tree. Every
addition that runs before the first present:

| commit | what runs at launch | page one needs it | cost |
|---|---|---|---|
| 7c9c86077, e3fa90ccd (11-20, 11-23) | the sound-helper lookup on the main thread (P07) | no | a few system calls |
| 220b3bd4f, e3fa90ccd | `Command::PlaysHere` and `ShowsVideoHere` before the open | no | tiny |
| 8282c75d6 (11-19) | one more act level in `Restrictions` | no | tiny |
| e5ca55b4c (11-11) | a fifth `Command::Recipient(None)` | no; files are read only for typed words | tiny |
| ba27005fe, ff71d8d91 (11-16, 11-17) | one channel and a clone for the trusted lists | no | tiny |
| 294976f42, 64fda3d6d, 627826201 (11-24) | empty media fields in `App::new`, and `media_window::screens` in `resumed` | no | tiny |
| 6178b03f3 (11-13) | `DisplayLink::on`, which answers `Unavailable` on Linux | no | tiny on Linux; unmeasured on macOS |
| 79d0c6c45 (11-12), 627826201 (11-24) | `/PV` raised for page one's annotations; with a helper, the poster scan (P08) | `/PV` yes; posters no | linear in annotations |
| 00cfa7b6c (11-20) | a `ViewState` clone per first read, and the structure deferred | yes | a net saving |
| f18a2604e (11-24) | the repair sentences after page one's read | no | tiny |
| 122d99520 (11-18) | the `/Collection` lookup at the open | only for a portfolio | tiny, except for a portfolio |
| d94ef46b3, cdbea7234, 790ff4e5a (11-25 to 11-28) | `needs_finishing` per page; extra device frames for a CMYK, `/TR` or press page | yes, for correctness | a few tests, except on such pages |

Rounds 2276, 2288 and 2298 each hit launch misses inside the counted half: instruction counts, which
the gate does judge. This census found no new file read, process or thread on the path.

## 3. `script_first_run_ms`: a regression to find

The band `1.23 .. 1.92` was taken on 2026-11-09 at `775142862` (`bands.sh retake`, readings 1.458 to
1.593). The judged figure is the quickest of nine first-page children. Its readings over time:

| when | tree | quickest of nine | judged |
|---|---|---|---|
| 2026-11-17 | r2049, at `7f6511ab3` | 1.460 and 1.595 | in band |
| 2026-11-18 02:13 | r2068, at about `373e7eb6a` | 1.590 | in band |
| 2026-11-26 | r2265 control (main) | 3.703 | declined for load |
| 2026-11-26 | r2265 switch | 2.713 | declined for load |
| 2026-11-28 | r2302 | 2.811 | **outside** |

The counted half prints three per-child readings. These are not banded and are not a quickest of
nine, so they cannot be compared with the band, but they mark the step:

- On 11-17 and 11-18, the second and third children read 1.8 to 2.4 ms.
- In every train log from `20261120-0453-fcd1d05b` on, they read 2.8 to 5.8 ms.

`script_spawn_ms` did not move with it. That points at the worker's first run, not at process start.

**Verdict.** This is a regression to be found, not a band to re-take. The bisect range is
**`373e7eb6a..fcd1d05b`**, 65 commits.

**The prime suspect is `dcb4b71ca`** (2026-11-18). It makes every realm's `bridge::install` parse and
evaluate the 83-line `matrix2d.js`, inside the exchange that `first_run` times. This hypothesis is
untested. The other commits in the range that touch the worker's dependency closure are clippy-form
and doc changes (`64eac98ba`, `892aa21ff`), or `pdf-sandbox` clock work that the worker does not call.

The competing explanation is the machine. It was rebooted on 2026-11-19 and gained zram swap the same
day, both inside the window. The flat spawn figure argues against it but does not rule it out.

P02 gives the first measurement: two worker builds, alternated in one clock hold. It also gives the
lazy `Matrix2D` that fixes the step if the bisect confirms the suspect.

## 4. The gate against principle 2's figures

| principle 2's figure | measured | finding |
|---|---|---|
| cold open | the open on a document whose pages were dropped; also counted (instructions, bytes, calls) | judged at no merge (P01) |
| time to first page, warm and cold | the headless child: open, anticipate, device, draw | no merge judges it (P01); the window stages are outside it (P04); the shader cache is warm (P10) |
| page turn | `turn_path`, under the train's clock walk | — |
| memory high-water | `peak_anon_mib` and `open_anon_mib`, counted | — |
| cold bring-up | `new_headless` in a process that did nothing else | the shader cache is warm (P10); judged at no merge (P01) |
| the script stage | clocks only | no counted figure (P03), which is why P02 went unseen |

## 5. Fix groups, in order

- **G1: P02.** Bisect, then the lazy `Matrix2D` or a band re-taken by the owner's rule.
- **G2: P01, P03, P04, P10.** The gate judges its clocks somewhere, counts the worker's first run, has
  a quorra window row, and prints the uncached first frame. G2 comes before G3, so that G3's deferrals
  are measured by it.
- **G3: P05, P06, P07, P08.** The window thread's deferrals: chrome faces off the main thread, the
  panel's lists after the present, the helper lookup after `Loading::start`, posters after the present.
- **G4: P09.** Page one's label by a descent of the number tree.

## 6. Read and not read

**Read:**

- `quorra.rs`'s `main`, `take_the_opening`, `gather` and `take_the_lists`;
- `Chrome::new`, `Hearing`, `visibility_of`, `PageLabels::read` and the open's `around_shared`;
- the bridge's `install` and `matrix2d`, and `OpenCost` and its measurement;
- launch_path's figure table and its script stage;
- `state.sh`'s launch section and the train script;
- the band files and their history;
- ADRs 2282 and 2283 on the shader cache;
- the launch logs of r2049, r2068, r2265 and r2302, and the train's 23 launch logs.

**Not read:**

- `pdf-view-worker`'s own start-up;
- `pdf-syntax`, `pdf-model` and `pdf-render` below page one's interpretation, which the counted figures
  already hold;
- macOS's `DisplayLink`;
- whether `Overlays::of` reaches the chrome on a plain first frame beyond the uses listed in P05;
- ADRs 1831, 1902, 2664 and 2667 in full: their rules appear in launch_path's comments, which were read.
