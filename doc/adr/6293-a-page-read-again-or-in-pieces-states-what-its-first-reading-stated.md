# 6293 — A page read again, or read in pieces, states what its first reading stated

Session 2761. Status: **implemented**. Context: `crates/pdf-model/src/content/font.rs`
(`say_what_the_font_owes`), `crates/pdf-model/src/content/run/machine.rs` (`Composed::initial_bytes`),
`crates/pdf-colour/src/shading.rs` (`Cache::absorb`), `crates/pdf-model/src/content/divide.rs`
(`PieceRun::shadings`); ADR 1855 and ADR 1880 (the gate and the division), ADR 3119 (the missing
descriptor), ADRs 4485 and 4488 (the resident account), ADR 6261 (a font's repairs on every page).

## Context

`drawn_while_read`'s pieces check, a tier-2 gate the merge runs, was red on `main`: four first pages
whose reading in pieces stated something their whole reading did not. Bisected over `main` on those
four files, it has two causes.

- **`a58d243fa` turned it red** (ADR 3119). A simple font outside §9.6.2.2's fourteen that states no
  `/FontDescriptor`, which ISO 32000-2 Table 109 requires of it, is drawn from a face chosen without
  what §9.8.1 gives the descriptor to inform, and the page says so. The sentence was added to a fresh
  load only, so a page served the font from the cache that outlives it — the gate's second reading,
  and every later page of a document — drew the substitute in silence (`issue17929.pdf`,
  `issue2391-2.pdf`; its parent `dc775699c` holds all four).
- **`ece1ec81a` added two more** (ADRs 4485 to 4488). The resident account a reading states is a
  function of the document alone, and in pieces it was not. A piece charged, as the one copy of
  its stream's initial state, the state its spine composed at the cut, which holds what the page's
  colour spaces hold there (`devicen.pdf`: 26 588 bytes more than the page read whole). And a piece's
  shading builds were dropped with the piece, so the meshes the later pieces built were missing from
  the colour tables (`issue18816.pdf`: 2 400 against 3 200).

## Decision

**The code was wrong and the gate's expectation stands.** The note is owed by every page that shows
the font: Table 109's requirement and §9.8.1's purpose for the descriptor are about what the page
draws, which is ADR 3119's reading and ADR 6261's for repairs. The resident figures are owed by
ADR 4485's property; a figure that moved with the division would move with a machine's thread count.

1. **One list of sentences for a font that loaded as itself.** `say_what_the_font_owes` says each
   note whose condition holds, and the fresh load and the cross-page cache both call it, so the two
   routes cannot come to say different lists again.
2. **A run charges the state its stream began in.** `Composed` carries `initial_bytes`, set where a
   stream begins and kept through a spine's run, so a piece charges the page's initial state as the
   page read whole does. Every run that is not a piece charges exactly what it charged before.
3. **A piece's shadings join the page's cache, each key once.** `pdf_colour::shading::Cache::absorb`
   takes another cache's builds, finding each key's resources entry again in its own table and
   counting an inline shading's build as built, as `build` does.

**Not chosen**: leaving `resident` out of the gate's comparison, which would let the account depend on
the division; summing the pieces' mesh figures, which counts a mesh two pieces painted twice.

## Consequences

Shown by `font_notes_on_every_page.rs` and two tests in `drawn_while_read.rs`, each failing first. A
page beyond the first now says the missing descriptor where the font came from the cache. The cost on
the drawing path is not measured here: per run, one field read replaces a sum over the stack, and the
join merges a map only for a divided page that built shadings. The merge's `t2-launch_path` holds the figure.
