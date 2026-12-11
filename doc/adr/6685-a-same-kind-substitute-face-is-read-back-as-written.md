# 6685 — A same-kind substitute face is read back as it is written

Session 2810. Status: **accepted**. Context: review 2380 finding V05; ADR 2773 (a machine's face held to
the window's drawing), ADR 2744 (the restated `cmap` of a substituted `TrueType` font), ADR 2262 (the
fitting embedding removes), `doc/questions/A48`. Clauses: ISO 32000-2 §9.6.5.2, §9.6.5.4, §9.9 Table 124;
ISO 19005-2 sections 6.2.11.4.1, 6.2.11.5, 6.2.11.6; ISO 19005-4 sections 6.2.10.4.1, 6.2.10.5,
6.2.10.6. Code: `crates/pdf-archive-convert/src/fonts.rs` (`embed_pass`, `owed_routes_restated`),
`fonts/described.rs` (`same_kind_face_proved`, `operator_face_proved`), `prepare.rs`; tests
`tests/archive/same_kind_substitute.rs`, `fonts::tests::a_font_owed_its_route_stands_only_beside_its_restatement`.

## Context

Where Table 124 admits the substitute face under the dictionary's own subtype (Liberation under
`TrueType`, a URW CFF face under `Type1`), `row_for` restates nothing and the only proof was `proves`:
the program's advances against the file's widths. The window reaches the face's glyphs by the
substitute's route, a code's name through the encoding looked up in the face; once embedded, a reader
selects by §9.6.5.2 or §9.6.5.4 under the file's own `/Flags` and `/Encoding`. Nothing held the two.

**What the substitution leaves stale, entry by entry.** `/Widths`, `/FirstChar` and `/LastChar` are the
producer's and stay so: section 4.9 ranks restating the program above restating `/Widths`, the program
is restated to them and `proves` holds it. The descriptor's metrics (`/Ascent`, `/Descent`,
`/CapHeight`, `/StemV`, `/FontBBox`) are the producer's statements about the font it named; no ISO 19005
font row ties them to the program, the faces are metric-compatible by design, and replacing them with
the face's would overwrite a statement rather than state an absence (A48); the extent the file left
unstated is already read from the program (ADR 6573). What the substitution does change is **which
glyph a code reaches**, and that is what is now proved.

**The premise held; no planted output differed.** The review's first test (unembedded `/Arial`,
`TrueType`, `/Flags 32`, `WinAnsiEncoding` with `/Differences [128 /Euro 150 /endash]`, codes 32 to
255) and 96 further conversions — `TrueType` and `Type1` dictionaries, `/Flags` 0, 4, 32 and 36, no
`/Encoding`, each named encoding, `/Differences` naming `uni` names, `afii` names, names no face holds
— drew every code as the window drew it, on main and here alike. One case diverged **inside** the
conversion: a non-symbolic `TrueType` font stating no `/Encoding`. The window draws code 0o361 as
`ae` through the standard encoding; the face as written reaches the glyph its (1, 0) subtable gives
the code, §9.6.5.4's route "when the font has no Encoding entry". `truetype_cmap`'s restatement, later
in the same pass, sends every code back to the shipped face's own glyph and proves it (ADR 2744).

## Decision

- **The unrestated route reads the font back as written** and holds it to the window: a shipped
  face by `proved` (outline, advance and scale, code by code), the machine's face as before (ADR 2773),
  an operator's face by its selection (`operator_face_proved`: the glyph the substitute's route chose
  and the glyph §9.6 reaches agree, `.notdef` with `.notdef`), since the window drew that font from
  another face and the shapes are the operator's statement.
- **A divergence on a `TrueType` dictionary over a `glyf` face is owed to the restated `cmap`**, which
  is the rewrite that states the route; the font is recorded in `Substitutes::owed_route`. Once the
  TrueType routes are prepared, `owed_routes_restated` refuses the substitution with
  `ROUTE_NOT_RESTATED` unless the restatement carries every owed font. Any other divergence refuses
  at once with the proof's own sentence: no later rewrite changes a `Type1` font's selection.

## Rejected

- **Refusing every divergence where it is found**: it refused the no-`/Encoding` case, which the
  conversion answers correctly, and turned two `truetype_cmap` tests red. Two rewrites each prove their
  own half.
- **A proof over the whole output after every rewrite**: the per-route proofs already carry each
  route's exceptions (empty glyphs, twin codes, fitting written), and a second copy of them over the
  written file would drift from the first.
- **Restating the descriptor's metrics from the face**: see Context; an invented restatement.

## Consequences

The module's "no glyph moves" is now shown for shapes on every route, not only positions. A font the
first pass embeds whose route would move a letter is written only beside the restatement that moves it
back. Four guards hold the cases above; veraPDF passes their outputs at 2b and 4.
