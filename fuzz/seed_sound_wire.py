#!/usr/bin/env python3
"""Seed the `sound_wire` fuzz target with runs of orders and of replies the sound helper's pipes carry.

    python3 fuzz/seed_sound_wire.py fuzz/corpus/sound_wire

A message is a tag byte and its little-endian fields (`crates/quorra-sound/src/wire.rs`); the
target reads its input once as orders and once as replies. A fuzzer will not invent a `SAMPLES`
count that agrees with the samples after it, or a text whose length agrees with its bytes, so each
seed states a run: every order, a sound sent in two runs of samples, every reply, texts at and
past `MAX_TEXT` and a count past `MAX_SAMPLES`. The samples are a ramp built here. Seeds are named
by content, so a re-run adds nothing.
"""

import hashlib
import os
import struct
import sys

SOUND, STOP, SAMPLES, COMPLETE, PLAY, PAUSE = 1, 2, 3, 4, 5, 6
OPENED, FAILED, STARTED, REFUSED, ENDED, PLAYED, PAUSED, HEARD = 1, 2, 3, 4, 5, 6, 7, 8
MAX_TEXT = 4096
MAX_SAMPLES = 1 << 24


def write(out, data):
    path = os.path.join(out, hashlib.sha256(data).hexdigest()[:40])
    if os.path.exists(path):
        return 0
    with open(path, "wb") as handle:
        handle.write(data)
    return 1


def samples(count):
    return bytes([SAMPLES]) + struct.pack("<I", count) + b"".join(struct.pack("<f", n / max(count, 1)) for n in range(count))


def text(tag, serial, why):
    head = bytes([tag]) + (struct.pack("<Q", serial) if serial is not None else b"")
    return head + struct.pack("<I", len(why)) + why


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    seeds = [
        bytes([SOUND]) + samples(0) + samples(5) + samples(300) + bytes([COMPLETE]),
        bytes([SOUND]) + samples(64) + bytes([COMPLETE, PLAY]) + struct.pack("<QQQ", 7, 3, 2**64 - 1) + bytes([PAUSE, STOP]),
        bytes([PLAY]) + struct.pack("<QQQ", 1, 0, 100)[:20],
        bytes([SAMPLES]) + struct.pack("<I", MAX_SAMPLES) + bytes(16),
        bytes([SAMPLES]) + struct.pack("<I", MAX_SAMPLES + 1),
        bytes([SAMPLES]) + struct.pack("<I", 4) + struct.pack("<ffff", float("nan"), float("inf"), -0.0, 1.0),
        bytes([99]),
        bytes([OPENED]) + struct.pack("<IH", 48000, 2) + bytes([STARTED]) + struct.pack("<Q", 1)
        + bytes([PLAYED]) + struct.pack("<QQ", 1, 4800) + bytes([HEARD]) + struct.pack("<QQ", 1, 4000)
        + bytes([PAUSED]) + struct.pack("<QQ", 1, 3900) + bytes([ENDED]) + struct.pack("<Q", 1),
        text(FAILED, None, b"no default output device"),
        text(REFUSED, 3, b"the device would not start"),
        text(FAILED, None, b"x" * MAX_TEXT),
        text(FAILED, None, b"x" * (MAX_TEXT + 1)),
        text(REFUSED, 3, b"\xff\xfe not utf-8"),
        text(FAILED, None, "schön".encode()),
        bytes([OPENED]) + struct.pack("<I", 48000),
    ]
    written = sum(write(out, seed) for seed in seeds)
    print(f"{written} seeds written to {out}")


if __name__ == "__main__":
    main()
