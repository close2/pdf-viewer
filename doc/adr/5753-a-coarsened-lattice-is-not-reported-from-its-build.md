# 5753 — A function-based shading's coarsened lattice is not reported from its build

Session 2693. Status: **rejected**; nothing built. Context: ISO 32000-2 §8.7.4.5.2, §10.7.3;
review 2495 findings L04 and L08; ADR 5688.

## Context

ADR 5688 prices a type 1 shading's cells and halves the lattice until a request fits
`MAX_SHADING_STEPS` (2^31). The halving happens where the device asks for colours, which no
report reaches, so a lattice drawn coarser than asked is drawn in silence.

## The construction tried, and why it is not taken

Mark the shading at build when a request at the cell bound would be coarsened — a cell price past
`MAX_SHADING_STEPS / MAX_FUNCTION_CELLS`, 512 steps — and report `max_shading_steps` from the two
interpreter sites that report `max_mesh_refinement`. The owner's pi file
(`shadings::the_owners_pi_file_paints_the_digits_its_program_computes`) refuted it: its
hand-written type 4 program prices past 512 steps a cell, it is drawn in full at the request its
test makes, and the report made a complete page read as incomplete. ADR 5688's premise that no
producer's shading reaches 512 steps does not hold, and a report that a shading *could* be
coarsened says something false of every page that draws it whole.

## Decision

Report a coarsened lattice only where the halving happens, which needs the request's answer
(`pdf_render::ColourGrid`) to carry the fact and the rasteriser to raise it beside its own
reports. That is a change to `pdf-render`'s contract, outside this round; L04's report stays open
with 2495-L08.
