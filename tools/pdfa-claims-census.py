#!/usr/bin/env python3
"""Every file of the tree's corpora that claims a part of ISO 19005, judged by this tree and by veraPDF.

The corpus gate (`crates/pdf-archive/tests/corpus.rs`) holds this tree's validator to veraPDF's test
suites, whose files are built one clause at a time, and `tools/archive-cross-check.py` puts the
converter's outputs through both validators. Neither asks about a file somebody else wrote and
called PDF/A. This does (ADR 6557):

1. **claims**: every PDF under the roots is read for the part and conformance its catalog's XMP
   packet states, by `crates/pdf-archive/examples/judge.rs --claimed`, which holds each file that
   claims one of this crate's six targets to that target in the same pass;
2. **expanded**: every PDF is rewritten by qpdf with its object streams expanded and its streams
   decoded, and the result searched for the identification schema's namespace, so that a claim the
   first reader missed is printed rather than dropped (a byte search of the file as written finds
   nothing inside a compressed stream). A planted file, written here with its catalog inside an
   object stream and its packet Flate-encoded, must be named by both readers or the run says so;
3. **verapdf**: veraPDF validates each file that claims a target at that flavour, through
   `tools/verapdf-census.py`'s bounded runner;
4. **report**: the two verdicts side by side per target, and by rule where they differ, matched by
   clause as `tools/archive-cross-check.py` matches them.

**Neither verdict is the answer** (`CLAUDE.md` principle 5): a difference is a question for the
clause. A rule on a clause at which this tree names a requirement as not checked is marked, because
it may be a requirement this tree never held the file to rather than a contrary reading. A file that
claims part 1 or part 3 is counted and not judged: neither part is a text this tree holds
(`crates/pdf-archive/src/target.rs`).

    python3 -I -B tools/pdfa-claims-census.py <work> [--stage all] [--jobs 4]

`<work>` keeps every stage's table, so `--stage report` re-prints without running anything. The
judge is built here and taken from cargo's own report of where it put it (trap 15).
"""

from __future__ import annotations

import argparse
import concurrent.futures
import importlib.util
import json
import os
import re
import resource
import shutil
import subprocess
import sys
import zlib
from collections import defaultdict
from pathlib import Path

TREE = Path(__file__).resolve().parent.parent
TARGETS = ["2a", "2b", "2u", "4", "4e", "4f"]
NAMESPACE = b"www.aiim.org/pdfa/ns/id"
STATED_PART = re.compile(rb"pdfaid:part\s*(?:=\s*[\"']\s*|>\s*)([0-9]+)")
# A row of this tree whose fault veraPDF reports under another clause, with the ruling that reads
# the two as one requirement: the row answers for that clause as well as its own, and the report
# counts every pairing a ruling made, so that a ruling never hides what it paired.
SAME_FAULT = {
    # An undescribed property breaks section 6.6.2.3.1, whose schemas are the predefined ones and
    # those described as section 6.6.2.3.2 requires, and section 6.6.2.3.2 alike; this tree names
    # the second, veraPDF's 6.6.2.3.1-1 the first.
    ("2", "metadata/extension-schemas-embedded"): ("6.6.2.3.1", "ADR 6558"),
}
VERAPDF_CORPUS = "doc/veraPDF-corpus"
# veraPDF's own suites, one clause a file: the corpus gate reads the parts this tree holds, and the
# rest are suites of parts or standards it does not.
SUITES = re.compile(r"^(PDF_A-|PDF_UA-|Isartor)")


def tool(name: str):
    """A sibling script loaded by path, so that one bounded veraPDF runner and one clause matcher
    serve all three tools; `sys.dont_write_bytecode` keeps `tools/__pycache__` out of the tree."""
    sys.dont_write_bytecode = True
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), TREE / "tools" / name)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def default_roots() -> list[Path]:
    """`doc/corpora`, `doc/pdf.js`, and every folder of the veraPDF corpus that is no test suite."""
    roots = [TREE / "doc/corpora", TREE / "doc/pdf.js"]
    corpus = TREE / VERAPDF_CORPUS
    roots += sorted(p for p in corpus.iterdir() if p.is_dir() and not SUITES.match(p.name))
    return roots


def sources(roots: list[Path]) -> list[tuple[str, str, Path]]:
    """Every PDF under the roots as (corpus, path in the corpus, absolute path), in a stable order.
    `doc/corpora`'s members and `doc/pdf.js` are links, which the walk follows."""
    found = []
    for root in roots:
        for directory, _subdirectories, files in os.walk(root, followlinks=True):
            for file in files:
                path = Path(directory) / file
                if path.suffix.lower() == ".pdf" and path.is_file():
                    found.append((root.name, str(path.relative_to(root)), path.absolute()))
    found.sort()
    return found


def build() -> Path:
    """Builds the judge and returns its path as cargo reported it."""
    command = [
        "cargo", "build", "--release", "--message-format", "json-render-diagnostics",
        "-p", "pdf-archive", "--example", "judge",
    ]
    environment = dict(os.environ, CARGO_INCREMENTAL="0")
    done = subprocess.run(
        command, cwd=TREE, stdout=subprocess.PIPE, env=environment, text=True, check=False
    )
    if done.returncode != 0:
        raise SystemExit(f"cargo build exited {done.returncode}")
    for line in done.stdout.splitlines():
        message = json.loads(line)
        if message.get("reason") == "compiler-artifact" and message.get("executable"):
            if message["target"]["name"] == "judge":
                return Path(message["executable"])
    raise SystemExit("cargo built no judge")


def limited(memory: int):
    """The address-space bound each judge and qpdf process runs under."""

    def apply() -> None:
        resource.setrlimit(resource.RLIMIT_AS, (memory, memory))

    return apply


def judge_chunk(judge: Path, paths: list[Path], memory: int, timeout: float) -> str | None:
    """One judge process over `paths`, or `None` where it did not answer for every one."""
    try:
        done = subprocess.run(
            [str(judge), "--claimed", "--threads", "2"],
            input="".join(f"{path}\n" for path in paths),
            capture_output=True,
            text=True,
            timeout=timeout * len(paths),
            preexec_fn=limited(memory),
            check=False,
        )
    except subprocess.TimeoutExpired:
        return None
    claimed = {line.split("\t")[0] for line in done.stdout.splitlines() if "\tclaims\t" in line}
    if done.returncode != 0 or claimed != {str(path) for path in paths}:
        return None
    return done.stdout


def judged(judge: Path, paths: list[Path], memory: int, timeout: float) -> str:
    """A chunk, re-run a file at a time where the chunk did not answer; a file that still does
    not is a `claims` line saying so, never a silent absence."""
    answer = judge_chunk(judge, paths, memory, timeout)
    if answer is not None:
        return answer
    if len(paths) == 1:
        return f"{paths[0]}\tclaims\t-\t-\tjudge did not answer within its bounds\n"
    return "".join(judged(judge, [path], memory, timeout) for path in paths)


def stage_claims(work: Path, judge: Path, found, arguments) -> None:
    """The claim of every PDF, and this tree's verdict on each that names a target: `ours.tsv`."""
    paths = [path for _corpus, _relative, path in found] + [plant(work)]
    chunks = [paths[start : start + 50] for start in range(0, len(paths), 50)]
    memory = arguments.memory_gib << 30
    with concurrent.futures.ThreadPoolExecutor(max_workers=arguments.jobs) as pool:
        answers = pool.map(lambda chunk: judged(judge, chunk, memory, arguments.timeout), chunks)
        (work / "ours.tsv").write_text("".join(answers), encoding="utf-8")


def plant(work: Path) -> Path:
    """A file that claims PDF/A-2b where no byte search of the file as written can see it: its
    catalog inside a Flate-encoded object stream, its packet Flate-encoded. Both readers must name
    it, or the census cannot be trusted to have found the population (trap 13)."""
    packet = (
        b'<?xpacket begin="\xef\xbb\xbf" id="W5M0MpCehiHzreSzNTczkc9d"?>'
        b'<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF '
        b'xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" '
        b'xmlns:pdfaid="http://www.aiim.org/pdfa/ns/id/"><pdfaid:part>2</pdfaid:part>'
        b"<pdfaid:conformance>B</pdfaid:conformance></rdf:Description></rdf:RDF></x:xmpmeta>"
        b'<?xpacket end="w"?>'
    )
    members = [
        b"<< /Type /Catalog /Pages 2 0 R /Metadata 4 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 10 10] >>",
    ]
    offsets, body = [], b""
    for number, member in zip((1, 2, 3), members):
        offsets.append(f"{number} {len(body)} ".encode())
        body += member + b"\n"
    header = b"".join(offsets)
    contents = zlib.compress(header + body)
    encoded = zlib.compress(packet)
    out = bytearray(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n")
    at = {}
    at[4] = len(out)
    out += b"4 0 obj\n<< /Type /Metadata /Subtype /XML /Filter /FlateDecode /Length %d >>\nstream\n" % len(encoded)
    out += encoded + b"\nendstream\nendobj\n"
    at[5] = len(out)
    out += b"5 0 obj\n<< /Type /ObjStm /N 3 /First %d /Filter /FlateDecode /Length %d >>\nstream\n" % (
        len(header), len(contents))
    out += contents + b"\nendstream\nendobj\n"
    at[6] = len(out)
    rows = [(0, 0, 0xFFFF), (2, 5, 0), (2, 5, 1), (2, 5, 2), (1, at[4], 0), (1, at[5], 0), (1, at[6], 0)]
    table = b"".join(bytes([kind]) + field.to_bytes(4, "big") + index.to_bytes(2, "big")
                     for kind, field, index in rows)
    out += (b"6 0 obj\n<< /Type /XRef /Size 7 /W [1 4 2] /Root 1 0 R /Length %d >>\nstream\n"
            % len(table))
    out += table + b"\nendstream\nendobj\nstartxref\n%d\n%%%%EOF\n" % at[6]
    planted = work / "plant" / "claims-2b-out-of-sight.pdf"
    planted.parent.mkdir(parents=True, exist_ok=True)
    planted.write_bytes(bytes(out))
    assert NAMESPACE not in planted.read_bytes(), "the plant must hide its claim from a byte search"
    return planted.absolute()


def expanded_mentions(path: Path, memory: int, timeout: float) -> tuple[str, str, str]:
    """Whether qpdf's expansion of `path` names the identification namespace, the part a
    `pdfaid:part` there states (`-` for none), and whether the expansion or the bytes as written
    were searched."""
    command = ["qpdf", "--object-streams=disable", "--stream-data=uncompress", "--decrypt",
               str(path), "-"]
    try:
        done = subprocess.run(command, capture_output=True, timeout=timeout,
                              preexec_fn=limited(memory), check=False)
        expanded = done.stdout if done.returncode in (0, 3) and done.stdout else None
    except subprocess.TimeoutExpired:
        expanded = None
    how = "expanded"
    if expanded is None:
        # qpdf could not rewrite it: the bytes as written are all there is to search.
        expanded, how = path.read_bytes(), "as written"
    stated = STATED_PART.search(expanded)
    part = stated.group(1).decode() if stated else "-"
    return ("yes" if NAMESPACE in expanded else "no"), part, how


def stage_expanded(work: Path, found, arguments) -> None:
    """The namespace searched for in every PDF's expansion: `expanded.tsv`."""
    paths = [path for _corpus, _relative, path in found] + [plant(work)]
    memory = arguments.memory_gib << 30
    with concurrent.futures.ThreadPoolExecutor(max_workers=arguments.jobs) as pool:
        rows = pool.map(lambda path: (path, *expanded_mentions(path, memory, arguments.timeout)), paths)
        (work / "expanded.tsv").write_text(
            "".join(f"{path}\t{mentions}\t{part}\t{how}\n" for path, mentions, part, how in rows),
            encoding="utf-8")


def read_ours(work: Path):
    """`ours.tsv` as claims by path and judgements by path."""
    claims, verdicts = {}, defaultdict(lambda: {"verdict": None, "failed": [], "unchecked": []})
    for line in (work / "ours.tsv").read_text(encoding="utf-8").splitlines():
        path, kind, *rest = line.split("\t")
        if kind == "claims":
            part, conformance, said = (rest + ["", "", ""])[:3]
            claims[path] = (part, conformance, said if said in TARGETS else None, said)
            continue
        what, first, second = (rest + ["", ""])[:3]
        if what == "verdict":
            verdicts[path]["verdict"] = first
        elif what in ("failed", "unchecked"):
            verdicts[path][what].append((first, second))
    return claims, verdicts


def stage_verapdf(work: Path, found, arguments) -> None:
    """veraPDF at the claimed flavour for every file that claims a target: `verapdf.json`."""
    census = tool("verapdf-census.py")
    verapdf = shutil.which("verapdf")
    if verapdf is None:
        raise SystemExit("veraPDF is not on PATH")
    claims, _verdicts = read_ours(work)
    by_flavour = defaultdict(list)
    for corpus, relative, path in found:
        target = claims.get(str(path), (None, None, None, None))[2]
        if target is not None:
            by_flavour[target].append(census.Output(path, "claimed", target, corpus, relative))
    chunks = [(flavour, files[start : start + 25])
              for flavour, files in sorted(by_flavour.items())
              for start in range(0, len(files), 25)]
    verdicts = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=arguments.verapdf_jobs) as pool:
        running = [pool.submit(census.validate, verapdf, flavour, files, arguments.heap, 120.0)
                   for flavour, files in chunks]
        for future in concurrent.futures.as_completed(running):
            verdicts.update(future.result())
    version = subprocess.run([verapdf, "--version"], capture_output=True, text=True,
                             check=False).stdout.splitlines()[:1]
    serialised = {
        str(path): {
            "compliant": verdict.compliant,
            "unfinished": verdict.unfinished,
            "failed": [[f.rule, f.part, f.clause, f.checks] for f in verdict.failed],
        }
        for path, verdict in verdicts.items()
    }
    serialised["version"] = version[0] if version else "unknown"
    (work / "verapdf.json").write_text(json.dumps(serialised, indent=0), encoding="utf-8")


def stage_report(work: Path, found) -> int:
    """The population, the calibration, and the two verdicts by target and by rule."""
    cross = tool("archive-cross-check.py")
    claims, ours = read_ours(work)
    theirs = json.loads((work / "verapdf.json").read_text(encoding="utf-8"))
    expanded = {}
    for line in (work / "expanded.tsv").read_text(encoding="utf-8").splitlines():
        path, mentions, part, how = line.split("\t")
        expanded[path] = (mentions, part, how)
    planted = str(plant(work))

    by_corpus = defaultdict(int)
    stated = defaultdict(int)
    for corpus, _relative, path in found:
        by_corpus[corpus] += 1
        part, conformance, _target, said = claims.get(str(path), ("-", "-", None, "no line"))
        if part != "-":
            stated[(part, conformance)] += 1
    print(f"PDFs read: {len(found)} (" + ", ".join(f"{c} {n}" for c, n in sorted(by_corpus.items())) + ")")
    print("identification stated (part, conformance: files): " + ", ".join(
        f"{p}{'' if c == '-' else c}: {n}" for (p, c), n in sorted(stated.items())))

    unread = [(corpus, relative, path) for corpus, relative, path in found
              if expanded.get(str(path), ("no",))[0] == "yes"
              and claims.get(str(path), ("-",))[0] == "-"]
    plant_claim = claims.get(planted, ("-", "-", None, "no line"))
    print(f"calibration: the plant is read here as part {plant_claim[0]} conformance "
          f"{plant_claim[1]}, and its expansion states part {expanded.get(planted, ('', '-'))[1]}")
    stating = [entry for entry in unread if expanded[str(entry[2])][1] != "-"]
    print(f"namespace in a file's expansion and no part read here: {len(unread)}, of which "
          f"{len(stating)} state a pdfaid:part there:")
    for corpus, relative, path in stating:
        said = claims.get(str(path), ("", "", None, "no line"))[3]
        print(f"  {corpus}/{relative}: part {expanded[str(path)][1]} in the expansion; here {said}")

    tally = defaultdict(int)
    veras_only = defaultdict(list)
    ours_only = defaultdict(list)
    both = defaultdict(int)
    ruled = defaultdict(int)
    lines = []
    for corpus, relative, path in found:
        part, _conformance, target, _said = claims.get(str(path), ("-", "-", None, ""))
        if target is None:
            continue
        name = f"{corpus}/{relative}"
        mine = ours[str(path)]
        vera = theirs.get(str(path), {"compliant": None, "unfinished": "not run", "failed": []})
        if mine["verdict"] not in ("conforms", "fails") or vera["unfinished"]:
            tally[(target, "unanswered")] += 1
            lines.append(f"unanswered\t{target}\t{name}\tours {mine['verdict']}\tveraPDF {vera['unfinished']}")
            continue
        tally[(target, f"ours {mine['verdict']}, veraPDF {'compliant' if vera['compliant'] else 'fails'}")] += 1
        my_clauses = [c for c in (cross.clause_of(cite) for _id, cite in mine["failed"]) if c]
        by_ruling = [((part, SAME_FAULT[(part, row)][0]), SAME_FAULT[(part, row)][1], row)
                     for row, _cite in mine["failed"] if (part, row) in SAME_FAULT]
        unchecked = [c for c in (cross.clause_of(cite) for _id, cite in mine["unchecked"]) if c]
        for rule, rule_part, clause, _checks in vera["failed"]:
            if any(cross.under((rule_part, clause), mine_) for mine_ in my_clauses):
                both[(part, rule)] += 1
                continue
            pairing = next((r for r in by_ruling if cross.under((rule_part, clause), r[0])), None)
            if pairing is not None:
                ruled[(part, pairing[2], rule, pairing[1])] += 1
                continue
            in_part = any(rule_part == u[0] and (clause == u[1] or clause.startswith(u[1] + "."))
                          for u in unchecked)
            veras_only[(part, rule, in_part)].append(name)
            lines.append(f"veraPDF-only\t{target}\t{name}\t{rule}\t{'checked-in-part' if in_part else 'checked-whole'}")
        vera_clauses = [(rule_part, clause) for _r, rule_part, clause, _c in vera["failed"]]
        for row, cite in mine["failed"]:
            clause = cross.clause_of(cite)
            if clause is not None and any(cross.under(clause, theirs_) for theirs_ in vera_clauses):
                continue
            ruling = SAME_FAULT.get((part, row))
            if ruling is not None and any(cross.under((part, ruling[0]), theirs_) for theirs_ in vera_clauses):
                ruled[(part, row, f"ISO 19005-{part} {ruling[0]}", ruling[1])] += 1
                continue
            ours_only[(part, row, cite)].append(name)
            lines.append(f"ours-only\t{target}\t{name}\t{row}\t{cite}")
    (work / "disagreements.tsv").write_text("".join(f"{line}\n" for line in lines), encoding="utf-8")

    print(f"\nveraPDF: {theirs.get('version', 'unknown')}")
    print("verdicts, by the target each file claims:")
    for (target, verdicts), count in sorted(tally.items()):
        print(f"  {target}: {verdicts}: {count}")
    for part in ("2", "4"):
        print(f"\npart {part}, by rule (a rule both fail is not listed; files, first):")
        agreed = sum(n for (p, _rule), n in both.items() if p == part)
        print(f"  a veraPDF rule this tree also fails at its clause: {agreed} (rule, file) pairs")
        for (p, row, rule, ruling), count in sorted(ruled.items()):
            if p == part:
                print(f"  paired by {ruling}: {row} with veraPDF's {rule}: {count} (rule, file) pairs")
        print("  veraPDF fails, this tree fails nothing at that clause:")
        for (p, rule, in_part), names in sorted(veras_only.items(), key=lambda kv: (-len(kv[1]), kv[0])):
            if p == part:
                mark = " [a requirement here unchecked at that clause]" if in_part else ""
                print(f"    {rule}{mark}: {len(names)}  {names[0]}")
        print("  this tree fails, veraPDF fails nothing at that clause:")
        for (p, row, cite), names in sorted(ours_only.items(), key=lambda kv: (-len(kv[1]), kv[0])):
            if p == part:
                print(f"    {row} ({cite}): {len(names)}  {names[0]}")
    print(f"\nevery disagreement, one a line: {work / 'disagreements.tsv'}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("work", type=Path)
    parser.add_argument("--stage", default="all",
                        choices=["all", "claims", "expanded", "verapdf", "report"])
    parser.add_argument("--roots", nargs="+", type=Path, default=None)
    parser.add_argument("--jobs", type=int, default=4, help="judge and qpdf processes at once")
    parser.add_argument("--timeout", type=float, default=120.0, help="seconds per file")
    parser.add_argument("--memory-gib", type=int, default=6, help="address space per process")
    parser.add_argument("--verapdf-jobs", type=int, default=2)
    parser.add_argument("--heap", default="2000m", help="each veraPDF process's -Xmx")
    arguments = parser.parse_args()
    if not 1 <= arguments.jobs <= 16 or not 1 <= arguments.verapdf_jobs <= 16:
        raise SystemExit("--jobs and --verapdf-jobs are 1 to 16, so that the run stays bounded")
    work = arguments.work.resolve()
    work.mkdir(parents=True, exist_ok=True)
    found = sources([root.absolute() for root in (arguments.roots or default_roots())])
    stage = arguments.stage
    if stage in ("all", "claims"):
        stage_claims(work, build(), found, arguments)
    if stage in ("all", "expanded"):
        stage_expanded(work, found, arguments)
    if stage in ("all", "verapdf"):
        stage_verapdf(work, found, arguments)
    return stage_report(work, found) if stage in ("all", "report") else 0


if __name__ == "__main__":
    sys.exit(main())
