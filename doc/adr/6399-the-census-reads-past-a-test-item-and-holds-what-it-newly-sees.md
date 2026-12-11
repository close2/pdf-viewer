# 6399 — The census reads past a test item, and holds what it newly sees

Session 2774. Status: **accepted**. Context: CLAUDE.md principle 1; ADR 3574, ADR 3792 (the census
and its ratchet); ADR 6397 (`HELD` re-entered); trap 13; review 2315 finding E01. Code:
`tools/conformance/tests/repair_census.rs` (`code_lines`, `silent_sites`, `REVEALED`, `HELD`);
markers in `pdf-font/src/metrics.rs` and `shown.rs`. Tests: `the_census_counts_a_planted_default_and_its_answers`,
`held_names_only_the_files_that_entered_unread`.

## Context

`code_lines` stopped at the first column-0 `#[cfg(test)]` whose next line did not end in `;`. That is
a test module, as its comment said, but also a `#[cfg(test)]` helper function and a `#[cfg(test)]`
line followed by `#[path = …]`, so the census stopped reading `cff.rs` at line 395 of about 4,100
and `variable_text.rs` at 1452 of about 4,500, besides the eight files E01 named; and lines after a
`mod name;` declaration were numbered two short. Failing first: a site after `#[cfg(test)] mod t { … }`
was not counted. Read whole, the four reader crates hold 133 sites the census had not seen: 81 in
`cff.rs`, 33 in `variable_text.rs`, 18 in `metrics.rs`, 1 in `shown.rs`.

## Decision

Each top-level `#[cfg(test)]` item is blanked to its end — the line that ends it, or the first later
line that begins in column 0 with `}`, `]` or `)` and ends in `}` or `;`, which is where `rustfmt`
ends every top-level item — and the census reads on, every line keeping its number. Requiring test
modules to come last, the finding's alternative, was not taken: it would move code in files other
rounds edit, and a gate on it would still need each item's end.

The newly seen sites are answered or held. `metrics.rs`'s 18, the finding's list, and `shown.rs`'s
one were read: eleven are `None` answers from a program this reader cannot read, or an index of its
own (`// not a repair:`); four end a `/W` or `/W2` read that is logged as `font/cid-widths-malformed`
past the window, and now name that class beside the site; four are repairs — a `/Flags` that is
absent or no unsigned 32-bit integer read as no flag (two sites), an implausible `/Ascent` and
`/Descent` read as the em box, a malformed `/DW2` read as Table 115's default — and stay counted, as
ADR 3574 left a site read as a repair, until their classes are logged. `cff.rs`'s 81 and
`variable_text.rs`'s 33 are held unread. `HELD` may name these three files and `pdf-colour`'s, and
no other.

## Consequences

- A line of a test item's multi-line string that begins in column 0 with a closer and ends in `}` or
  `;` ends the blanking early; the test code after it is then read as code, and a site there fails
  the census by name — the loud direction.
- An indented `#[cfg(test)]` item, inside an `impl`, is still read as code, as before.
- The next reading rounds: `metrics.rs`'s four repairs given their classes, then `cff.rs` and
  `variable_text.rs`, beside `pdf-colour`'s files.
