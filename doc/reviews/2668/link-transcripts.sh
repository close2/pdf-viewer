#!/bin/bash
# Links each round transcript of the last six days into $1, named by the brief its first 20 kB names,
# so tools/round-tokens.py and reads.py can read them as one directory (review 2668 §1).
set -eu
out=$1; mkdir -p "$out"
for f in $(find "$HOME/.claude/projects/-home-quorra-pdf-viewer" "$HOME/.claude.ai/projects/-home-quorra-pdf-viewer" -name '*.jsonl' -mtime -6 2>/dev/null); do
    r=$(head -c 20000 "$f" | grep -oE 'round-26[0-9][0-9]-brief' | head -1 || true)
    [ -n "$r" ] && ln -sf "$f" "$out/${r%-brief}-$(basename "$f")"
done
