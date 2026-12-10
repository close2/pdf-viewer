# 6078 — Annotation flags, forbidden actions and embedded files, read to their clauses

Session 2734. Status: **accepted**; nothing built, one question put (Q2235). Context: ISO 19005-2
sections 6.3.2, 6.5.1 and 6.8; ISO 19005-4 sections 6.3.2, 6.6.1 and 6.9; ISO 32000-2 Table 167,
§12.6.4.3, §12.6.4.6, §12.7.6.3; ISO 32000-1 Table 165; `doc/questions/A448`, `A2079`; ADRs 1942, 4853,
5974; `doc/rfc/0007` section 5.

## Context

ADR 6029's ranking named three classes after the metadata one: `annotations/flags-entry-present`
(56 sources stopped by it alone), `actions/no-launch-multimedia-or-form-actions` (28) and the two
embedded-file rows (34 at part 2, 46 at plain part 4). The round was asked, for each, what the
clause requires, whether a value written would be stated or invented, and what each choice does
to the page.

## Annotation flags

The clause requires `/F` with Print set. A flagless annotation's `/F` is Table 166's default 0, so
the only value meeting the clause is one the producer did not write. On screen nothing changes,
because Print speaks of paper alone. On paper, ISO 32000-1's Table 165 reads a clear bit as never
print; ISO 32000-2's Table 167 says the same and then that the flag "shall be ignored" where the
annotation has no appearance stream. The 47 fixtures carry appearances: there Print puts on paper
what the source kept off, removal takes the annotation off the screen, and optional content
cannot keep it off paper: part 2 forbids `/AS` in a configuration (section 6.9) and part 4 has its
processors ignore it (section 6.10). Every answer
chooses, and A448 already chose: the loss is asked for. The six real files are links with no
appearance and a visible border, where at part 4 the bit states nothing either way. Using that
would narrow A448, which ADR 4853 leaves to the owner: Q2235, five sources at part 4.

## Forbidden actions

27 of 28 sources are Isartor or veraPDF fixtures, one action each (`Sound`, `ResetForm`,
`ImportData`, `Launch`, `Hide`, `Trans`, `Rendition`); the real file is the Cabinet of Horrors'
`externalLink.pdf`, a `Launch` of `text_only_pdfa1b.pdf`. No admitted action restates any of
them. A `Launch` of a PDF could become `GoToR` only with a `/D` (§12.6.4.3 makes it required) the
producer never named, and it would skip the target's own open action. Removal stands, named per
action. **One candidate is left:** three Isartor sources hold a `ResetForm` and no interactive form
dictionary, so the action resets nothing and its removal loses nothing (§12.7.6.3 resets fields of the interactive form; A2079's reasoning).

## Embedded files

Of the 80 sources, 11 embed a PDF; the rest embed text, ZIP, RIFF, MathML, PNG or nothing.
Converting an attachment that is a PDF is RFC 0007's `derive`, and the archive then carries the
converted file instead of the producer's bytes, which is a loss. A configuration takes it
deliberately. The loss stands; `remedy = "derive"` and `preserve` stay the routes.
