# 6773 — A symbolic standard font with no encoding states the names it was drawn by

Session 2821. Status: **accepted**. Context: ADR 6685 (the same-kind face read back as written),
ADR 6743 (the census that found the case), ADR 0816, `doc/questions/A48`. Clauses: ISO 32000-2
§9.6.5.2, Annex D.5 and D.6; ISO 19005-2 section 6.2.11.4.1, ISO 19005-4 section 6.2.10.4.1. Code:
`crates/pdf-archive-convert/src/fonts.rs` (the same-kind proof in `embed_pass`),
`fonts/described.rs` (`shown_names_stated`, `Described::ShownNamesStated`). Tests:
`tests/archive/same_kind_substitute.rs` (`a_symbolic_standard_font_with_no_encoding_…`,
`a_symbolic_symbol_font_with_no_encoding_…`).

## Context

A `Type1` dictionary for Symbol or ZapfDingbats that states no `/Encoding` is drawn by the window
through the font's own built-in encoding, Annex D.5's or D.6's, so code 52 of ZapfDingbats is `a20`.
The face this program ships for it is a bare Compact Font Format program with no encoding of its
own, so its built-in encoding is the standard one. Once that face is embedded under the dictionary as
written, §9.6.5.2 hands a reader the program's built-in encoding, and code 52 reaches `four`, which
the face does not hold. ADR 6685's read-back catches this and refuses, correctly. The refusal is
still a loss of a page the conversion could keep: the producer chose a glyph by code, and the name
of that glyph is known.

## Decision

- **Where the read-back fails on a `Type1`-row face and the dictionary states no `/Encoding`**, the
  font is given an `/Encoding` with no `/BaseEncoding` and `/Differences` naming, for each code the
  page shows, the glyph the window drew it from. Then the same proof runs again. The font is written
  only if every shown code now reaches the glyph the window drew, outline and advance. Otherwise the
  first refusal stands.
- **Only the shown codes are named.** An unshown code draws nothing, so naming it would state a
  name no mark needs, and possibly one the face lacks. A shown code whose window glyph has no name,
  or a code wider than one byte, keeps the refusal.
- **Not an invented mark** (ADR 0816): every name is the producer's own font's selection restated,
  and the read-back proves it. The report gives `shown-names-stated`, and so does the file's history.

## Rejected

- **Naming all 256 codes**, as the route for a font with no descriptor does: it would write names
  for codes nothing draws.
- **Restating the descriptor as non-symbolic**: it changes nothing §9.6.5.2 selects for a `Type1`
  font with no `/Encoding`, and it is a statement about the font the producer did not make.

## Consequences

The window drew each shown code from the shipped face by its name, so every such name is a name the
face holds. In practice the refusal stands only where another part of the proof fails. In round
2817's census one source reached this route: Isartor `6-3-4-t01-fail-f`. Its font row is now
decided at 2b and at 4, but it is still refused on `annotations/normal-appearance-shape`, so no
source is newly written. veraPDF 1.30.3 passes the one-page reproductions, ZapfDingbats and Symbol,
at 2b and at 4.
