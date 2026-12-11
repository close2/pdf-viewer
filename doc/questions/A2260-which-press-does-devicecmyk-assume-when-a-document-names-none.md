Status: complete
Given: 2026-12-11, in conversation — transcribed by the round
Owes: re-derive `CMYK_CORNERS` (`crates/pdf-colour/src/colour/device_cmyk.rs`) at the sixteen corners through `crate::icc` from the shipped CMYK ICC profile (`no_bound_in_this_module_cuts_the_shipped_cmyk_profile`, matching the PDF/A converter's assumed press), cite the profile beside the table, and re-measure the oracle in its own round (ADR 6279, finding 2308-D01)

> Q2260 agreed

Reading: Option 2 is chosen, using the shipped CMYK ICC profile that the PDF/A converter already assumes, so screen rendering and PDF/A conversion share one press and the sixteen corner values have a reproducible derivation.
