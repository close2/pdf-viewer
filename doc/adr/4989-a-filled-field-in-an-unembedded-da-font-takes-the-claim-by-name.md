# 4989 — A filled field in an unembedded `/DA` font takes the claim by name

Session 2598. Status: **accepted**. ADRs 4689, 4958, 2548; `doc/questions/A47`, `doc/questions/Q2096`;
ISO 32000-2 §12.7.4.3, §9.6; ISO 14289-1 section 7.21.4.1; ISO 14289-2 section 8.4.5.5.1.

## Context

A value a person types into a field of a document claiming PDF/UA is drawn by the save in the font
the producer's `/DA` names from `/DR`: §12.7.4.3 has "\[t]he resource dictionary ( Resources ) shall
be created using resources from the interactive form dictionary's DR entry". Where that font embeds
no program — the reference suite's `PDFUA-Ref-2-10_Form` names Helvetica unembedded — the appearance
breaks part 1 section 7.21.4.1 (veraPDF's 7.21.4.1-1), and the save kept the claim, because ADR
4689's check reads only the appearances of added annotations.

## The remedy weighed

The owner's stance for an archive is an elegant remedy first, else a stated loss. Two remedies exist
and neither reaches this save today:

- **A face the program may embed in place of the `/DA` font.** `variable_text`'s machine face (ADR
  2548) is set only where the `/DA` names a font *this program invented*; a font the document defines
  is never replaced, because "a `/DR` font's encoding is what the document says its field is set in",
  and §12.7.4.3 builds the resources from `/DR`. Replacing it for PDF/UA would be the first place a
  save overrides the producer's font.
- **The shipped face embedded as the `/DA` font's program**, as the PDF/A conversion does for an
  unembedded font under `doc/questions/A47`. That construction — the face, its widths held to the
  dictionary, its encoding restated — lives in `pdf-transform`'s `archive::fonts::described`, above
  `pdf-model` in the layering, and moving it is a construction of its own.

So `Q2096` asks whether the save should embed the shipped face, and until it is answered and built
the claim goes by name.

## Decision

`Update::write_appearance` names `Unshown::FieldFontNotEmbedded` where the document claims a part
and the normal appearance it wrote shows text — a `Tf` followed by one of Table 107's string
operators — in a font `pdf_font::shown::embedding` finds without a program. The fonts read are the
ones the content shows, not every font the resources name: §12.7.4.3's resources carry the whole of
`/DR`, so a form whose `/DR` keeps an unembedded font for a field nobody filled would otherwise lose
its claim on every fill. The claim is removed with that reason through ADR 4346's settlement.

Witness: `pdfua::tests::a_typed_field_value_in_an_unembedded_da_font_removes_the_claim_naming_it`,
failing with the check disabled and, for its embedded case, with every resource font counted.
veraPDF on `PDFUA-Ref-2-10_Form` with one field filled: the identification is gone, and forced to
UA-1 it reads 7.21.4.1-1 and 5-1 only.
