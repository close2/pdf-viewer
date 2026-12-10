#!/usr/bin/env python3
"""Which PDF/A-2 rows rest on a clause whose normative text differs between ISO 32000-2 and
ISO 32000-1:2008 — the edition ISO 19005-2 section 5.1 makes a part 2 file adhere to.

Every `§` in `crates/pdf-archive` is an ISO 32000-2 number, and every part 2 row was first read in
that edition. This lists the rows where that reading may not be the one part 2 asks for, so the
count is a command and not a sentence (`CLAUDE.md`, *Where knowledge lives*):

    python3 tools/pdfa-editions.py            # the rows still owed a reading, most corpus reach first
    python3 tools/pdfa-editions.py --count    # how many: those that differ, those that cite nothing
    python3 tools/pdfa-editions.py --all      # the read ones too, marked
    python3 tools/pdfa-editions.py --row ID   # one row's differing sentences, both editions

How a row is judged, and what it cannot see:

- A row is one `Requirement` of `crates/pdf-archive/src/table/` whose `Clauses` names a part 2
  clause and whose check is `Check::Implemented(predicate)`. Processor, unchecked and
  outside-validation rows decide no verdict, so no edition difference can change one.
- Its clauses are every ISO 32000-2 number a `§` names in the predicate's doc comment and body.
  A citation made only in a helper the predicate calls is not followed; a row whose predicate
  cites nothing is listed as `uncited`, since nothing can say it was compared.
- Each clause is mapped to its ISO 32000-1:2008 number through `editions::SHIFTS`, and both
  editions' text of that subclause alone (to the next heading of either depth) is cut into
  sentences. A sentence that states a requirement — it says *shall* or *required* — and has no
  counterpart at Dice similarity 0.75 over character trigrams in the other edition is a
  difference. The vocabulary ISO 32000-2 renamed throughout (*conforming reader* to *PDF
  processor*, *this part of ISO 32000* to *this document*) is folded first, so a renaming alone
  is not one.
- Its reach is how many of veraPDF's PDF/A-2 corpus files test its ISO 19005-2 subclause, by the
  number each file's name opens with; the list is in that order, largest first.
- A row is *read* where `editions::READ_IN_BOTH` names it: somebody read its clauses in both
  editions and either wrote the row against ISO 32000-1:2008 or found the difference does not
  reach its verdict, and said which there.

It is a sieve, not a judge: a listed row is one a person reads in both editions, and the
threshold errs towards listing. Needs `doc/md/ISO_32000-1_2008.md` and
`doc/md/ISO_32000-2_sponsored_EC3.md` (`doc/third-party-data.md`).
"""

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CRATE = ROOT / "crates/pdf-archive/src"
MD = ROOT / "doc/md"
SIGN = "§"
THRESHOLD = 0.75

CLAUSE = re.compile(r"^(?:[A-Z]|\d+)(?:\.\d+)+$|^\d+$")


def is_clause(number):
    return bool(CLAUSE.match(number))


def headings_2(lines):
    """ISO 32000-2's heading lines: `#`-marked, a clause number, a title."""
    out = []
    for at, line in enumerate(lines):
        if not line.startswith("#"):
            continue
        parts = line.lstrip("#").strip().split(" ", 1)
        if parts and is_clause(parts[0]):
            out.append((at, parts[0]))
    return out


def ordinal(number):
    """A clause number as a tuple to step through; an annex letter counts after every clause."""
    first, *rest = number.split(".")
    head = 1000 + ord(first) - ord("A") if first.isalpha() else int(first)
    return (head, *map(int, rest))


def follows(last, number):
    """Whether `number` is a heading that can come next after `last` in a printed standard.

    A line of ISO 32000-1:2008's conversion that opens with a number and a capitalised word is
    a heading only where it is the next heading's number: a first child, the next sibling at
    some depth, or the first subclause of the next clause or annex. Table rows ("4.0 ICC.1…")
    and cross-references broken at a line end fail that, which is what keeps them from cutting
    a subclause short.
    """
    here = ordinal(number)
    if last is None:
        return True
    if here == (*last, 1):
        return True
    for depth in range(len(last)):
        if here == (*last[:depth], last[depth] + 1):
            return True
    return len(here) == 2 and here[1] == 1 and here[0] > last[0]


def headings_1(lines):
    """ISO 32000-1:2008's heading lines, as `editions.rs`' test finds them, contents left out,
    and kept only in the order a printed standard numbers them (`follows`)."""
    out = []
    last = None
    for at, line in enumerate(lines):
        line = line.rstrip()
        if " . " in line or len(line) > 120:
            continue
        parts = line.split(None, 1)
        if len(parts) != 2 or not is_clause(parts[0]) or "." not in parts[0]:
            continue
        title = parts[1]
        opens = title[:1].isupper() or (title[:1].isdigit() and title[1:2].isupper())
        if opens and follows(last, parts[0]):
            out.append((at, parts[0]))
            last = ordinal(parts[0])
    return out


def sections(path, finder):
    lines = path.read_text(encoding="utf-8").splitlines()
    heads = finder(lines)
    out = {}
    for index, (at, number) in enumerate(heads):
        end = heads[index + 1][0] if index + 1 < len(heads) else len(lines)
        out.setdefault(number, "\n".join(lines[at + 1 : end]))
    return out


FOLD = [
    (r"conforming (?:reader|writer|product)s?", "processor"),
    (r"pdf (?:processor|reader|writer)s?", "processor"),
    (r"interactive (?:pdf )?processors?", "processor"),
    (r"this part of iso 32000|this (?:document|standard|specification)", "this standard"),
    (r"\(pdf 2\.0\)", ""),
]


def normative(text):
    text = re.sub(r"<!--.*?-->", " ", text)
    kept = []
    for line in text.splitlines():
        bare = line.strip().lstrip("-* ").strip()
        if bare.startswith(("NOTE", "EXAMPLE")):
            continue
        kept.append(bare)
    flat = " ".join(kept)
    out = []
    for sentence in re.split(r"(?<=[.;])\s+", flat):
        low = sentence.lower()
        if "shall" not in low and "required" not in low:
            continue
        for pattern, into in FOLD:
            low = re.sub(pattern, into, low)
        key = re.sub(r"[^a-z0-9]", "", low)
        if len(key) >= 12:
            out.append((sentence.strip(), key))
    return out


def grams(key):
    return {key[i : i + 3] for i in range(len(key) - 2)}


def unmatched(ours, theirs):
    their_grams = [grams(key) for _, key in theirs]
    out = []
    for sentence, key in ours:
        mine = grams(key)
        best = 0.0
        for other in their_grams:
            score = 2 * len(mine & other) / (len(mine) + len(other))
            best = max(best, score)
            if best >= THRESHOLD:
                break
        if best < THRESHOLD:
            out.append(sentence)
    return out


def shifts():
    text = (CRATE / "editions.rs").read_text(encoding="utf-8")
    out = {}
    for clause, kind, number in re.findall(
        r'clause: "([^"]+)",\s*earlier: Earlier::(\w+)(?:\("([^"]+)"\))?', text
    ):
        out[clause] = None if kind == "Absent" else number
    return out


def read_in_both():
    text = (CRATE / "editions.rs").read_text(encoding="utf-8")
    block = text.split("pub static READ_IN_BOTH", 1)
    if len(block) < 2:
        return set()
    body = block[1].split("\n];", 1)[0]
    return set(re.findall(r'row: "([^"]+)"', body))


def functions():
    """Every `fn` in the crate: name to the doc comment above it and its body."""
    out = {}
    for path in sorted(CRATE.rglob("*.rs")):
        lines = path.read_text(encoding="utf-8").splitlines()
        for at, line in enumerate(lines):
            match = re.match(r"^(?:pub(?:\([^)]*\))? )?fn (\w+)", line)
            if not match:
                continue
            start = at
            while start > 0 and lines[start - 1].lstrip().startswith(("///", "#[")):
                start -= 1
            end = at + 1
            while end < len(lines) and lines[end] != "}":
                end += 1
            out.setdefault(match.group(1), "\n".join(lines[start : end + 1]))
    return out


def rows():
    """(id, part 2 clause, predicate) for every implemented row that binds part 2."""
    out = []
    for path in sorted((CRATE / "table").glob("*.rs")):
        text = path.read_text(encoding="utf-8")
        for block in text.split("Requirement {")[1:]:
            ident = re.search(r'id: "([^"]+)"', block)
            two = re.search(r'Clauses::(?:both|only_two)\("([^"]+)"', block)
            check = re.search(r"check: Check::Implemented\((\w+)\)", block)
            if ident and two and check:
                out.append((ident.group(1), two.group(1), check.group(1)))
    return out


def cited(text):
    numbers = []
    for match in re.finditer(SIGN + r"([A-Z0-9][A-Za-z0-9.]*)", text):
        number = match.group(1).rstrip(".")
        if is_clause(number) and number not in numbers:
            numbers.append(number)
    return numbers


def reach(predicate, fns):
    """The predicate's text and that of every crate function it calls, one level down."""
    own = fns.get(predicate, "")
    called = [name for name in dict.fromkeys(re.findall(r"\b(\w+)\(", own)) if name in fns]
    return "\n".join([own, *(fns[name] for name in called if name != predicate)])


def reach_of(clause, files):
    """How many of veraPDF's part 2 corpus files test `clause` or a subclause of it, by the
    clause number each file's name opens with (`6-2-11-2-t01-fail-a.pdf` tests 6.2.11.2)."""
    stem = clause.replace(".", "-") + "-"
    return sum(1 for name in files if name.startswith(stem))


def corpus():
    root = ROOT / "doc/veraPDF-corpus"
    names = []
    for level in ("PDF_A-2a", "PDF_A-2b", "PDF_A-2u"):
        for path in (root / level).rglob("*.pdf"):
            names.append(path.name.removeprefix("veraPDF test suite "))
    return names


def judge():
    two = sections(MD / "ISO_32000-2_sponsored_EC3.md", headings_2)
    one = sections(MD / "ISO_32000-1_2008.md", headings_1)
    moved = shifts()
    fns = functions()
    read = read_in_both()
    files = corpus()
    out = []
    for ident, part_two, predicate in rows():
        clauses = cited(reach(predicate, fns))
        differences = []
        for clause in clauses:
            earlier = moved.get(clause, clause)
            if clause not in two:
                continue
            if earlier is None or earlier not in one:
                differences.append((clause, earlier, ["(no counterpart in ISO 32000-1:2008)"], []))
                continue
            later = normative(two[clause])
            former = normative(one[earlier])
            added = unmatched(later, former)
            dropped = unmatched(former, later)
            if added or dropped:
                differences.append((clause, earlier, added, dropped))
        state = "read" if ident in read else ("uncited" if not clauses else None)
        out.append((ident, part_two, clauses, differences, state, reach_of(part_two, files)))
    out.sort(key=lambda row: -row[5])
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--count", action="store_true")
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--row")
    args = parser.parse_args()
    table = judge()
    owed = [r for r in table if r[4] != "read" and (r[3] or r[4] == "uncited")]
    if args.count:
        print(f"differ  {sum(1 for row in owed if row[3])}")
        print(f"uncited {sum(1 for row in owed if not row[3])}")
        return 0
    if args.row:
        for ident, part_two, clauses, differences, state, _ in table:
            if ident != args.row:
                continue
            print(f"{ident}  (ISO 19005-2 {part_two}; cites {', '.join(clauses) or 'nothing'})")
            for clause, earlier, added, dropped in differences:
                print(f"\n== ISO 32000-2 {clause} / ISO 32000-1:2008 {earlier}")
                for sentence in added:
                    print(f"  only in 32000-2: {sentence}")
                for sentence in dropped:
                    print(f"  only in 32000-1: {sentence}")
        return 0
    for ident, part_two, clauses, differences, state, files in table:
        if not args.all and (state == "read" or not (differences or state == "uncited")):
            continue
        label = state or ("differs" if differences else "agrees")
        detail = ", ".join(
            f"{c}({len(a)}+/{len(d)}-)" for c, _, a, d in differences
        )
        print(f"{label:8} {files:3} {ident}  [19005-2 {part_two}] {detail}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
