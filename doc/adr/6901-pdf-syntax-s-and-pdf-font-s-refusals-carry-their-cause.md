# 6901 — pdf-syntax's and pdf-font's refusals carry their cause

Session 2837. Status: **accepted**. Context: review 2315 finding E15's remainder (ADRs 6653, 6846
and 6885, which did `pdf-archive-convert`, `pdf-pki`, `pdf-signature` and `pdf-transform`);
CLAUDE.md principle 1 (every error typed and propagated). Code: `pairs::NoPairs::Table`,
`stretch::StretchError::Cff`, `embed::Refusal::Cff`, `shipped_program::NotEmbedded::{NoShippedFace,
NotFitted}`, `as_read::Apart` (`crates/pdf-font/src/`), and the sites in `pdf-syntax`'s `parser.rs`,
`xref.rs`, `linearize.rs`, `file.rs`, `write.rs`, `crypt.rs`, `serialize.rs` and
`document/object_streams.rs`. Tests: `a_table_that_does_not_read_says_why`,
`a_program_that_does_not_open_says_why`, `a_program_that_does_not_open_is_not_a_glyph_apart`.

## Context

`pdf-syntax` held 16 `map_err(|_| ..)`-shaped sites (`map_err` and `unwrap_or_else`), `pdf-font`
about 59 outside its tests. These are the parsers untrusted bytes reach first. In `pdf-font` a
`skrifa` `ReadError` or a `CffError` became a constant (`NoPairs::Unreadable`,
`StretchError::Unreadable("CFF")`, `Refusal::Malformed("CFF ")`, `NotEmbedded::NoShippedFace`,
`NotEmbedded::WidthsNotTheFaces`), and `as_read::sfnt_draws_alike` answered glyph 0 for a program
that did not open and for two programs of different glyph counts alike.

## Decision

Each site is one of ADR 6885's kinds, and says which at the site:

1. **Carried.** `NoPairs::Table(ReadError)` beside `Unreadable`, which keeps meaning "read, and
   states what this reader cannot apply"; every `GPOS` and `kern` reading that dropped a
   `ReadError` through `let Ok(..) else` carries it too. `StretchError::Cff` and `Refusal::Cff`
   hold `CffError`. `NotEmbedded::NoShippedFace` holds the loader's `FontError`, and
   `NotEmbedded::NotFitted` the fitting's `NotFitted` beside `WidthsNotTheFaces`, which keeps the
   two refusals made before any fitting. `NotAsRead::Unreadable`'s sentence names the reader's
   refusal. `sfnt_draws_alike` answers `Apart::{Glyph, Count, Unread}`.
2. **A silent default typed.** A `GPOS` table that is present and does not read was read as no
   `GPOS`, and the program kerned by its `kern` table or not at all; it is now declined as a
   `kern` table that does not read already was (ADR 6902).
3. **Uniform.** A password `SASLprep` refuses (`crypt.rs`): `stringprep`'s error names the
   prohibited character, a fact about the secret. A poisoned cursor lock (`file.rs`):
   `PoisonError` holds the guard. The Type 1 walk's `Stop`: the walk's answer is what it found.
4. **Not read back.** An object stream whose filters refuse is remembered as
   `ExpansionFailure::Undecodable` with no cause: the `StreamRefusal` was logged as its repair
   where it was met, and nothing reads the record's cause.
5. **A count or a width.** `try_from` of an integer and `try_into` of a slice refuse for one
   reason, which the variant names: 11 in `pdf-syntax` (two of them with a repair class), 38 in
   `pdf-font`, two of them slice widths. `TryReserveError`'s two kinds both mean `NoRoom`, which stays `Copy` for the
   host that reads its length back out of an `io::Error`.

`serialize.rs`'s carrier number cannot refuse (`Assembly::push` bounds the slots) and says so.

## Consequences

`NoPairs` loses `Copy` and `Eq` (`phrase` takes `&self`; `pdf-model`'s one copy is a `clone`), and
`NotEmbedded` loses `Copy` and `Eq` (`pdf-model` compares it with `==`, unchanged). The other
variants are additions to `#[non_exhaustive]` enums. `write::real` writing `0` for a non-finite
value a caller synthesised is a silent default this ADR leaves in place: `write::object` is
infallible and public, and no value the parser builds reaches it.
