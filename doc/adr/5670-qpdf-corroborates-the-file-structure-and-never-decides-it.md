# 5670 — qpdf corroborates a written file's structure and never decides it

Session 2683. Status: **accepted**.
Context: review 2308 T05; `CLAUDE.md` principle 5; ISO 32000-2 §7.3.10, §7.5.4, §7.5.5, §7.5.6 and
Table 15.

## Context

Twelve assertions in `pdf-transform`'s `merge`, `optimize`, `split`, `pages` and `writer` tests
failed when `qpdf --check` refused a file this program wrote, and passed with nothing judged where
qpdf was not installed. Each file's module comment already called qpdf "evidence about the reading
and never its definition"; the assertions made it the definition, and four tests
(`qpdf_accepts_…`) had no other assertion.

## Decision

`tests/support/mod.rs::file_structure_faults` states what §7.5 requires of the bytes, read by this
tree's own reader: `startxref` and the `/Prev` chain read without the table being rebuilt, cut or
short of an entry (§7.5.5, §7.5.6, §7.5.8.2); the bytes at every in-use offset are that object's
`N G obj` header (§7.5.4 with §7.3.10); no object is numbered at or past `/Size` (Table 15); and
every object the table names loads without a repair. `assert_file_structure` asserts that list
empty and prints qpdf's verdict beside it — accepted, refused ("a question for §7.5 rather than a
verdict") or not run. The twelve sites call it, the five private `qpdf_accepts` copies are gone, and
the four tests are named for what they now assert (`…_holds_the_file_structure`).

## Consequences

- The verdict no longer depends on the machine: the structure is asserted where qpdf is absent.
- `merge::the_file_structure_check_names_an_offset_that_misses_its_object` shows the check can
  fail: one byte inserted after the header moves every object past its entry, and §7.5.4 is named.
- A qpdf refusal is visible in `--nocapture` output and in a failing test's captured output, and
  `foreign_corpus.rs` stays the place where foreign readers are compared on purpose.
- The `/Size` check is the weaker half of Table 15's sentence (nothing past it), because whether a
  free entry at the highest number is "defined" is not something the sentence settles.
