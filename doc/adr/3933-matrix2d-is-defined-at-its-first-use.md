# 3933 — `Matrix2D` is defined at its first use, not at the realm's construction

Session 2322. Status: **implemented.** Context: review 2309 (finding P02), ADR 3010, ADR 1620; `CLAUDE.md`
principle 2 ("Nothing eager", and "a regression fails the gate").

## The regression

The launch gate's `script_first_run_ms` on `opt_demo.pdf` read about 1.6 ms inside its band (1.23 .. 1.92) until
2026-11-18 and 2.7 to 3.7 ms from 2026-11-20. Review 2309 named the range `373e7eb6a..fcd1d05b` and a suspect,
`dcb4b71ca`, which made every realm's `bridge::install` parse and evaluate `matrix2d.js` (ADR 3010); the machine
(a reboot and zram swap inside the same window) was the competing explanation.

The measurement has no clock in it. One program, built from each tree with the workspace's release profile,
constructs a realm under the worker's budget (`Budget::FIELD_EVENT`) and runs `0;` — `opt_demo.pdf`'s one
document-level script, and what `pdf-script-worker`'s `answer` does at a first run — under callgrind, three runs
of each, every three identical:

| tree | the realm and the run | of which `bridge::matrix2d` | whole process |
|---|---|---|---|
| `dcb4b71ca^` | 2 323 303 | — | 4 388 258 |
| `dcb4b71ca` | 5 413 616 | 3 091 747 | 7 499 003 |
| HEAD (`69ae222f4`) | 5 413 605 | 3 091 755 | 7 496 625 |
| HEAD with this change | 2 326 756 | — | 4 392 716 |

So the code moved, by 2.33 times, at `dcb4b71ca` and at no other commit of the range, and the machine is cleared:
the step is the 83-line script, whose parse and evaluation cost more than the whole of the rest of the realm.
The bisection ends at its first measurement.

## The decision

The global `Matrix2D` is a configurable accessor until it is first read or written. A read evaluates the script;
its function declaration then replaces the accessor with the binding an eager evaluation made (ECMA-262's
`CanDeclareGlobalFunction` admits a configurable property, and `CreateGlobalFunctionBinding` defines a writable,
enumerable, non-configurable data property over it), and the getter answers that binding. A write before any
read defines the data property with the written value, so the script is never evaluated over it, as a document's
own assignment replaced the eager definition. A document that never names `Matrix2D` pays one accessor's
definition: 3 453 instructions.

**What it costs.** Before its first use, `Object.getOwnPropertyDescriptor(this, 'Matrix2D')` answers an accessor
where it answered a data property. Nothing in the reference's example, or in any member ADR 3010 states, can see
the difference; a document that asks is answered truthfully. The script's 3.09 million instructions are paid by
the run that first names the object, and by no other.

**Rejected:** a native `Matrix2D` written in Rust. It would cost nothing at install either, but it replaces 83
lines of arithmetic a reader can check against §8.3.3 with several hundred lines of property plumbing, for a
saving the accessor already makes.

Tests: `pdf-script::matrix2d` (the binding after the first read, a write before it, and ADR 3010's members);
`pdf-script::matrix2d_reference_spec_audit`, unchanged. The counted figure that would have shown the step is
ADR 3934.
