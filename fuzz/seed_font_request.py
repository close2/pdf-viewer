#!/usr/bin/env python3
"""Seed the `font_request` fuzz target with font descriptions the broker decodes and identities.

    python3 fuzz/seed_font_request.py fuzz/corpus/font_request

A description is `pdf_font::provider::encode_request`'s layout: a version byte, a family, flags, a
weight (`u16`), a width, a collection, a skip (`u32`), a count (`u32`) of characters and four bytes
for each (`crates/pdf-font/src/provider.rs`). A fuzzer will not invent a version byte or a count
that agrees with the length of the input, so each seed states one: every family, every collection,
the weight and width at and past Table 120's ends, an empty set of characters and a long one, a
surrogate and a character past U+10FFFF, and a count that does not fit. An identity is the same
version byte and a name. Seeds are named by content, so a re-run adds nothing.
"""

import hashlib
import os
import struct
import sys

VERSION = 3


def write(out, data):
    path = os.path.join(out, hashlib.sha256(data).hexdigest()[:40])
    if os.path.exists(path):
        return 0
    with open(path, "wb") as handle:
        handle.write(data)
    return 1


def request(family=1, flags=0, weight=400, width=5, collection=0, skip=0, chars=(0x41,), count=None):
    out = bytes([VERSION, family, flags]) + struct.pack(">H", weight) + bytes([width, collection])
    out += struct.pack(">II", skip, len(chars) if count is None else count)
    return out + b"".join(struct.pack(">I", c) for c in chars)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    seeds = [request(family=family, flags=flags) for family in range(6) for flags in (0, 1, 2, 4, 8, 0xF, 0xF0)]
    seeds += [request(collection=collection) for collection in range(7)]
    seeds += [request(weight=w) for w in (0, 1, 700, 1000, 1001)]
    seeds += [request(width=w) for w in (0, 1, 9, 10)]
    seeds += [request(chars=()), request(chars=range(0x4E00, 0x4E40), skip=3, collection=2)]
    seeds += [request(chars=(0xD800,)), request(chars=(0x110000,)), request(chars=(0x41, 0x42), count=3)]
    seeds += [request(chars=(0x41,), count=0), request(chars=(), count=2**32 - 1)]
    seeds += [bytes([VERSION + 1]) + request()[1:], b"", bytes([VERSION])]
    seeds += [bytes([VERSION]) + b"Helvetica.ttc, face 2", bytes([VERSION]) + "Große.otf".encode(), bytes([VERSION]) + b"\xff\xfe"]
    written = sum(write(out, seed) for seed in seeds)
    print(f"{written} seeds written to {out}")


if __name__ == "__main__":
    main()
