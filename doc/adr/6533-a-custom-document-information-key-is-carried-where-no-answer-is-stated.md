# 6533 — A custom document-information key is carried where no answer is stated

Session 2791. Status: **accepted**. Context: `doc/questions/A2257` (the owner's answer to Q2257),
ADR 6253 (the ranking that asked it), ADR 2680 (`carry`), `doc/questions/A779` (the namespace),
ADR 2681 (the rows' second step), ADR 1269. Code: `crates/pdf-archive-convert/src/config.rs`
(`Unmapped`, `unmapped_key`), `crates/pdf-archive-convert/src/prepare.rs` (the answers where no row
is stated), `crates/pdf-archive-convert/src/prepare/metadata.rs` (the report's sentences). Tests, in
`pdf-archive-convert`'s `archive` suite: `carried_information::a_run_stating_no_answer_carries_a_key_table_349_does_not_define`
(failed first), `carried_information::three_profiles_still_drop_a_key_table_349_does_not_define`,
`a_key_table_349_names_nothing_for_stops_the_run_where_the_operator_said_stop`.

## Decision

ISO 19005-4 section 6.1.3's two rows answer `unmapped` with `carry` wherever nothing states an
answer: a run with no row at either site — no profile, or a profile silent there, as
`refuse-any-loss`, `keep-everything` and `derive-attachments` are — and a row that says nothing
about the key. `stop` is taken only where a row states it. `as-shown`, `as-if-printed` and
`only-metadata-loss` state `discard` and keep it; `state-every-loss` and `no-data-loss` state
`carry` as before.

A value `carry` cannot carry as the dictionary stated it (not a text string, a character XML 1.0's
`Char` production excludes, an empty key) keeps its refusal where nothing names a second step: with
no row, the second step is `stop`, so the run refuses by name with the sentence that names
`on-failure` and `unreadable` (ADR 6253's condition).

## Why the default may carry

Q2257 stated the objection: the decision table admits a rewrite without a profile only where it is
`Mechanical`, or `Stated` as the standard defines it, and the namespace `carry` writes into is this
project's, not the standard's. Table 349's NOTEs name no property for these keys and ISO 19005-4
section 6.7.2 names no namespace. The owner chose option 1 ("why wouldn't we? what's the
downside?"). `carry` loses nothing, because the value goes into the packet byte for byte under a
local name the key's bytes can be recovered from, and it invents no meaning, because the namespace
states only where the value came from (ADR 2680). **The default is therefore the owner's choice, not
a reading of a clause**, and is recorded as one: no sentence of ISO 19005-4 or ISO 32000-2 is cited
for it.

## The words

The report's sentences said "the configuration answers `unmapped = "carry"`", which is false for a
run that stated nothing. Each now adds "or says nothing, which states it", and the refusal for
`stop` says the configuration states it. `ConfigError`'s list of the key's words gains `carry`,
which it had left out.

## Consequences

- The round's record counts the conversions moved: the 29 real sources ADR 6253 found stopped by
  this class, converted at 4, 4f and 4e with no profile, and under `state-every-loss` with its two
  `unmapped` lines removed, so that its rows say nothing.
- An operator who wants the earlier behaviour states `unmapped = "stop"`.
- ADR 6253's question is answered, and its Status line points here.
