#!/usr/bin/env bash
# Builds the `mupdf` the oracle's held lists are read against: 1.28.0 with its bundled `lcms2mt`,
# in user space, pinned by hash (ADR 4309).
#
# The oracle walk (`crates/pdf-model/tests/oracle.rs`) triangulates against poppler, mupdf and
# ghostscript, and nine of its pages are convicted by mupdf and ghostscript both carrying out
# §10.3's ICC route. A distribution's `mupdf-tools` may be built without colour management —
# Debian's 1.25.1 is, and prints "ICC support is not available" on every draw — and then that pair
# parts on every ICC-based page (ADR 4273). So the walk draws on this build, named by
# `PDFREF_MUTOOL`, never on whichever `mutool` comes first on `PATH`; the owner chose it in
# `doc/questions/A1613`. No byte of the source or of the build is tracked here.
#
#   tools/build-mupdf.sh                      # fetch (or reuse the download), verify, build, install
#   PDF_VIEWER_MUPDF=<dir> tools/build-mupdf.sh   # build somewhere else
#
# Under `$PDF_VIEWER_MUPDF` (`tools/places.sh`): `download/` keeps the verified tarball, `src/` the
# unpacked source (made afresh, empty, on each run), and `install/bin/mutool` is what the walk runs.
# The X11 and OpenGL viewers are not built: the walk needs `mutool` alone.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=tools/places.sh
. "$here/places.sh"

version=1.28.0
name=mupdf-$version-source
# mupdf.com's own release table publishes this SHA-256 beside the tarball.
want=21c7f064903154f1c3a7458bee81f130fc36f9b5147ea13328f9980e02d2dea2
url=https://casper.mupdf.com/downloads/archive/$name.tar.gz

mkdir -p "$PDF_VIEWER_MUPDF/download"
tarball=$PDF_VIEWER_MUPDF/download/$name.tar.gz
if [ ! -f "$tarball" ] || [ "$(sha256sum "$tarball" | cut -d' ' -f1)" != "$want" ]; then
    printf 'build-mupdf: downloading %s\n' "$url" >&2
    curl --fail --location --silent --show-error -o "$tarball.download" "$url"
    mv "$tarball.download" "$tarball"
fi
got=$(sha256sum "$tarball" | cut -d' ' -f1)
if [ "$got" != "$want" ]; then
    printf 'build-mupdf: %s has SHA-256 %s, and the pin is %s; refusing to build it\n' \
        "$tarball" "$got" "$want" >&2
    exit 1
fi

# A fresh, empty directory for the source each time, so that nothing a previous build left behind
# is built into this one.
rm -rf "$PDF_VIEWER_MUPDF/src"
mkdir "$PDF_VIEWER_MUPDF/src"
tar -xzf "$tarball" -C "$PDF_VIEWER_MUPDF/src"

# `lcms2mt` is the default (`USE_SYSTEM_LCMS2 ?= no` in `Makethird`), and is what gives the build
# colour management; it is named here so that a later default cannot take it away unseen.
make -C "$PDF_VIEWER_MUPDF/src/$name" -j8 \
    build=release USE_SYSTEM_LCMS2=no HAVE_X11=no HAVE_GLUT=no HAVE_GL=no \
    prefix="$PDF_VIEWER_MUPDF/install" install-apps

mutool=$PDF_VIEWER_MUPDF/install/bin/mutool
"$mutool" -v
# The check the walk makes: a build without colour management warns as its context is made.
if "$mutool" draw -F png -o /dev/null /dev/null 2>&1 | grep -q 'ICC support is not available'; then
    printf 'build-mupdf: %s was built without colour management\n' "$mutool" >&2
    exit 1
fi
printf 'build-mupdf: %s, with colour management; the walk finds it as PDFREF_MUTOOL\n' "$mutool"
