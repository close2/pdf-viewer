# 2315 — An error-handling audit against principle 1

A read-only round over main at `6485f55b4`. Principle 1 asks that no error be swallowed silently,
that every error be typed and propagated, that no `unwrap` or `expect` stand outside a provable
case, and that nothing be a placeholder. The repair census (`tools/conformance/tests/repair_census.rs`,
ADRs 3477 and 3574) already holds the `unwrap_or`, `.ok()` and `.clamp(` defaults of the three reader
crates; this audit read what it does not. The findings are in
[`2315-error-handling-audit/findings.json`](2315-error-handling-audit/findings.json), in review
2038's schema with a severity, a failing test and a fix group: **17 findings, none high, 8 medium,
9 low**. Reviews 2307 to 2313 were checked for overlap and none of theirs is filed again.

## Method

A pattern census (a script, not a parser) over every non-test Rust source of `crates/` and
`raster/crates/`, cutting `#[cfg(test)]` and `#[test]` items by brace depth: `let _ =`, `.ok();`,
`.unwrap_or_default()`, `filter_map(Result::ok)`, `Err(_) =>`, `catch_unwind`, `.unwrap()`,
`.expect(`, `panic!`, `unreachable!`, `todo!`/`unimplemented!`, `TODO`/`FIXME` comments,
`map_err(|_| ..)`, `Box<dyn Error>`, `Result<_, String>`, and `if let Ok(` — 3 019 hits. The census
was calibrated against the workspace lints rather than trusted: its zero for `.unwrap()` matched
`unwrap_used = "warn"` under `-D warnings`, and every raw `.unwrap()` in the tree was confirmed to
sit in a test module. Three Sonnet subagents then read every hit of one class each — the discarded
errors (208 rows), the `String` and cause-dropping errors, and every `expect`/`panic!`/`unreachable!`
(183 hits) — and each row that became a finding was re-read here. The `let _ =` hits of the reader
and confined crates (about ninety) were read here directly. Indexing was censused per crate and sampled.

## What holds

- **No `unwrap`, no `todo!`, no `unimplemented!`, no `catch_unwind`, no placeholder** in non-test
  code. The one `TODO` the census found is Unicode's character name MONGOLIAN TODO SOFT HYPHEN; the
  functions that return a constant are the non-Unix and non-Linux sides of `confined-transport`,
  each documented as such.
- **Every `expect` and `panic!` carries an argument**, which the workspace lints enforce; none of the
  26 judged on their merits is wrong (19 sound, 5 weak — E17). 71 are in build scripts over
  committed data.
- **`let _ =` is deliberate almost everywhere**: child `kill`/`wait` on teardown, channel sends to a
  receiver that may have gone, thread-local `try_with`, the temporary file removed after a failed
  write — each beside a comment or self-evidently a best effort. Of 208 `Err(_) =>`, `.ok();`,
  `filter_map` and `if let Ok` rows, 91 say why and 107 drop an uninformative error.
- **`pdf-syntax` and `pdf-model` map no cause away**: their `map_err(|_| ..)` sites convert
  `TryFromIntError`, `Utf8Error`, a poisoned lock or `try_reserve` into a named variant.

## What does not

- **The census's reach (E01, E02).** It stops reading a file at its first test module, which hides
  1 042 lines of `pdf-font/src/metrics.rs` and 18 unaccounted sites there; and it reads three crates
  while `pdf-colour` reads the file's shadings, functions and colour spaces itself (274 sites).
- **Silent repairs and fail-open discards (E03, E05–E11).** A shading `/Matrix` is filtered to its
  numbers (E03). The XFA redaction's shared-binding check passes where it cannot follow the binding
  (E05); applicability reads an unsearchable CRL as "not listed" against its own documentation (E06);
  the PDF/A embedded-file row skips a file that will not decode (E07); a redacted copy writes `null`
  for an object it could not place (E08).
- **Errors that lose their type (E04, E12–E15).** A font program's decode refusal — a budget refusal
  included — becomes "could not be parsed" (E04). The media worker's and the transport's decoders, the
  host's policy reads and several `pdf-model` APIs return `String` (157 such functions, about 100 reachable as public).
  The archive converter maps typed errors to constant reasons.
- **Panics the lints do not ask about (E16, E17).** `indexing_slicing` and `unreachable` are not
  linted; no reachable index panic was found in the sample, and three `unreachable!`s rest on
  comments.

## Not read

The `BENIGN` rows of the discard classification were the least checked; about nine
`if let Ok(catalog) = document.catalog()` sites in `pdf-archive`, `pdf-transform` and
`pdf-signature` were classed benign on the assumption that a missing `/Root` is reported once
elsewhere, which was confirmed for `pdf-model` only. About a hundred `map_err(|_| ..)` sites in
`pdf-signature`, `pdf-pki` and `pdf-transform` beyond the sample. `pdf-model`'s 536 index lines
beyond a sample. The `unwrap_or_default` population outside the three reader crates (the census
holds those inside). Viewer crates' `let _ =` beyond a glance.

## Suggested fix groups, in order

1. **G1-census-reach** (E01) — first, because every later reading of the census trusts it.
2. **G2-repair-channel** (E02, E03) — an ADR placing `pdf-colour` in ADR 3477's population, then its reading.
3. **G4-fail-closed** (E05, E06, E07, E08, E09, E10, E11) — each a few lines; E05 to E07 first.
4. **G3-typed-errors** (E04, E12, E13, E14, E15) — E04 first; the wire decoders before the host.
5. **G5-panic-lints** (E16, E17) — a build round that measures `indexing_slicing` per crate first.
