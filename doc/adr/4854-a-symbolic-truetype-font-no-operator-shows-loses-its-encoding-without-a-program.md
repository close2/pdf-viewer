# 4854 — A symbolic TrueType font no operator shows loses its Encoding without a program

Session 2581. Status: **accepted**, built in `pdf-transform` (`archive/sites.rs`'s
`symbolic_truetype_encodings`). Context: the route `Rewrite::SymbolicTrueTypeEncodingRemoved` and
its proof; ISO 19005-2 section 6.2.11.6, ISO 19005-4 section 6.2.10.6; ISO 32000-2 §9.6.5.4,
§12.7.3.3; the owner's "elegant remedy first, else a stated loss" (`doc/todo/81`).

## Context

`fonts/symbolic-truetype-states-no-encoding` held 19 inputs at 2b over the PDF/UA corpus and 9 of
the walk's 42 at 2a. Every one is the same font: a `SegoeUI` that a form's `/DR` names for its
fields, flagged `Symbolic`, stating `/WinAnsiEncoding`, embedding no program, and shown by no
content stream. The route removes `/Encoding` only once it has loaded the font as stated and as it
would be written and found every shown code reaching the same glyph; it refused here because a font
with no program of its own cannot be loaded as the document's.

## Decision

1. **A font the survey reached no shown code in, with a complete list, is answered without loading
   it.** §9.6.5.4 decides which glyph a *shown* code selects; where no code is shown, the entry
   selects nothing under either dictionary, so its removal moves no mark. The comparison the route
   makes is then over no codes, and needs no program. The route stays `Mechanical`.
2. **Not at levels A and U where the font states no `/ToUnicode`.** ISO 19005-2 section
   6.2.11.7.2 exempts a font using `WinAnsiEncoding` (or `MacRomanEncoding`, `MacExpertEncoding`)
   from the `/ToUnicode` rule, and the `/Encoding` is what grants it: removed, the font owes a map
   it does not state, and the first build's outputs failed `fonts/to-unicode-present` at 2a and 2u
   on 16 corpus inputs whose sources met it. Deriving a map is not available — §9.10.2's second
   method turns on a glyph name, and without `/Encoding` the symbolic font selects by none — so
   where that rule binds and no `/ToUnicode` is stated the route keeps its refusal.
3. **At 2b the PDF/UA claim goes, named.** ISO 14289-1 7.21.7 and ISO 14289-2 8.4.5.8 grant the
   same exemption, so `archive::accessibility` takes the claim from an output this rewrite touched
   (the settlement names the rewrite and the clauses). On the walk that is the 8 inputs the remedy
   converts at 2b: (b) 47 to 55. A refusal kept nothing; the archive now holds the file and says
   what it no longer claims.
4. **What it does not claim**: a reader that later builds a field's appearance with this font
   (§12.7.3.3's `/DR`) reads §9.6.5.4, whose two paragraphs disagree for a symbolic font stating a
   named encoding — one builds the encoding's table, the other ignores the entry. That reading was
   ambiguous before the conversion; a field's stored appearance is unchanged by it.

## Rejected

- **Restating the descriptor's flags as `Nonsymbolic`** to keep the `/WinAnsiEncoding`: it would
  resolve the paragraph conflict in the encoding's favour, but Table 121's flags describe the
  face's glyph set, and this converter does not know Segoe UI's; it would be a claim about a
  program the file does not hold.

## Fixtures

`tests/archive/truetype_cmap.rs`'s
`a_symbolic_truetype_font_no_operator_shows_loses_its_encoding_without_a_program`, failing first
with the branch disabled; its output passes veraPDF at 2b, and the same source at 2u stays refused.
