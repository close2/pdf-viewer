# 6199 — A role-map preset for the types only PDF 2.0 defines, on the operator's word

Session 2749. Status: **accepted**, built. Context: ISO 19005-2 section 6.7.3.4; ISO 32000-2
Annex M, §14.8.6.1; `doc/questions/Q2218` and its answer `A2218`; ADRs 1990, 4814, 5857, 5946.

## Context

At part 2 the types ISO 32000-2 Annex M lists as defined only in the PDF 2.0 namespace need a
role map to an ISO 32000-1 type (ADR 5857), and with nobody's map the row refuses with
`ROLE_MAP_NEEDS_A_JUDGEMENT`. The owner chose Q2218's option (a), the refusal, "and provide
Automatic rolemap as mitigation", asking whether that reads the problem right. It does: the refusal
exists because each pair is a judgement about the producer's intent, and an operator who accepts
the flattening once is the one who can make it, which is what `role-map` already is for a
producer's own vocabulary (ADR 1990 section 6).

## Decision

A configuration key at the site, `role-map-preset = "pdf-2.0-types"` (`config::RoleMapPreset`),
answers every type the operator's `role-map` does not name and the preset does: `H7` and deeper to
`H6`, `Title` to `H1`, `FENote` to `Note`, `Em`, `Strong` and `Sub` to `Span`, `Aside` and
`DocumentFragment` to `Div`. `Artifact` is not in it, because ISO 32000-1 expresses content that is
not real content only as marked content; it stays refused unless the operator's own `role-map`
names it, which decides before the preset. The report names each entry "from the role-map-preset
... the operator chose". No shipped profile names the preset: the default stays the refusal.

**A gap closed on the way.** `roles::entries` read an element as standard in either namespace, so
at part 2 a PDF 2.0 type was never given an entry, by a table or by anything else, while the
validator failed it. It now reads part 2's list (`StandardType::defined_in(Pdf1_7)`), as the
validator does.

## Consequences

- `the_pdf_two_preset_maps_the_types_only_pdf_two_defines_where_the_operator_names_it` failed first
  as the refusal, with the preset not passed on.
- No source moves by default; a public type changed (`Supplied::RoleMap` gained `preset`).
