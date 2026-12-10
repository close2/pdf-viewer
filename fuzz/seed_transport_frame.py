#!/usr/bin/env python3
"""Seed the `transport_frame` fuzz target with runs of frames the transport carries.

    python3 fuzz/seed_transport_frame.py fuzz/corpus/transport_frame

A frame is a kind byte, a big-endian `u64` length and that many bytes (`confined_transport::frame`).
A fuzzer finds a length within `MAX_MESSAGE` only by chance, because seven of the eight length
bytes must be zero, so each seed states runs of frames: every kind the transport itself defines
(a resource request, its answer, a notice) and kinds it leaves to the protocol, at lengths on
either side of the bounds the host reads a request and a notice to, a length at `MAX_MESSAGE` and
one past it, and a frame that claims more than the input holds. Seeds are named by content, so a
re-run adds nothing.
"""

import hashlib
import os
import struct
import sys

RESOURCE_REQUEST, RESOURCE_ANSWER, NOTICE = 0xF0, 0xF1, 0xF2
MAX_MESSAGE = 2 << 30
MAX_NOTICE = 256
MAX_RESOURCE_REQUEST = 64 * 1024


def write(out, data):
    path = os.path.join(out, hashlib.sha256(data).hexdigest()[:40])
    if os.path.exists(path):
        return 0
    with open(path, "wb") as handle:
        handle.write(data)
    return 1


def frame(kind, payload, length=None):
    return bytes([kind]) + struct.pack(">Q", len(payload) if length is None else length) + payload


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    seeds = [
        b"",
        frame(1, b""),
        frame(7, b"hello") + frame(8, b"") + frame(9, b"world!"),
        frame(RESOURCE_REQUEST, b"\x03\x01\x00") + frame(NOTICE, b"half done") + frame(2, b"answer"),
        frame(RESOURCE_ANSWER, b"\x00\x00\x00\x04name" + b"font"),
        frame(NOTICE, bytes(MAX_NOTICE)),
        frame(NOTICE, bytes(MAX_NOTICE + 1)),
        frame(RESOURCE_REQUEST, bytes(300), 300),
        frame(1, b"short", 1000),
        frame(1, b"", MAX_MESSAGE),
        frame(1, b"", MAX_MESSAGE + 1),
        frame(1, b"", 2**64 - 1),
        frame(200, b"a kind this transport has never heard of"),
    ]
    seeds.append(frame(RESOURCE_REQUEST, b"", MAX_RESOURCE_REQUEST))
    written = sum(write(out, seed) for seed in seeds)
    print(f"{written} seeds written to {out}")


if __name__ == "__main__":
    main()
