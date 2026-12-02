#!/bin/sh
# Build offline, test-only inputs for fetching an indirect CRL's signer (ADR 4247): a signed PAdES
# document with no DSS whose signer's one distribution point is an indirect list, that list, the
# root's list its CA names, and the list signer's certificate as a "certs-only" CMS message.
set -eu

if [ "$#" -ne 1 ]; then
  echo "usage: $0 NEW_OUTPUT_DIRECTORY" >&2
  exit 2
fi
out=$1
if [ -e "$out" ]; then
  echo "refusing to use existing output directory: $out" >&2
  exit 2
fi
mkdir -p "$(dirname "$out")"
mkdir -- "$out"
out=$(cd "$out" && pwd)
script_dir=$(cd "$(dirname "$0")" && pwd)
workdir=$(mktemp -d "${TMPDIR:-/tmp}/fetched-crl-signer.XXXXXX")
cleanup() { rm -rf "$workdir"; }
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
cd "$workdir"

python3 -I "$script_dir/hierarchy.py"
cat ca.pem root.pem > chain.pem
python3 -I "$script_dir/../fetched_revocation/make_pades.py" layout layout.pdf input.bin
openssl cms -sign -binary -cades -md sha256 -in input.bin \
  -signer leaf.pem -inkey leaf.key -certfile chain.pem -outform DER -out cms.der
python3 -I "$script_dir/../fetched_revocation/make_pades.py" finish layout.pdf cms.der signed.pdf input.bin

# 2026-10-01T00:00:00Z, inside every window.
openssl cms -verify -binary -inform DER -in cms.der \
  -content input.bin -CAfile root.pem -certfile ca.pem -purpose any -attime 1790812800 \
  -out /dev/null
qpdf --check signed.pdf

cp root.der signer.der signer.p7c root.crl indirect.crl signed.pdf "$out/"
sha256sum "$out"/*
