#!/usr/bin/env python3
"""Seed the `script_request` fuzz target with the encodings `pdf_script::wire` writes.

    python3 fuzz/seed_script_request.py <script_wire corpus> fuzz/corpus/script_request

`script_wire`'s seeds are written by `pdf-script-worker`'s `examples/wire_seeds` through the real
encoders: a run is a version byte, a flag, optionally a new script, the script's index, the wall
and the length of a `pdf_script::wire` request, then the request; a reply is its frame kind and a
payload that is an outcome (kind 2) or a question (kind 4). This takes those encodings out of
their frames, one per seed, so that this target's bytes begin where `pdf_script::wire` does, and
takes each by the name `wire_seeds` gives it (`run-*`, `reply-outcome-*`, `reply-asked`), and builds what that corpus holds none of: an answer in each of its three shapes, and a finished run
(`encode_resumed`: a site, a field and the outcome's body) from each site and each outcome. The
wire's version byte is read from `crates/pdf-script/src/wire.rs`, so a bump re-seeds both. Seeds
are named by content, so a re-run adds nothing.
"""

import hashlib
import os
import re
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def version():
    source = open(os.path.join(HERE, "..", "crates", "pdf-script", "src", "wire.rs")).read()
    return int(re.search(r"pub const VERSION: u8 = (\d+);", source).group(1))


def write(out, data):
    path = os.path.join(out, hashlib.sha256(data).hexdigest()[:40])
    if os.path.exists(path):
        return 0
    with open(path, "wb") as handle:
        handle.write(data)
    return 1


def request_of(run):
    """The `pdf_script::wire` request a worker's run carries, or `None`."""
    at = 2  # the worker's version byte and the new-script flag
    if len(run) < 2:
        return None
    if run[1] == 1:
        if len(run) < 10:
            return None
        at = 6 + 4 + struct.unpack("<I", run[6:10])[0]
    at += 8  # the script's index and the wall
    if len(run) < at + 4:
        return None
    length = struct.unpack("<I", run[at:at + 4])[0]
    return run[at + 4:at + 4 + length]


def text(value):
    return struct.pack("<I", len(value)) + value


def main():
    wire_corpus, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    v = version()
    seeds = []
    outcomes = []
    for name in sorted(os.listdir(wire_corpus)):
        data = open(os.path.join(wire_corpus, name), "rb").read()
        if not data:
            continue
        if name.startswith("run-"):
            request = request_of(data)
            if request:
                seeds.append(request)
        elif name.startswith("reply-outcome-") and data[1:2] == bytes([v]):
            seeds.append(data[1:])
            outcomes.append(data[1:])
        elif name == "reply-asked" and data[1:2] == bytes([v]):
            seeds.append(data[1:])
    # An answer: a button pressed, a text typed or none, no answer to be had.
    seeds += [bytes([v, 0, button]) for button in range(5)]
    seeds += [bytes([v, 1, 0]), bytes([v, 1, 1]) + text(b"typed"), bytes([v, 2]), bytes([v, 3]), bytes([v, 0, 99])]
    # A finished run: a site, the event's field, and an outcome's body.
    sites = [bytes([0, 0]), bytes([0, 3]), bytes([1, 6]), bytes([2, 0]), bytes([2, 1]), bytes([3]), bytes([4]), bytes([5, 1]), bytes([6])]
    for site in sites:
        for field in (b"", b"Total"):
            for outcome in outcomes[:6]:
                seeds.append(bytes([v]) + site + text(field) + outcome[1:])
    written = sum(write(out, seed) for seed in seeds)
    print(f"{written} seeds written to {out}")


if __name__ == "__main__":
    main()
