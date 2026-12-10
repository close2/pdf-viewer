# 5893 — A note's Rust path is read whole, and a quotation mark inside code is code

Session 2711. Status: **accepted**.
Context: ADRs 1273, 5837, 5861; ISO 32000-2 §9.4.3, §11.7.2.

## Context

Round 2707 found §11.7.2's note naming `Unsupported::BlackGeneration` as live after ADR 2549
removed the variant. Its check of the backticked names in notes was a script that asked whether
the *last segment* is declared anywhere, and a struct `BlackGeneration` still is — so the check
passed the name it was written to catch. `conformance::names` (ADR 1273) reads only doc comments,
by their last two segments, and nothing read the ledger's notes at all.

`verbatim` (ADR 5837) took §9.4.3's operator `"`, written as code, for an opening quotation mark:
the span ran to the next real mark, the prose between was reported as an `absent` quotation, and
the real quotation after it was lost.

## Decision

1. **`names` reads every ledger note, and reads a path whole** (`Index::reach_of_whole`): each
   segment has to be declared under the one before it, left to right, until the left side is a
   name with no members the index reads (a function, a field). An item counts as under a module
   when its file sits in that module's directory, so `colour::rgb_to_ink` for a function in
   `colour/ink_search.rs` is true and `image::adobe_transform` for `pdf-sandbox`'s JPEG reader is
   not. `Box`, `Option`, `Result`, `String`, `ToString` and `Vec` are the standard library's, by
   name. The doc-comment sweep keeps its two-segment reading; its reasons are ADR 1273's.
2. **The gate is zero** (`tests/names.rs`), with the retired path planted against the real index.
3. **A quotation mark inside a backticked code span is not a mark** (`quote::code_spans`, by
   Markdown's run-length rule), for every program that reads `quote::quoted_spans`.

## Consequences

The first run found 29 paths in 26 notes: renamed functions, a free function named as a method,
three paths into a module that does not hold the item, five other libraries' items written without
their crate, and two names whose claim had gone false (`PageTarget::Destination`, which ADR 0144
never built, and `SecurityStore::validated_signatures`). Each was corrected against the code. A
path built by a macro or by `build.rs` is invisible to the index and is written so that the note
does not claim the path. Reopened if a note needs such a path and cannot say it otherwise.
