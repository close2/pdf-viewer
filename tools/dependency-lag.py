#!/usr/bin/env python3
"""How far the document path's dependencies lag their own semver-compatible releases.

`cargo deny` reports an advisory, and a fix with no advisory is invisible to it: zlib-rs 0.6.9
repaired undefined behaviour on every `Inflate` drop with none filed (review 2364 D01 and D02,
ADRs 4019 and 4022). This prints, for every registry package the crates that read a document's
bytes reach through normal edges, the version the lockfile holds beside the newest release
`cargo update` would take without touching a manifest. It is a census, not a gate: a lag is a
question for a dependency round, which reads the release notes before it moves the lock.

    tools/dependency-lag.py [--offline]

`--offline` asks the index cargo already holds on this machine rather than the registry, and the
census then says so on its first line. The lockfile is never written: `cargo update --dry-run`.
"""

import re
import subprocess
import sys

# The crates that take document-derived bytes in the unconfined process (review 2364's scope).
DOCUMENT_PATH = ["pdf-syntax", "pdf-model", "pdf-font", "render-cpu", "pdf-signature"]

TREE_LINE = re.compile(r"^(?P<name>[A-Za-z0-9_-]+) v(?P<version>\S+)$")
UPDATE_LINE = re.compile(r"Updating (?P<name>[A-Za-z0-9_-]+) v(?P<old>\S+) -> v(?P<new>\S+)")


def reached() -> set[tuple[str, str]]:
    """Every registry package and version the document path's crates reach by normal edges."""
    command = ["cargo", "tree", "-e", "normal", "--prefix", "none", "-f", "{p}"]
    for crate in DOCUMENT_PATH:
        command += ["-p", crate]
    output = subprocess.run(command, check=True, capture_output=True, text=True).stdout
    packages = set()
    for line in output.splitlines():
        # A path or git package prints its source after the version, so it does not match.
        match = TREE_LINE.match(line.removesuffix(" (*)").strip())
        if match:
            packages.add((match["name"], match["version"]))
    return packages


def compatible_releases(offline: bool) -> dict[str, tuple[str, str]]:
    """What `cargo update` would move, package by package, without writing the lockfile."""
    command = ["cargo", "update", "--dry-run"] + (["--offline"] if offline else [])
    result = subprocess.run(command, check=True, capture_output=True, text=True)
    moves = {}
    for line in result.stderr.splitlines():
        match = UPDATE_LINE.search(line)
        if match:
            moves[match["name"]] = (match["old"], match["new"])
    return moves


def main() -> int:
    offline = "--offline" in sys.argv[1:]
    print("index:", "this machine's cached copy (--offline)" if offline else "the registry")
    moves = compatible_releases(offline)
    lagging = sorted(
        (name, version, moves[name][1])
        for name, version in reached()
        if name in moves and moves[name][0] == version
    )
    for name, version, newest in lagging:
        print(f"{name:32} {version:>12} -> {newest}")
    print(f"{len(lagging)} package(s) on the document path lag a compatible release")
    return 0


if __name__ == "__main__":
    sys.exit(main())
