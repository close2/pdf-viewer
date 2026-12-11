# 6366 — A font program stream that was not decoded keeps its refusal

Session 2770. Status: **accepted**. Context: CLAUDE.md principles 1 and 3; ADRs 0306, 2619, 2636,
2870; review 2315 finding E04. Code: `pdf_font::FontError::ProgramNotDecoded` (`loading.rs`),
`program.rs`'s two `/FontFile` reads, `LoadedFont::substitute_for_unreadable`, and `pdf_archive`'s
`program_unparsed` with the fonts row's sentence. Test:
`program::font_file_signature::a_program_stream_the_bound_declines_keeps_the_refusal`.

## Context

Both reads of Table 120's program streams mapped every `StreamRefusal` to `FontError::Malformed`
with the detail "/FontFileN did not decode", whose message says the program could not be parsed.
A decryption failure, an external stream, a chain Table 5 does not admit, a filter's refusal and a
decode the bound declined became one claim of damage in a program no byte of which was read; a
decompression bomb the budget stopped read as a corrupt font (ADR 0306).

## Decision

A new variant, `ProgramNotDecoded { name, key, refusal }`, carries the `StreamRefusal` and the key,
and its message words each cause (`refusal_words`, exhaustive). The two readers that took the old
`Malformed` for an undecoded stream take the new variant for the same answer, so nothing moves
but the type and the words: the substitute route still draws an undecoded program's font from a
substitute face (ADR 2870), and `pdf_archive::program_unparsed` still answers for it, so the PDF/A
fonts row and the converter that shares its question see the population they saw. The row's
sentence for it no longer says the data "decodes whole": it says the data was not decoded and
gives the refusal.

## Consequences

`FontError` is `#[non_exhaustive]`, so no match outside the crate breaks; the fuzz workspace is
checked because a public type changed.
