# Q1613 — Does the oracle's mupdf need colour management?

Source: round 2459 (`doc/history/2459-the-oracles-held-pages-read-on-this-machines-references.md`),
ADRs 4264 and 4273, ADR 0852 (the references the held lists were read against).
Status: **open** — answered when `A1613-does-the-oracles-mupdf-need-colour-management.md` exists beside this file.

## Why it needs the owner

The oracle's corpus walk (`crates/pdf-model/tests/oracle.rs`) judges our rendering by the consensus of
three references: poppler, mupdf and ghostscript. Its held lists were written on the notebook against
mupdf 1.28.0. This VM has Debian's `mupdf-tools 1.25.1+ds1-6+deb13u1`, which is built **without ICC
support**: every `mutool draw` prints "warning: ICC support is not available", and `mutool -v` does not
show it. Round 2459 found that nine of the fourteen pages that moved had been judged by mupdf and
ghostscript agreeing on §10.3's ICC route. Without colour management that pair no longer agrees, so
those pages now read *ambiguous* instead of contradicted or agreeing (ADR 4273). The walk now prints
"without ICC support" beside the version, so the loss is visible, but the oracle has in effect two
references wherever a page's colour goes through an ICC profile.

The references are evidence, never the truth (principle 5). This question is only how much evidence
the oracle should have on this machine. System packages are the owner's to install, and the choice
changes what every later oracle verdict rests on.

## Options

1. **A mupdf with colour management, installed by the owner** — for example a Debian build from a
   newer suite, if one is built with lcms2, or an upstream package. The held lists would then be
   re-read once against it.
2. **A user-space build under `~/scratch`**, pinned to the notebook's mupdf 1.28.0 and built with its
   bundled lcms2mt, the way veraPDF 1.30.3 is pinned. The walk would name its path, and the held lists
   would read against the same references they were written on.
3. **Keep the ICC-less mupdf.** ADR 4273's placements stand, and pages whose colour goes through §10.3
   are judged by poppler and ghostscript alone.

## Recommendation

Option 2. It gives back the third reference's ICC reading, and it matches the version the held lists
were written against, so a version change and a build flag stop being mixed together as they were in
rounds 2457 and 2459. It needs no system package, but it does change what the oracle rests on, so it
waits for the owner's word. Until then the oracle lane goes on under option 3.
