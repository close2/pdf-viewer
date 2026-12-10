#!/usr/bin/env python3
"""Seed the `media_wire` fuzz target with one message of each layout the movie and video wire has.

    python3 fuzz/seed_media_wire.py fuzz/corpus/media_wire

`pdf-media-worker`'s `wire` module carries a movie's boxes, a track's access units, a run of those
units and the pictures a video run answers with (`crates/pdf-media-worker/src/wire.rs`). The input
is the target's: a byte choosing the decoder, a byte for the file's length as a power of two, a
byte for the sizes the host holds (its high nibble the picture's width and the count of units a
reply answers, its low nibble the height), then the payload. A fuzzer will not invent a version
byte, a count that agrees with the entries after it, or a picture whose planes are the size its
header states, so each seed is built from the layouts the encoders write: every decoder, an honest
message, and for most one that is refused at its first check. Seeds are named by content, so a
re-run adds nothing.
"""

import hashlib
import os
import struct
import sys

VERSION = 2
EXPONENT = 20  # the file is 1 << 20 bytes, and a box reply is placed from half of it


def write(out, data):
    path = os.path.join(out, hashlib.sha256(data).hexdigest()[:40])
    if os.path.exists(path):
        return 0
    with open(path, "wb") as handle:
        handle.write(data)
    return 1


def message(decoder, payload, sizes=0x44, exponent=EXPONENT):
    return bytes([decoder, exponent, sizes]) + payload


def units(parts):
    out = bytes([VERSION]) + struct.pack("<I", len(parts))
    out += b"".join(struct.pack("<I", len(part)) for part in parts)
    return out + b"".join(parts)


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    total = 1 << EXPONENT
    at = total // 2
    seeds = []
    header = bytes(range(32))
    for part in (header, header[:8], b"", header + b"x"):
        seeds.append(message(0, bytes([VERSION]) + struct.pack("<QQ", total, at) + part))
    seeds.append(message(0, bytes([VERSION + 1]) + struct.pack("<QQ", total, at)))
    for start, end in ((at + 8, at + 200), (at + 7, at + 200), (at + 8, total), (at + 8, total + 1), (at + 300, at + 200)):
        seeds.append(message(1, bytes([VERSION]) + b"mdat" + struct.pack("<QQ", start, end)))
    for movie in (b"", bytes(range(200)), bytes(64)):
        seeds.append(message(2, bytes([VERSION]) + struct.pack("<Q", total) + movie))
    seeds.append(message(2, bytes([VERSION]) + struct.pack("<Q", 3) + b"abcd"))
    for note, entries in ((b"", [(0, 100), (100, 50)]), (b"edit list note", [(total - 10, 10)]), (b"", []), (b"", [(total - 10, 11)])):
        body = struct.pack("<IQQQH", 44100, 1024, 0, 2**64 - 1, len(note)) + note
        body += struct.pack("<I", len(entries)) + b"".join(struct.pack("<QI", o, s) for o, s in entries)
        seeds.append(message(3, bytes([VERSION]) + body))
    for parts in ([], [b"abc"], [b"a" * 10, b"", b"bc"], [b"u"] * 33):
        seeds.append(message(4, units(parts)))
    seeds.append(message(4, units([b"abc"]) + b"x"))
    pcm = struct.pack("<IHII", 48000, 2, 0, 3) + b"".join(struct.pack("<i", n << 20) for n in range(8))
    seeds.append(message(5, bytes([VERSION]) + pcm, sizes=0x10))
    seeds.append(message(5, bytes([VERSION]) + struct.pack("<IHII", 48000, 2, 2, 3) + pcm[14:], sizes=0x10))
    seeds.append(message(5, bytes([VERSION]) + struct.pack("<IHII", 0, 0, 0, 0), sizes=0x10))
    for count, bad_sync, edits in ((2, 0, [(1000, 0, 65536)]), (0, 0, []), (3, 2, [(500, -1, 65536), (500, 0, 65536)])):
        body = struct.pack("<HHII", 16, 16, 90000, count)
        for index in range(count):
            body += struct.pack("<QIIqB", index * 100, 100, 3000, 0 if index else -1000, bad_sync if index == 1 else index == 0)
        body += struct.pack("<II", 1000, len(edits)) + b"".join(struct.pack("<QqI", *e) for e in edits)
        seeds.append(message(6, bytes([VERSION]) + body))
    seeds.append(message(6, bytes([VERSION]) + struct.pack("<HHII", 0, 16, 90000, 0) + bytes(8)))
    forward = [b"\x00\x00\x00\x01\x65" + b"v" * 20, b"\x00\x00\x00\x01\x41" + b"w" * 9]
    for flag in (0, 1):
        seeds.append(message(7, bytes([VERSION, flag]) + units(forward)))
    for flag, places in ((2, (0, 4)), (3, (2, 6)), (3, (5, 5))):
        seeds.append(message(7, bytes([VERSION, flag]) + struct.pack("<II", *places) + units(forward)))
    seeds.append(message(7, bytes([VERSION, 9]) + units(forward)))
    for width, height, full in ((4, 4, 0), (5, 3, 1), (13, 13, 0), (14, 4, 0)):
        chroma = ((width + 1) // 2) * ((height + 1) // 2)
        item = bytes([VERSION]) + struct.pack("<II", width, height) + bytes([full, 1, 1, 1, 0])
        item += bytes(range(width * height)) + bytes([128]) * chroma + bytes([100]) * chroma
        seeds.append(message(8, item))
        seeds.append(message(8, item[:-1]))
    for closing in (b"\x00", b"\x01interlaced stream", b"\x02a refusal\x1b[2J", b"\x00x", b"", b"\x07"):
        seeds.append(message(9, closing))
    written = sum(write(out, seed) for seed in seeds)
    print(f"{written} seeds written to {out}")


if __name__ == "__main__":
    main()
