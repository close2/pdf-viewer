# Q2312 — Which level answers a print loss once `quorra-print` takes the restriction list?

Source: round 2811; ADR 6637's first consequence; ADRs 4337 (point 5) and 4797 (point 3); RFC 0017 §4.2.
Status: **open** — answered when `A2312-which-level-answers-a-print-loss-under-quorra-prints-restriction-list.md` exists beside this file.

## What was found

ADR 6637 put one restriction grammar in every tool (`pdf_model::restriction::read_levels`: a bare
level, or `operation:level` pairs). `quorra-print` (`crates/print-windows/src/bin/quorra-print/options.rs`)
still takes one level, and that one level answers two different things: Table 22's bits 3 and 12
(`restrict` in `crates/print-windows/src/job/steps.rs` sets `print` and `printfaithfully` to it) and
ADR 4337 point 5's *losses* — an annotation a printed page would leave out (`decide` there, through
`print_job::job::decide`).

ADR 4337 point 5 says the four levels decide a loss; it does not say **which operation's** level. A
loss is not one of Table 22's subjects: it is not something the document asserts over its reader, and
ADR 6637 leaves the list unbuilt for exactly that reason. The windows already answered it their own
way: ADR 4797 gave a loss an act of its own, `--print-losses=refuse|ask|warn|print`
(`viewer_host::printing::PrintLosses`, the restrictions menu's `Act::PrintingWithLosses`), whose words
run in `--links=`'s direction.

## Why it needs the owner

Which level holds a job that would print a page missing a mark is the owner's printing rule (RFC 0017
§0: "be extra careful that what we print is correct"), and each choice below changes what a silent
job does under a list a person already writes for the windows.

## The question

Under `--restrictions=print:off,...`, what decides a loss?

- **(a) A key of its own**, `losses:<level>`, beside the thirteen operations and accepted only by
  `quorra-print`; a bare level sets it with the rest, as today; absent from a list, it keeps the silent
  job's default, **refuse** (ADR 4337 point 5). The windows' `--print-losses=` stays where it is.
- **(b) The `print` operation's level**: a loss rides on bit 3, and `print:off` prints a page missing
  a mark.
- **(c) The `printfaithfully` operation's level**: a loss is an unfaithful print, so bit 12's level
  answers it.

**Recommendation: (a).** A loss is the reader's own protection, not the document's restriction, and
(b) and (c) would let a list written to lift a document's `/P` bits also lift the guard against the
pdfium defect ADR 4337 exists for. (a) keeps both answers separate, as the windows already keep them.

**Meanwhile** `quorra-print` takes one level, as ADR 6637 left it; a pair is refused there as any
word it does not know is. Nothing was built for this.
