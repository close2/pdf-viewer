#!/usr/bin/env python3
"""Seed the `sandbox_response` fuzz target with one answer of each kind the image worker writes.

    python3 fuzz/seed_sandbox_response.py fuzz/corpus/sandbox_response

The parent reads a worker's reply as a header (a status byte, whose top bit says the bulk is in the
shared region, and the payload's length) and a payload whose lengths it recomputes from the bytes
(`crates/pdf-sandbox/src/protocol.rs`, `response_parts`). A fuzzer will not invent a raster head
whose width, height, channels and precision agree with the samples that follow, so each seed states
one. A seed is the target's input: the status byte, the region's length in eight-byte units, the
region, then the payload — and for an answer in the region the payload ends with the bulk's length
as eight bytes, the bulk itself being the region. Every kind is written both ways, and each with a
variant the parent refuses at its first recomputation. The samples are a ramp built here; no
document's image is taken. Seeds are named by content, so a re-run adds nothing.
"""

import hashlib
import os
import struct
import sys

IN_REGION = 0x80
ERROR, BILEVEL, RASTER, DCT, JPEG = 0, 1, 2, 3, 4


def write(out, data):
    path = os.path.join(out, hashlib.sha256(data).hexdigest()[:40])
    if os.path.exists(path):
        return 0
    with open(path, "wb") as handle:
        handle.write(data)
    return 1


def seed(status, head, bulk, in_region):
    """The target's input: status, region units, region, payload."""
    if in_region:
        units = min(255, (len(bulk) + 7) // 8)
        region = bulk[: units * 8].ljust(units * 8, b"\0")
        payload = head + struct.pack(">Q", len(bulk))
        return bytes([status | IN_REGION, units]) + region + payload
    return bytes([status, 0]) + head + bulk


def bilevel(width, height, delivered, concealed, stopped):
    stride = (width + 7) // 8
    head = struct.pack(">IIII", width, height, delivered, concealed)
    head += struct.pack(">I", len(stopped)) + stopped
    return head, bytes((n * 37) & 0xFF for n in range(stride * height))


def raster(width, height, components, opacity, precision, tag, profile, depths, stated=None):
    channels = components + opacity
    per = 1 if precision <= 8 else 2 if precision <= 16 else 3
    sw, sh = stated or (width, height)
    head = struct.pack(">IIII", width, height, sw, sh)
    head += bytes([components, opacity, precision, tag]) + struct.pack(">I", len(profile)) + profile
    head += bytes([len(depths)]) + bytes(depths)
    return head, bytes(range(256)) * ((width * height * channels * per) // 256 + 1)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    written = 0
    for text in (b"", b"the codestream is truncated", b"bad\x1b]52;c;aGk=\x07 \xe2\x80\xae", b"x" * 5000):
        written += write(out, bytes([ERROR, 0]) + text)
    for in_region in (False, True):
        for dims, delivered, concealed, stopped in (
            ((8, 4), 4, 0, b""),
            ((13, 5), 3, 1, b"the stream ended after three rows"),
            ((1, 1), 1, 0, b""),
            ((8, 4), 5, 0, b""),
            ((8, 4), 2, 3, b""),
        ):
            head, bulk = bilevel(*dims, delivered, concealed, stopped)
            written += write(out, seed(BILEVEL, head, bulk, in_region))
        head, bulk = bilevel(8, 4, 4, 0, b"")
        written += write(out, seed(BILEVEL, head, bulk[:-1], in_region))
        for components, opacity, precision, tag, profile, depths in (
            (1, 0, 8, 0, b"", []),
            (3, 0, 8, 1, b"", []),
            (4, 0, 8, 2, b"", []),
            (3, 1, 8, 3, b"icc profile bytes", []),
            (3, 0, 12, 1, b"", [12, 12, 12]),
            (3, 1, 16, 1, b"", [16, 8, 16, 1]),
            (1, 0, 24, 4, b"", []),
            (3, 0, 8, 1, b"", [8, 9, 8]),
            (0, 0, 8, 0, b"", []),
            (3, 0, 0, 1, b"", []),
            (3, 0, 8, 5, b"", []),
        ):
            head, bulk = raster(5, 3, components, opacity, precision, tag, profile, depths)
            written += write(out, seed(RASTER, head, bulk[: 5 * 3 * (components + opacity) * (1 if precision <= 8 else 2 if precision <= 16 else 3)], in_region))
        head, bulk = raster(5, 3, 3, 0, 8, 1, b"", [], stated=(4, 3))
        written += write(out, seed(RASTER, head, bulk[:45], in_region))
        head, bulk = raster(5, 3, 3, 0, 8, 1, b"", [], stated=(9, 7))
        written += write(out, seed(RASTER, head, bulk[:45], in_region))
        jpeg = b"\xff\xd8" + bytes(range(40)) + b"\xff\xd9"
        written += write(out, seed(DCT, b"", jpeg, in_region))
        written += write(out, seed(DCT, b"", jpeg[:-2], in_region))
        for components, stated, samples in ((3, 3, 4 * 6), (1, 1, 6), (4, 4, 4 * 6), (1, 1, 4 * 6), (2, 2, 4 * 6), (3, 3, 5)):
            head = struct.pack(">IIBB", 3, 2, components, stated)
            written += write(out, seed(JPEG, head, bytes(range(samples)), in_region))
    print(f"{written} seeds written to {out}")


if __name__ == "__main__":
    main()
