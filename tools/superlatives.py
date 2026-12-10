#!/usr/bin/env python3
"""Every superlative the test notes and the ledger's notes scope to a population that grows.

A superlative — the tightest limit this bucket has measured, the largest fall this list has had,
the first document to reach a path — is a claim about every member of a population, and the
population grows after the sentence is written. It decays the way a ledger note's claim does: a
later row overtakes it and nothing points back at the sentence (trap 5's family; the habit in
`doc/habits/the-ledger-and-claims-about-this-tree.md` that an unread claim is edited, never
corrected by a sentence appended after it). ADR 1427.

The population read is the prose a round reads before deciding what a page is:

  oracle.rs, corpus.rs    the doc comments (`///`, `//!`) of `crates/pdf-model/tests/`'s two
                          corpus gates, where every page list carries its diagnosis
  raster_golden           `tests/raster_golden.rs`'s doc comments and the `#` header of its table
                          (the table's columns are hashes; it has no prose column)
  ledger                  every `note = "…"` of `doc/conformance/ledger.toml`

A hit is a sentence holding a superlative word *and* a scope that names the growing population —
"this file", "the list", "has measured", "yet", "so far", "on record", "of any" — because that
pairing is what makes it a claim about members not yet written. A superlative scoped to one
measurement ("the worst tile", "the largest of its three ratios") is a name for a quantity and is
not listed. The numbers each sentence asserts are printed beside it, because the check is to read
each against the table it claims: the same file's later rows, the ledger, `tools/state.sh`.

A sentence that names a *command* instead of a number ("`tools/state.sh` prints the tightest")
defers to that command and stays; it is listed under `defers` so that the count says so.

Whether "first" means first in time or first in rank is a question about English, so the rules
narrow what a hit is and a reader settles the rest: a hit read and kept goes into `READ` with the
reason it stays, and `--gate` fails on any hit not in `READ` and on any `READ` entry no hit matches
(ADR 6229). `--self-test` runs the rules over planted sentences, one per rule, both ways.

    tools/superlatives.py              # the counts per source, then every unread hit
    tools/superlatives.py --count      # the counts alone
    tools/superlatives.py --gate       # exits 1 on an unread hit or a stale READ entry
    tools/superlatives.py --self-test  # the planted sentences

It reads and prints; it rewrites nothing. Run with `PYTHONDONTWRITEBYTECODE=1` (trap 69).
"""

import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

SOURCES = [
    ("oracle.rs", "crates/pdf-model/tests/oracle.rs", "rust"),
    ("corpus.rs", "crates/pdf-model/tests/corpus.rs", "rust"),
    ("raster_golden", "crates/pdf-model/tests/raster_golden.rs", "rust"),
    ("raster_golden", "crates/pdf-model/tests/raster_golden.tsv", "hash"),
    ("ledger", "doc/conformance/ledger.toml", "ledger"),
]

# A rank: the word that places one member above all the others.
RANK = re.compile(
    r"\b(tightest|loosest|largest|smallest|widest|narrowest|highest|lowest|biggest|greatest"
    r"|deepest|longest|shortest|slowest|fastest|heaviest|lightest|closest|furthest|farthest"
    r"|worst|best|first)\b",
    re.IGNORECASE,
)

# A quantifier: the word that says no member is otherwise. Far commoner than a rank and mostly a
# statement about one object ("the only operand"), so it is listed only beside a scope in time.
QUANTIFIER = re.compile(r"\b(only|never|every|no other|none of)\b", re.IGNORECASE)

# A ladder is not here: it is one page's rungs at a fixed set of scales, so a rank over it is a
# rank over one measurement and no later row can overtake it.
POPULATION = (
    r"(?:file|bucket|list|group|gate|corpus|tree|project|population|ledger|campaign"
    r"|census|oracle|device|walk|sweep)"
)

# The scope that turns a rank into a claim about a population that grows: the population named as
# the thing ranked over ("on this list", "this bucket has measured"), or a scope in time.
IN_POPULATION = re.compile(
    # "on the gate's panels" names something the gate owns, not the gate: a possessive is a scope
    # only where the rank follows it ("the corpus's heaviest page").
    rf"\b(?:in|on|of|across|over) (?:this|the whole|this whole|the) {POPULATION}\b(?!['’]s)"
    rf"|\b(?:this|the) {POPULATION}['’]s (?:own )?(?={RANK.pattern})"
    rf"|\b(?:this|the|that|its) {POPULATION} (?:has|have|had) (?:yet |ever )?"
    r"(?:measured|had|seen|found|recorded|reached|held|produced|met)\b"
    rf"|\bthis {POPULATION} produces\b",
    re.IGNORECASE,
)
# A bare "ever" is not here. It is almost always negative polarity or a frequency — "only ever
# multiplied", "if a page is ever contradicted", "none of them was ever about a font" — which says
# nothing about a population's edge. The "ever" that does ("the widest ever measured", "has ever
# had") is held by the perfect tense beside it.
IN_TIME = re.compile(
    r"\bso far\b|\bto date\b|\bon record\b|\b(?:has|have|had) ever\b"
    r"|\bever (?:measured|seen|had|recorded|found|reached)\b|\byet\b(?! (?:another|again))"
    r"|\b(?:has|have) (?:yet )?(?:measured|had|seen|recorded)\b",
    re.IGNORECASE,
)

# The names of a quantity measured on each member, which ADR 1427 already does not list ("the worst
# tile"): a superlative inside one picks a value within one page, one stroke or one list of the
# standard's, never a member of the population. `the corpus's first pages` is the corpus's page one
# of each document, and ETSI TS 119 615's "best signature time" is a defined term.
QUANTITY = re.compile(
    r"\b(?:worst (?:tile|measurement|sample)|first rung|closest (?:pair|two references)"
    r"|nearest reference|lightest reference|slowest reference)",
    re.IGNORECASE,
)
# The terms that are names whatever follows them: a quantity name directly followed by a population
# ("the closest pair on the list") ranks that population, a term does not.
TERM = re.compile(r"\b(?:first pages|best signature time)\b", re.IGNORECASE)

# A scope in time beside a quantifier. "yet" is not in it: beside "only", "never" or "every" it is
# almost always "not yet" ("survivable only where nothing wants a key yet"), and the claim it would
# make ("the only one yet") is held by the rank form's "yet" instead.
QUANTIFIED_TIME = re.compile(
    r"\bso far\b|\bto date\b|\bon record\b|\b(?:has|have|had) ever\b"
    r"|\b(?:has|have) (?:yet )?(?:measured|had|seen|recorded)\b",
    re.IGNORECASE,
)

# "first" is an ordinal far more often than a rank: the first section, the first bullet, the first
# element of an array, converting first and compositing on the device. It ranks over a population
# only where the population follows it at once — "the first page in this group", "the first thing
# in this tree", "the first on this list" — or where it counts occasions, "the first time".
FIRST_OVER = re.compile(
    rf"\bfirst(?: [\w-]+){{0,2}} (?:in|across) (?:this|the whole|this whole|the) "
    rf"{POPULATION}\b(?!['’]s)|\bfirst(?: [\w-]+){{0,2}} (?:on|of) (?:this|the) list\b"
    r"|\bfirst time\b",
    re.IGNORECASE,
)

COMMAND = re.compile(r"`(?:tools/[\w./-]+|cargo [^`]+|[\w-]+ --[\w-]+[^`]*)`")
NUMBER = re.compile(r"(?<![\w.§])\d+(?:\.\d+)?%?(?![\w])")


def sentences(text):
    """Splits prose on sentence ends, keeping each sentence's offset into `text`."""
    start = 0
    for match in re.finditer(r"(?<=[.!?])\s+(?=[A-Z*`(\"])|\n\s*\n", text):
        yield start, text[start : match.start()]
        start = match.end()
    if start < len(text):
        yield start, text[start:]


def rust_blocks(lines):
    """Each run of doc-comment lines, as (first line number, joined text, line offsets)."""
    block, first, offsets = [], 0, []
    for number, line in enumerate(lines, start=1):
        stripped = line.strip()
        body = None
        for prefix in ("///", "//!"):
            if stripped.startswith(prefix):
                body = stripped[len(prefix) :].strip()
        if body is None:
            if block:
                yield first, block, offsets
            block, offsets = [], []
            continue
        if not block:
            first = number
        offsets.append((sum(len(b) + 1 for b in block), number))
        block.append(body)
    if block:
        yield first, block, offsets


def hash_blocks(lines):
    block, offsets, first = [], [], 0
    for number, line in enumerate(lines, start=1):
        if not line.startswith("#"):
            break
        if not block:
            first = number
        offsets.append((sum(len(b) + 1 for b in block), number))
        block.append(line.lstrip("#").strip())
    if block:
        yield first, block, offsets


def ledger_blocks(lines):
    for number, line in enumerate(lines, start=1):
        if line.startswith('note = "'):
            body = line[len('note = "') :].rstrip()
            body = body[:-1] if body.endswith('"') else body
            yield number, [body.replace('\\"', '"')], [(0, number)]


def line_of(offsets, at):
    found = offsets[0][1]
    for offset, number in offsets:
        if offset <= at:
            found = number
    return found


def claim(flat):
    """The rank word and the scope that make `flat` a claim about a growing population, or None."""
    ranks = list(RANK.finditer(flat))
    if ranks:
        scopes = list(IN_POPULATION.finditer(flat)) + list(IN_TIME.finditer(flat))
        words = ranks
    else:
        # A quantifier is far commoner than a rank and mostly about one object ("the only
        # operand"), so it is listed only beside a scope in time.
        scopes = list(QUANTIFIED_TIME.finditer(flat))
        words = list(QUANTIFIER.finditer(flat))
    for word in words:
        if word.group(0).lower() == "first" and not FIRST_OVER.match(flat, word.start()):
            continue
        if any(n.start() <= word.start() < n.end() for n in TERM.finditer(flat)):
            continue
        named = [q for q in QUANTITY.finditer(flat) if q.start() <= word.start() < q.end()]
        if named and not IN_POPULATION.match(flat, named[0].end() + 1):
            continue
        for scope in scopes:
            # The word and its scope have to be near one another: a sentence of three clauses
            # that says "largest" in one and "this list" in another is two statements, and the
            # pair is what the claim is.
            if abs(word.start() - scope.start()) <= 90:
                return word.group(0), scope.group(0)
    return None


def hits():
    found = []
    for label, path, kind in SOURCES:
        full = os.path.join(ROOT, path)
        with open(full, encoding="utf-8") as handle:
            lines = handle.read().split("\n")
        reader = {"rust": rust_blocks, "hash": hash_blocks, "ledger": ledger_blocks}[kind]
        for _, block, offsets in reader(lines):
            text = "\n".join(block)
            for at, sentence in sentences(text):
                flat = " ".join(sentence.split())
                if not claim(flat):
                    continue
                numbers = NUMBER.findall(flat)
                shape = "defers" if COMMAND.search(flat) and not numbers else "asserts"
                found.append((label, path, line_of(offsets, at), shape, numbers, flat))
    return found


# The sentences the tool lists that were read and kept, each with the reason it stays. A sentence
# is matched by its label and the start of its flattened text, so an edit to the sentence puts it
# back on the reading list, and an entry no hit matches any more fails `--gate` as stale: the list
# can only hold sentences that still say what was read. ADR 6229.
READ = [
    ("corpus.rs", "# A page this tree should never have had",
     "a modal about one page; \"have had\" is not a scope in time over the tree"),
    ("corpus.rs", "Trap 13: a sweep run only over a population that turns out to be clean",
     "a trap's rule about any sweep; \"has measured nothing\" is its conclusion, not a history"),
    ("corpus.rs", "A classifier read only over the population it happens to have",
     "a rule about any classifier; \"nobody has seen\" states why answers are planted"),
    ("ledger", "**The window**: an inline image is the one construction in a content stream",
     "the rank is `token_window_census`'s to print; 16 MiB is the window's constant"),
    ("ledger", "**Every element is read under the reading it was painted under (ADR 1319).**",
     "\"so far\" is a moment inside one scope's painting, not the tree's history"),
    ("ledger", "**A scope that paints under both readings is drawn** (ADR 1319)",
     "\"so far\" is a moment inside one scope's painting, not the tree's history"),
]


def is_read(label, flat):
    return any(label == read[0] and flat.startswith(read[1]) for read in READ)


def stale_reads(found):
    return [
        read for read in READ
        if not any(label == read[0] and flat.startswith(read[1]) for label, *_, flat in found)
    ]


# Planted sentences, each with whether it is a claim about a growing population: every rule above
# shown answering before its answer over the tree is read (trap 13).
SELF_TEST = [
    ("The tightest pair this group has measured ends 0.0008 apart.", True),
    ("Ours is 0.016 under them, the tightest pair of ladders this group has seen.", True),
    ("It is the first page in this group where every reference converges.", True),
    ("It is the first time a group's name in this file named a hypothesis.", True),
    ("So the largest single fall this list has had came from one feature.", True),
    ("It cost a few per cent on the corpus's heaviest clip page.", True),
    ("Poppler's first rung on it is the highest of any page in this group.", True),
    ("It came off at 0.39 from the nearest reference, the closest pair on the list.", True),
    ("Every member this group has had left it for another reason.", True),
    ("It is the only page so far to reach the path.", True),
    ("At -1 w they are 1.02 apart, the widest disagreement on the ladder.", False),
    ("Worth revisiting only if a page is ever contradicted by more than that.", False),
    ("Six more left, and none of them was ever about a font.", False),
    ("The window is only ever run over a sequence of instructions in the file.", False),
    ("Each writer in this tree gives its first new object that number.", False),
    ("Section 10.1 makes only the first conditional on the device.", False),
    ("Converting first and compositing on the device agree when it is affine.", False),
    ("It takes the first element of the file's identifier array.", False),
    ("Our ink minus the lightest reference's is 3.5 on the gate's panels.", False),
    ("Over the corpus's tagged first pages it is a few thousand.", False),
    ("It runs at the best signature time on the list of the territory.", False),
    ("A failed password is survivable only where nothing wants a key yet.", False),
    ("The worst tile is 16.85 on the gate's own run, and the gate is green.", False),
]


def self_test():
    wrong = [(s, want) for s, want in SELF_TEST if bool(claim(s)) != want]
    for sentence, want in wrong:
        print(f"expected {'a claim' if want else 'no claim'}: {sentence}")
    if wrong:
        return 1
    print(f"{len(SELF_TEST)} planted sentences: every case holds")
    return 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    every = hits()
    found = [hit for hit in every if not is_read(hit[0], hit[5])]
    stale = stale_reads(every)
    counts = {}
    for label, _, _, shape, _, _ in found:
        counts.setdefault(label, {"asserts": 0, "defers": 0})[shape] += 1
    total = sum(c["asserts"] for c in counts.values())
    deferring = sum(c["defers"] for c in counts.values())
    print(
        f"{len(found)} superlative sentence(s) scoped to a growing population: {total} assert a "
        f"number or a rank, {deferring} defer to a command"
    )
    for label in dict.fromkeys(s[0] for s in SOURCES):
        c = counts.get(label, {"asserts": 0, "defers": 0})
        print(f"  {label:14} {c['asserts']:4} asserting  {c['defers']:4} deferring")
    print(f"  read and kept  {len(every) - len(found):4}  stale entries {len(stale):4}")
    if "--gate" in argv:
        for label, path, line, _, _, flat in found:
            print(f"unread: {path}:{line}: {flat[:160]}")
        for read in stale:
            print(f"stale READ entry: {read[0]}: {read[1]}")
        return 1 if found or stale else 0
    if "--count" in argv:
        return 0
    for label, path, line, shape, numbers, flat in found:
        shown = flat if len(flat) <= 240 else flat[:237] + "..."
        print(f"\n{path}:{line} [{shape}] numbers: {', '.join(numbers) or '-'}\n    {shown}")
    print(
        "\nA hit is a reading list, not a verdict: read each against the table it claims (the "
        "same file's later rows, the ledger, tools/state.sh) and rewrite an overtaken one as what "
        "is. A superlative about one measurement, or one the scope does not reach, is noise."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
