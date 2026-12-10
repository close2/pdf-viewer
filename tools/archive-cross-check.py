#!/usr/bin/env python3
"""Every file the PDF/A converter writes, judged by this tree's validator and by veraPDF.

The corpus gate (`crates/pdf-archive/tests/corpus.rs`) holds this tree's validator to the verdicts
veraPDF's authors intended for *source* files, and `tools/verapdf-census.py` puts the outputs of the
real producers' census through veraPDF alone. Neither asks both validators about the same output.
This does (ADR 5821):

1. **convert** every PDF under the roots at every target, through the converter's own entry point
   (`quorra-transform archive <in> --to <target> -o <out>`, release build), each run bounded by a
   wall-clock timeout and an address-space limit, and keeps each output under
   `<work>/outputs/cross/<flavour>/<corpus>/<path in the corpus>`;
2. **judge** each output with `pdf_archive::check` (`crates/pdf-archive/examples/judge.rs`);
3. **validate** each output with veraPDF at the same flavour, through `tools/verapdf-census.py`'s
   own bounded runner, so the two scripts cannot read veraPDF's report two ways;
4. **compare**, by row: a veraPDF rule whose clause no row this tree failed cites, and a row this
   tree failed whose clause no veraPDF rule names.

**Neither verdict is the answer** (`CLAUDE.md` principle 5). A disagreement is a question for the
clause, and a row on a clause this tree names as not checked is counted apart, as the census does:
it may be a requirement this tree never held the file to rather than a contrary reading.

    python3 -I -B tools/archive-cross-check.py <work> [--jobs 8] [--stage all]

`<work>` must be empty or absent when the conversion stage runs. The stages after `convert` read
what the earlier ones wrote, so `--stage report` re-prints without running anything. The binaries
are built here and taken from cargo's own report of where it put them (trap 15).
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
import time
from collections import defaultdict
from pathlib import Path

TREE = Path(__file__).resolve().parent.parent
TARGETS = ["2b", "2u", "2a", "4", "4f", "4e"]
ROOTS = ["doc/corpora", "doc/veraPDF-corpus"]
CITATION = re.compile(r"ISO 19005-(\d+) section ([0-9]+(?:\.[0-9]+)*)")
PROFILE = "cross"


def census_module():
    """`tools/verapdf-census.py`, loaded by path: its veraPDF runner is the one this reuses."""
    spec = importlib.util.spec_from_file_location("verapdf_census", TREE / "tools/verapdf-census.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules["verapdf_census"] = module
    # A module loaded by path is compiled and cached like any import, which would leave
    # `tools/__pycache__` in the worktree for `git status` to report; nothing here gains from the
    # cache, since the module is read once per run.
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


def build() -> tuple[Path, Path]:
    """Builds the converter, its workers and the judge, and returns the converter's and the
    judge's paths as cargo reported them."""
    command = [
        "cargo", "build", "--release", "--message-format", "json-render-diagnostics",
        "-p", "quorra-transform", "-p", "pdf-sandbox", "-p", "pdf-archive",
        "--bins", "--example", "judge",
    ]
    environment = dict(os.environ, CARGO_INCREMENTAL="0")
    done = subprocess.run(
        command, cwd=TREE, stdout=subprocess.PIPE, env=environment, text=True, check=False
    )
    if done.returncode != 0:
        raise SystemExit(f"cargo build exited {done.returncode}")
    found: dict[str, Path] = {}
    for line in done.stdout.splitlines():
        message = json.loads(line)
        if message.get("reason") == "compiler-artifact" and message.get("executable"):
            found[message["target"]["name"]] = Path(message["executable"])
    for name in ("quorra-transform", "quorra-transform-worker", "judge"):
        if name not in found:
            raise SystemExit(f"cargo built no {name}")
    return found["quorra-transform"], found["judge"]


def sources(roots: list[Path]) -> list[tuple[str, Path, str]]:
    """Every PDF under the roots as (corpus, path, path in the corpus), in a stable order."""
    found = []
    for root in roots:
        # `doc/corpora`'s members are links to directories, which `rglob` does not enter.
        for directory, _subdirectories, files in os.walk(root, followlinks=True):
            for file in files:
                path = Path(directory) / file
                if path.suffix.lower() == ".pdf" and path.is_file():
                    found.append((root.name, path, str(path.relative_to(root))))
    found.sort()
    return found


def limited(memory: int):
    """The address-space bound each conversion runs under."""

    def apply() -> None:
        resource.setrlimit(resource.RLIMIT_AS, (memory, memory))

    return apply


def convert_one(
    converter: Path, source: Path, output: Path, target: str, timeout: float, memory: int
) -> tuple[int | str, float, str]:
    """One conversion: its exit status (or why it has none), its seconds, stderr's last line."""
    output.parent.mkdir(parents=True, exist_ok=True)
    started = time.monotonic()
    try:
        done = subprocess.run(
            [str(converter), "archive", str(source), "--to", target, "-o", str(output)],
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.PIPE,
            timeout=timeout,
            preexec_fn=limited(memory),
            check=False,
        )
    except subprocess.TimeoutExpired:
        output.unlink(missing_ok=True)
        return "timeout", time.monotonic() - started, ""
    said = done.stderr.decode("utf-8", "replace").strip().splitlines()
    status: int | str = done.returncode if done.returncode >= 0 else f"signal {-done.returncode}"
    last = said[-1][:200].replace("\t", " ") if said else ""
    return status, time.monotonic() - started, last


def stage_convert(work: Path, converter: Path, arguments) -> None:
    """Every source at every target, written to `conversions.tsv` as it finishes."""
    if work.exists() and any(work.iterdir()):
        raise SystemExit(f"{work} is not empty; the conversion stage writes into an empty directory")
    work.mkdir(parents=True, exist_ok=True)
    roots = [(TREE / root) for root in arguments.roots]
    jobs = []
    for corpus, path, relative in sources(roots):
        for target in arguments.targets:
            output = work / "outputs" / PROFILE / target / corpus / relative
            jobs.append((corpus, relative, target, path, output))
    print(f"convert: {len(jobs)} conversions at {arguments.jobs} at once", flush=True)
    memory = arguments.memory_gib << 30
    with (work / "conversions.tsv").open("w", encoding="utf-8") as table:
        with concurrent.futures.ThreadPoolExecutor(max_workers=arguments.jobs) as pool:
            running = {
                pool.submit(
                    convert_one, converter, path, output, target, arguments.timeout, memory
                ): (corpus, relative, target, output)
                for corpus, relative, target, path, output in jobs
            }
            for done, future in enumerate(concurrent.futures.as_completed(running), 1):
                corpus, relative, target, output = running[future]
                status, seconds, last = future.result()
                written = "written" if output.is_file() else "none"
                table.write(
                    f"{corpus}\t{relative}\t{target}\t{status}\t{seconds:.2f}\t{written}\t{last}\n"
                )
                if done % 1000 == 0:
                    print(f"convert: {done} of {len(jobs)}", flush=True)


def written_outputs(work: Path) -> list[tuple[str, str, str, Path]]:
    """(corpus, path in the corpus, target, output) for every conversion that wrote a file."""
    rows = []
    for line in (work / "conversions.tsv").read_text(encoding="utf-8").splitlines():
        corpus, relative, target, _status, _seconds, written, *_ = line.split("\t")
        if written == "written":
            rows.append((corpus, relative, target, work / "outputs" / PROFILE / target / corpus / relative))
    rows.sort()
    return rows


def stage_judge(work: Path, judge: Path, arguments) -> None:
    """This tree's verdict on every output, into `ours.tsv`."""
    pairs = "".join(f"{output}\t{target}\n" for _c, _r, target, output in written_outputs(work))
    with (work / "ours.tsv").open("w", encoding="utf-8") as table:
        done = subprocess.run(
            [str(judge), "--threads", str(arguments.jobs)],
            input=pairs,
            stdout=table,
            text=True,
            check=False,
        )
    if done.returncode != 0:
        raise SystemExit(f"judge exited {done.returncode}")


def stage_verapdf(work: Path, arguments) -> None:
    """veraPDF's verdict on every output, into `verapdf.json`."""
    census = census_module()
    verapdf = shutil.which("verapdf")
    if verapdf is None:
        raise SystemExit("veraPDF is not on PATH")
    chunks = []
    by_flavour = defaultdict(list)
    for corpus, relative, target, output in written_outputs(work):
        by_flavour[target].append(census.Output(output, PROFILE, target, corpus, relative))
    for flavour, files in sorted(by_flavour.items()):
        for start in range(0, len(files), arguments.chunk):
            chunks.append((flavour, files[start : start + arguments.chunk]))
    print(f"veraPDF: {sum(map(len, by_flavour.values()))} outputs in {len(chunks)} runs", flush=True)
    verdicts = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=arguments.verapdf_jobs) as pool:
        running = [
            pool.submit(census.validate, verapdf, flavour, files, arguments.heap, arguments.timeout)
            for flavour, files in chunks
        ]
        for future in concurrent.futures.as_completed(running):
            verdicts.update(future.result())
    serialised = {
        str(path): {
            "compliant": verdict.compliant,
            "unfinished": verdict.unfinished,
            "failed": [[f.rule, f.part, f.clause, f.checks] for f in verdict.failed],
        }
        for path, verdict in verdicts.items()
    }
    (work / "verapdf.json").write_text(json.dumps(serialised, indent=0), encoding="utf-8")


def clause_of(citation: str) -> tuple[str, str] | None:
    """(part, clause) of one of this tree's citations, or `None` where it cites no ISO 19005."""
    found = CITATION.search(citation)
    return (found.group(1), found.group(2)) if found else None


def under(clause: tuple[str, str], other: tuple[str, str]) -> bool:
    """Whether two clauses are the same, or one is a subclause of the other."""
    if clause[0] != other[0]:
        return False
    a, b = clause[1], other[1]
    return a == b or a.startswith(b + ".") or b.startswith(a + ".")


def stage_report(work: Path) -> int:
    """The two verdicts side by side, and the disagreements by row."""
    ours: dict[str, dict] = defaultdict(lambda: {"verdict": None, "failed": [], "unchecked": []})
    for line in (work / "ours.tsv").read_text(encoding="utf-8").splitlines():
        path, _target, kind, first, second = (line.split("\t") + ["", ""])[:5]
        if kind == "verdict":
            ours[path]["verdict"] = first
        else:
            ours[path][kind].append((first, second))
    theirs = json.loads((work / "verapdf.json").read_text(encoding="utf-8"))
    conversions = (work / "conversions.tsv").read_text(encoding="utf-8").splitlines()
    statuses = defaultdict(int)
    for line in conversions:
        statuses[line.split("\t")[3]] += 1

    outputs = written_outputs(work)
    tally = defaultdict(int)
    veras_only = defaultdict(list)
    ours_only = defaultdict(list)
    lines = []
    for corpus, relative, target, output in outputs:
        mine = ours[str(output)]
        vera = theirs.get(str(output), {"compliant": None, "unfinished": "not run", "failed": []})
        name = f"{target} {corpus}/{relative}"
        if mine["verdict"] not in ("conforms", "fails") or vera["unfinished"]:
            tally["unanswered"] += 1
            lines.append(f"unanswered\t{name}\tours {mine['verdict']}\tveraPDF {vera['unfinished']}")
            continue
        tally[f"ours {mine['verdict']}, veraPDF {'compliant' if vera['compliant'] else 'fails'}"] += 1
        my_clauses = [c for c in (clause_of(cite) for _id, cite in mine["failed"]) if c]
        unchecked = [c for c in (clause_of(cite) for _id, cite in mine["unchecked"]) if c]
        for rule, part, clause, _checks in vera["failed"]:
            if not any(under((part, clause), mine_) for mine_ in my_clauses):
                in_part = any(
                    part == u[0] and (clause == u[1] or clause.startswith(u[1] + ".")) for u in unchecked
                )
                veras_only[(rule, in_part)].append(name)
                lines.append(f"veraPDF-only\t{name}\t{rule}\t{'checked-in-part' if in_part else 'checked-whole'}")
        vera_clauses = [(part, clause) for _r, part, clause, _c in vera["failed"]]
        for row, cite in mine["failed"]:
            clause = clause_of(cite)
            if clause is None or not any(under(clause, theirs_) for theirs_ in vera_clauses):
                ours_only[(row, cite)].append(name)
                lines.append(f"ours-only\t{name}\t{row}\t{cite}")
    (work / "disagreements.tsv").write_text("".join(f"{line}\n" for line in lines), encoding="utf-8")

    print(f"conversions: {len(conversions)}; exit statuses " + ", ".join(
        f"{status} {count}" for status, count in sorted(statuses.items(), key=lambda kv: str(kv[0]))
    ))
    print(f"outputs written: {len(outputs)}")
    for verdicts, count in sorted(tally.items()):
        print(f"  {verdicts}: {count}")
    print(f"disagreements: {len(veras_only)} veraPDF rules this tree fails on no clause near, "
          f"{len(ours_only)} rows of this tree's veraPDF fails on no clause near")
    print("\nveraPDF fails, this tree fails nothing at that clause (rule, outputs, first):")
    for (rule, in_part), names in sorted(veras_only.items(), key=lambda kv: (-len(kv[1]), kv[0])):
        mark = " [checked in part here]" if in_part else ""
        print(f"  {rule}{mark}: {len(names)}  {names[0]}")
    print("\nthis tree fails, veraPDF fails nothing at that clause (row, outputs, first):")
    for (row, cite), names in sorted(ours_only.items(), key=lambda kv: (-len(kv[1]), kv[0])):
        print(f"  {row} ({cite}): {len(names)}  {names[0]}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("work", type=Path)
    parser.add_argument("--stage", default="all", choices=["all", "convert", "judge", "verapdf", "report"])
    parser.add_argument("--roots", nargs="+", default=ROOTS)
    parser.add_argument("--targets", type=lambda s: s.split(","), default=TARGETS)
    parser.add_argument("--jobs", type=int, default=8, help="conversions, and judge threads, at once")
    parser.add_argument("--timeout", type=float, default=120.0, help="seconds per file")
    parser.add_argument("--memory-gib", type=int, default=8, help="address space per conversion")
    parser.add_argument("--verapdf-jobs", type=int, default=4)
    parser.add_argument("--chunk", type=int, default=50, help="files per veraPDF process")
    parser.add_argument("--heap", default="2000m", help="each veraPDF process's -Xmx")
    arguments = parser.parse_args()
    if not 1 <= arguments.jobs <= 16 or not 1 <= arguments.verapdf_jobs <= 16:
        raise SystemExit("--jobs and --verapdf-jobs are 1 to 16, so that the run stays bounded")
    if unknown := set(arguments.targets) - set(TARGETS):
        raise SystemExit(f"--targets: no such target {sorted(unknown)}")
    work = arguments.work.resolve()
    stage = arguments.stage
    if stage in ("all", "convert", "judge"):
        converter, judge = build()
    if stage in ("all", "convert"):
        stage_convert(work, converter, arguments)
    if stage in ("all", "judge"):
        stage_judge(work, judge, arguments)
    if stage in ("all", "verapdf"):
        stage_verapdf(work, arguments)
    return stage_report(work) if stage in ("all", "report") else 0


if __name__ == "__main__":
    sys.exit(main())
