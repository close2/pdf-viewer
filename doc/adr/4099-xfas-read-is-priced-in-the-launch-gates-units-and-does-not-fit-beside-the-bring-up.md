# 4099 — XFA's read is priced in the launch gate's units, and on the worst form it does not fit beside the bring-up

Session 2416. Status: **accepted** as the measurement the round that wires XFA's merge onto the
launch path stands on. Nothing is wired. Supersedes ADR 3918's two launch claims: that page one
"affords" the read and merge, which was weighed on warm time alone and no memory, and that "up to
53 ms is about what `CLAUDE.md` already allows device bring-up", an allowance `CLAUDE.md` does not
state. ADR 3918's measurement of the merge alone (0.10 ms median, 6.17 worst) stands. Review 2391's
findings Y09 and Y20. Context: `CLAUDE.md` principle 2; ADRs 0910, 1544, 1902, 2667, 3957, 4055;
`doc/checks/launch-path.toml` and its machine file's `bring_up_ms`; `doc/todo/78` section 6.
Cites no clause.

**The read's own cost is cut by ADR 4107**, which restates sections 2 and 3's figures for the read in the
example's unit: about a third less anonymous memory on `xfa_dhl_shipment` and a sixth fewer instructions.
ADR 4211 takes a further quarter of the instructions, the tokenizer's, and leaves the memory where it was.

**Its open question is closed by ADRs 4119 and 4120**: the probe is the gate's `PDFVIEWER_LAUNCH_XFA_READ`, re-run on
the gate's children after the cuts, and the read stays off the launch path until a page one reads it.

## 1. The instrument

The launch gate's own children (`crates/viewer-ui/tests/launch_path.rs`), run by hand with a probe
that is not committed: in `phase_first_page`, a thread started beside the document thread that reads
the file, opens it and calls `pdf_model::xfa::merged`, joined after the frame's clock, its start and
end printed as two more milestones of ADR 1544's timeline. The patch and the driver are the
appendix. Each round of the driver runs, per document and per arm (without the thread, with it),
interleaved:

- the memory child, `first-page-device-first+small-pages`: the figure is the gate's
  `peak_anon_mib`, the anonymous high-water less the device's own (ADRs 0910, 2667, 3957), that is
  `(peak_kib - mapped_kib) - (device_peak_kib - device_mapped_kib)` of the child's line;
- the first-page child, after the gate's own drop of the document's pages (`dd oflag=nocache`;
  `fincore` read 0 bytes resident before every cold child).

Two sittings of nine rounds on 2026-11-30, one-minute loads 14 to 27, release build of `c67a9733a`
plus the probe. The thread opens a second `Document` of its own, so its figure carries a second copy
of the file's bytes (1.0 MiB for `xfa_dhl_shipment`, 2.9 for `xfa_filled_imm1344e`) that a wired
read sharing the open would not; `PDF20_AN001-BPC.pdf`, which states no XFA, is the control.

## 2. Memory (Y09)

`peak_anon_mib`, MiB, 18 children an arm; the added figure is each sitting's median difference:

| document | without the read | with it | added | band by the file's rule, with it |
|---|---|---|---|---|
| `xfa_dhl_shipment` | 1.96 .. 3.05 | 28.75 .. 30.40 | 26.4, 27.1 | 25.5 .. 33.5 |
| `xfa_filled_imm1344e` | 1.74 .. 2.98 | 18.30 .. 23.33 | 19.4, 19.6 | 16.0 .. 26.0 |
| `xfa_issue13679` | 1.50 .. 3.25 | 17.42 .. 19.39 | 16.2, 16.3 | 15.5 .. 21.5 |
| `xfa_bug1718740` | 1.71 .. 3.15 | 12.93 .. 16.43 | 12.4, 13.0 | 11.5 .. 18.5 |
| `PDF20_AN001-BPC` (control) | 5.19 .. 7.11 | 5.08 .. 6.46 | 0.06, 0.01 | — |

The read multiplies page one's allocation by six to eleven. A `/NeedsRendering` row carries the band
in the last column (`launch-path.toml`'s `*_anon_mib` rule: the observed range widened by a tenth of
the value each side, rounded outwards to half a mebibyte). `xfa_filled_imm1344e` is already a gate
row (`doc/pdf.js`, committed), banded 1.0 .. 3.0 because nothing reads its XFA, so **the wiring
round restates that row's `peak_anon_mib` by the rule from its own children**, which this table puts
near 16.0 .. 26.0. No row was added: `xfa_dhl_shipment` and the other two are Bugzilla attachments
pdf.js itself only links (`.link`), with no licence stated, fetched by round 2009 (`doc/todo/78` section 1)
and never committed. The example `xfa_merge_cost` now prints the same unit (anonymous high-water
above what was allocated before the read); its `--only merge` read 26.1 to 27.9 MiB above `--only
open` on `xfa_dhl_shipment`, five processes, agreeing with the gate's children.

## 3. Time (Y20)

Cold, on one timeline per child, milliseconds from the phase's start; the bring-up runs in the same
child beside the open, as in the gate's first-page phase:

| document | read span, fastest / median | its end less the device's, median (range) | children where it ends after the device |
|---|---|---|---|
| `xfa_dhl_shipment` | 68.9 / 73.8, 71.0 / 96.4 | +11.1 (−3.0 .. +66.1), +14.1 (−15.7 .. +47.0) | 16 of 18 |
| `xfa_filled_imm1344e` | 51.5 / 63.3, 49.2 / 82.3 | −8.3 (−22.4 .. −3.2), −4.4 (−24.6 .. +36.4) | 3 of 18 |
| `xfa_issue13679` | 49.1 / 57.0, 47.7 / 59.7 | −6.9, −18.7 | 2 of 18 |
| `xfa_bug1718740` | 37.6 / 44.2, 38.2 / 57.1 | −22.6, −35.0 | 0 of 18 |

The machine's `bring_up_ms` band is 43.9 .. 65.3. The fastest cold read of `xfa_dhl_shipment` (68.9 ms)
is above its ceiling, and in 16 children of 18 it ended after the device was up. So **"the read runs
beside the bring-up" does not hold for the worst form held**: there page one waits for the read,
by about 11 to 14 ms at the median, before the layout, which is not priced, starts. On the other
three forms it ended before the device in most children. Cold is not what makes it so: the example's
own file read was 2.6 to 6.0 ms cold against 0.9 to 2.5 warm on `xfa_dhl_shipment`. The read is
decoding and parsing packets. ADR 3918's 53 ms was a warm figure on a quieter machine. In this run the
same work took 69 ms and more. Whether the thread slowed the first frame was not separable from the
load: the fastest of nine `first_page_ms` moved by −8 to +11 ms across the two sittings, and the
control moved by as much.

## 4. The decision

- No `/NeedsRendering` page one is wired on these figures as ADR 3918 planned it. The wiring round
  owes three things. It restates `xfa_filled_imm1344e`'s `peak_anon_mib` by the rule, with an ADR
  stating the read's share. It prints the read's span on ADR 1544's timeline, as this probe does,
  for that row. And it says, against `bring_up_ms`'s band and not against `CLAUDE.md`, what page one
  waits for on a form whose read outlasts the device.
- The read's own cost, the packets decoded and parsed and the template read, is the lever, not the
  merge. It is a matter for the round that builds the layout, and it is measured, not argued.

## Appendix: the probe and the driver

The probe, applied to `crates/viewer-ui/tests/launch_path.rs` at `c67a9733a` and reverted after the
runs; the test binary is then built as the launch gate builds it (`cargo test --release -p viewer-ui
--test launch_path --no-run`, after the two workers' `--release` builds):

```diff
diff --git a/crates/viewer-ui/tests/launch_path.rs b/crates/viewer-ui/tests/launch_path.rs
index 9ee64fe3e..7d53c76af 100644
--- a/crates/viewer-ui/tests/launch_path.rs
+++ b/crates/viewer-ui/tests/launch_path.rs
@@ -1235,6 +1235,21 @@ fn phase_first_page(device_first: bool) {
         let peak = peak_resident_kib();
         (backend, mapped, peak)
     });
+    // PROBE r2416 (not for commit): XFA's read and merge on a thread of its own, beside the open.
+    let xfa_read = std::env::var_os("PDFVIEWER_LAUNCH_XFA_READ").map(|_| {
+        let path = path.clone();
+        std::thread::spawn(move || {
+            let started = Instant::now();
+            let outcome = std::fs::read(&path)
+                .ok()
+                .and_then(|bytes| pdf_syntax::Document::open(bytes).ok())
+                .map(|document| {
+                    pdf_model::xfa::merged(&document)
+                        .map(|merged| merged.map(|form| form.len()).map_err(|e| e.to_string()))
+                });
+            (started, Instant::now(), format!("{outcome:?}").replace(' ', "_"))
+        })
+    });
     let workers = Arc::new(KeptWorkers::default());
     let supplied = Arc::clone(&workers);
     let opening = std::thread::spawn(move || {
@@ -1295,6 +1310,16 @@ fn phase_first_page(device_first: bool) {
     };
     let since = |instant: Instant| instant.duration_since(began).as_secs_f64() * 1e3;
     let requested = since(asked);
+    let xfa_fields: Vec<(&str, String)> = xfa_read
+        .and_then(|thread| thread.join().ok())
+        .map(|(started, ended, outcome)| {
+            vec![
+                ("xfa_began_ms", format!("{:.3}", since(started))),
+                ("xfa_ended_ms", format!("{:.3}", since(ended))),
+                ("xfa_outcome", outcome),
+            ]
+        })
+        .unwrap_or_default();
     // Joined after the clock has stopped, so that it is a line on the timeline and never part of
     // the figure; the answer is handed over as the window hands it over.
     let prepared = preparing
@@ -1344,6 +1369,7 @@ fn phase_first_page(device_first: bool) {
         ("mapped_kib", or_absent(mapped_resident_kib())),
         ("peak_kib", or_absent(peak_resident_kib())),
     ];
+    fields.extend(xfa_fields);
     if let Some((mapped, peak)) = device_alone {
         fields.push(("device_mapped_kib", or_absent(mapped)));
         fields.push(("device_peak_kib", or_absent(peak)));
```

One round of the driver, for each document `$doc` and each arm (`x` empty, or
`PDFVIEWER_LAUNCH_XFA_READ=1`), with `$bin` the test binary and `$CAL` the check file's calibration
document:

```sh
env -u DISPLAY -u WAYLAND_DISPLAY -u RAYON_NUM_THREADS PDFVIEWER_LAUNCH_CALIBRATION=$CAL $x \
    PDFVIEWER_LAUNCH_PHASE=first-page-device-first+small-pages PDFVIEWER_LAUNCH_DOCUMENT=$doc \
    $bin --exact launch_probe --nocapture --test-threads=1          # the memory child
dd if=/dev/null of=$doc oflag=nocache conv=notrunc,fdatasync count=0  # the gate's drop
fincore --bytes --noheadings --output RES $doc                        # 0, or the child is not cold
env -u DISPLAY -u WAYLAND_DISPLAY -u RAYON_NUM_THREADS PDFVIEWER_LAUNCH_CALIBRATION=$CAL $x \
    PDFVIEWER_LAUNCH_SPAWNED_NS=$(date +%s%N) \
    PDFVIEWER_LAUNCH_PHASE=first-page PDFVIEWER_LAUNCH_DOCUMENT=$doc \
    $bin --exact launch_probe --nocapture --test-threads=1          # the cold timeline child
```

The documents were copies on the build directory's disk, as the gate's are (`cache_directory`), so
that the drop reaches them.
