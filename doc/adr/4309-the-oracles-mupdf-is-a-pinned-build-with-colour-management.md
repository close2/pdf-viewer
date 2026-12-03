# 4309 — The oracle's `mupdf` is a pinned build with colour management

Session 2469. Status: **accepted**. Context: `doc/questions/A1613` (the owner's choice), ADR 4273
(the lists read on a `mupdf` without colour management), ADR 4264 (pages that turned with this
machine's references), ADR 0852 (the notebook's references: poppler, `mupdf` 1.28.0), ADR 2728
(a third-party input pinned by hash and kept out of the tree).

**The decision.** The oracle walk draws `mupdf` with `mupdf` 1.28.0 built from its release source
with its bundled `lcms2mt`, in user space, and never with the distribution's `mupdf-tools`. This
VM's Debian `mupdf` 1.25.1 is built without colour management; on it `mupdf` and `ghostscript`
part on every page that takes §10.3's ICC route, and the consensus that held nine pages
contradicted was those two agreeing on that route (ADR 4273). The owner chose a pinned build over
reading the lists on the package (A1613, option 2).

**How it is made.** `tools/build-mupdf.sh` is the whole recipe, the way `tools/fetch-gwg.sh` is the
Ghent suite's: it downloads `mupdf-1.28.0-source.tar.gz` from mupdf.com's release archive, refuses
it unless its SHA-256 is `21c7f064903154f1c3a7458bee81f130fc36f9b5147ea13328f9980e02d2dea2` — the
digest mupdf.com's release table publishes beside it (its SHA-1 there is
`49da04a9af5f061e5f9c19d2a7accbca5944f5a7`) — unpacks it into a directory emptied first, and runs
`make build=release USE_SYSTEM_LCMS2=no HAVE_X11=no HAVE_GLUT=no HAVE_GL=no install-apps` with its
prefix under the build's root. It then asks the new `mutool` the walk's own question and fails if
the build prints "ICC support is not available". No root, no system package, and no byte of the
source or the build in the tree.

**Where it is.** The root is `tools/places.sh`'s `PDF_VIEWER_MUPDF`, a directory on the slow disk
that file defines; the program is its `install/bin/mutool`. `tools/places.sh` is the one place
that says where, and no record names a path for it.

**How the walk finds it: one setting, printed.** `pdfref`'s `Reference::program_path` returns
`PDFREF_MUTOOL` for `mupdf` when it is set, and the bare `mutool` (`PATH`'s) otherwise. Every place
that runs `mutool` as a reference goes through it: the renders and the version line
(`Reference`), the text extractor (`Extractor::MuPdfText`), `save_round_trip`'s witness and
`foreign_corpus`'s `mutool show`. `tools/state.sh` and `tools/batch.sh` export
`PDFREF_MUTOOL` as `$PDF_VIEWER_MUPDF/install/bin/mutool` unless the caller set it, so every walk
they run draws on the pinned build. The walk prints the setting
beside each reference's version, and **refuses to start** when the `mutool` it would draw with
prints the no-colour-management warning: a walk on such a build would spend forty minutes to
report the nine pages as moved by the reference. `READ_AGAINST` names `mutool version 1.28.0`.

**The probe.** `mutool` 1.28.0 refuses `draw -o /dev/null` ("Output format could not be
determined") before it makes the context in which a build without colour management warns, so the
probe names its format, `-F png`; it then makes the context and fails only at opening `/dev/null`.

**Rejected.** *`PATH` order* (putting the build's `bin` first): which `mutool` a run drew on would
be a property of the shell that started it, invisible in the walk's output. *The distribution's
package*: the owner installs packages, and A1613 chose the pinned build. *A newer release* (1.28.1
is published): the lists were last read on 1.28.0 on the notebook (ADR 0852), and the point is to
read them against that build's arithmetic; moving the pin is its own decision.

**Cost.** One build of about seven minutes per machine, re-run when the pin moves; a machine that
has not run it is told so by the walk's first line rather than by a page.
