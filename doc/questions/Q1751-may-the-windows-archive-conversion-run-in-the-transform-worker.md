# Q1751 — May a window's PDF/A conversion run in the transform suite's confined worker?

Source: review 2500, finding `2500-W01`; CLAUDE.md principle 3; ADRs 1954 and 2140; finding
2307-S01; Q1743.
Status: **open**. It is answered when
`A1751-may-the-windows-archive-conversion-run-in-the-transform-worker.md` exists beside this file.

## Why it needs the owner

ADR 1954 put the window's conversion to ISO 19005 on a thread of the window's own process, and
had the confined window offer none, because the confined window's process reads no document. ADR
2140 later built `quorra-transform-worker`, which runs this same plan for the command line by
default and prints a note when `--in-process` takes it out. The window never moved onto it. So
the heaviest reading of a hostile document this program does (two validations, every remedy, a
possible second conversion, up to five passes) runs unconfined, with no stop, in the process that
holds the person's other documents. Review 2500 found nine sites on that path that a small file
can make hang or abort the window. ADR 1954 is the owner's decision as recorded, and changing where
the work runs changes what a window offers, so the owner decides.

## Options

1. **The worker, in every window.** The window starts the worker through the transport, as the
   command line does, with its outputs held in memory behind the broker's fence. The confined
   window then offers the conversion too. A missing worker is said aloud, and the conversion runs
   in process only where the person accepts that sentence. Each window runs one conversion at a
   time, with a stop that ends the worker.
2. **Keep the thread, bound it.** The conversion stays in process under Q1743's work allowance and
   a single-conversion guard. It is simpler, but the allowance has to reach every remedy and the
   validator, and an abort in a remedy still takes the window down.
3. **Keep ADR 1954 as it is**, and fix the nine sites one by one.

## Recommendation

Option 1. The worker and its broker exist and are the command line's default; the window would
gain the confinement and a stop that the command line already has, and the confined window would
gain a feature it refuses today.
