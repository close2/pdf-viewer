# 2397 — The transform command line, audited as a person scripting it would

Round 2397 was read-only. It ran on main at `8f01d8ddd` and worked in the worktree
`pdf-viewer-audit5`. No `cargo` command ran (brief section 1), so every finding is a reading of the
code, and each names the failing test a fix round writes first.

The findings are in
[`2397-transform-cli-audit/findings.json`](2397-transform-cli-audit/findings.json), in 2335's
schema: 18 findings, 2 high, 6 medium and 10 low.

## What was audited, and how

`quorra-transform` is read as its user meets it: the argument grammar, the usage text, the exit
statuses, what goes to stdout and what to stderr, how outputs are named and put in place, and the
two routes, confined and `--in-process`. The code was read by range:

- `src/bin/quorra-transform.rs`: the parser (`Arguments`), `program`, `run`, `convert`,
  `fall_back`, `plan` and each verb's plan builder, `open_inputs`, `input_spec`, the attachment
  actions, `protection`, the listing and `USAGE` whole;
- `src/bin/quorra-transform/files.rs`, `here.rs` and `route.rs` whole;
- `src/confined.rs`: `Fences::admits` and the broker's pass;
- `src/pattern.rs`: `distinguishes` and `sanitise`;
- `src/lib.rs`: `Exit`, `Refusal::exit`, `Report::exit` and the refusal messages;
- the refusal paths of `render`, `images`, `split`, `attachments`, `redact` and `archive`;
- `tests/verbs.rs`'s harness and `exit_statuses`;
- RFC 0002 sections 4.1 to 4.5; ADRs 0927, 2140 and 3812; `doc/running-the-viewer.md`.

Not read: each verb's document logic past its refusal and output paths, the worker binary past its
start, and `--remedy-sites`' listing. Those are other audits' (2335, 2363, 2320, 2324, 2378).

## What holds

- **The confined route is the default, and `--in-process` says so** on stderr before it parses a
  byte; an unconfined worker says so too (`route.rs`).
- **A failed pass leaves the name as it was** (ADR 3812): outputs are staged with `create_new` and
  renamed at commit, and dropped sinks remove what they staged.
- **stdout carries bytes or JSON, never prose**: warnings, refusals, notes and questions all go
  to stderr, and `--report=json` with `-o -` is refused.
- **Passwords never come from argv**: three descriptor flags, and `merge` with one password and
  several inputs is refused rather than reusing it.
- **An unknown flag is a usage error**, and `--quality` without `--format jpeg`, the encryption
  flags on a verb that writes no whole file, and `--pages` on `merge` are refused by name.
- **Many inputs on a one-input verb** (`render *.pdf`) are refused with the count, not quietly
  narrowed to the first.
- **Multi-file output needs `%d`** for render, images and split.

## The findings, by fix group

**G1 — outputs never replace what the person did not name** (C01, C02, C09).
C01 is the most serious: `attachments --save-all -o dir/` names each file by the document's own
choice, skips the `%d` rule because `%t` is present, and renames over whatever is there. Two
attachments with one name leave one file; an attachment named like the input, saved beside it,
replaces the input; at exit 0. C02 is the operator's version: no verb compares `-o` with an input,
so `merge a.pdf b.pdf -o a.pdf`, `optimize in.pdf -o in.pdf` or a second `merge *.pdf -o all.pdf`
replace the input with no word. C09: the commit is not all-or-nothing as ADR 3812 says.

**G2 — the status and the report say what happened** (C03, C06, C07, C08, C14).
A failing tool and the pass bound exit 1 with the usage printed (C03). Under `-o -` the archive
conversion report, the record ADR 0927 makes a condition of every permitted loss, is printed
nowhere (C06). `--report=json` writes nothing on the error path, so exit 4 sometimes has JSON and
sometimes not (C07). Exit 4 does not say whether files were written (C08), and an installation
failure exits with the document's status 2 (C14). Q1412 asks the owner for the table.

**G3 — the grammar reads what was typed** (C04, C05, C11, C13, C17).
Non-UTF-8 argv panics with status 101 (C04). A flag belonging to another verb is accepted and
ignored at exit 0, `pages --pages 1-3` among them (C05). The colon split of `input_spec` applies to
every verb and RFC 0002's `--input`/`--range` escape is neither built nor tracked (C11). `-` is
opened as a file, there is no `--`, and a valued flag swallows the next flag (C13). Single-valued
flags take their last value silently (C17).

**G4 — the words** (C10, C12, C15, C16, C18).
The usage says `--restrictions=ask` has nobody to ask while the code asks on a terminal (C10); the
module examples name `pdf-transform` (C12); pack read errors read as absence (C15); refusals name
inputs as zero-based `source N` (C16); an attachment refusal prints a Debug rendering (C18).

## Not re-filed

2324-D02 (a partial redaction's status), 2387-Y17 (`-o - --partial-output`), 2378-A01, A03, A04
and A08 (the windows' attachment save), 2385-W06 (unbounded `SINK_OPEN`), 2307-S11 and S14,
2316-R12 (`--restrictions` takes one level), 2363-W05 (the `--object-streams` usage line).

## Owner questions

- `doc/questions/Q1412`: which exit statuses mark a partial result and an internal failure.
- `doc/questions/Q1413`: whether an existing file, and an input, may be replaced by `-o`.
