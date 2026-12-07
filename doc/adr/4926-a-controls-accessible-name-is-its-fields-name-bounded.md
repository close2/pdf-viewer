# 4926 — A control's accessible name is its field's name bounded, made from the links nearest it

Session 2590. Status: **accepted**. Review 2496's B01; the owner's A1744; ADRs 4693, 4762;
ISO 32000-2 §12.7.4.2, §14.9.3.

## Context

ADR 4762 made a control's tooltip on demand, but an assistive technology reads every control's
name, not the one a person points at: GTK's description and Qt's accessible name were set as the
whole name on every control while one listens. On review 2496's B01 chain that is `d²/2` partial
names; 64 levels raised GTK's high-water mark by 264 MB, and Qt's 64 names were 64 KiB each.
§14.9.3 asks that the name identify the field "in a user-interface" and states no length.

## Decision

1. **`FieldName::shown_within(bytes)`** (`pdf-model`): §14.9.3's name whole where it fits; else
   the partial names nearest the field, read upward from its own link, after U+2026 standing for
   the levels above them (`….total`); a `/TU` or own partial name past the bound keeps its
   beginning and ends in the ellipsis. It never writes out more of the name than it keeps.
2. **`viewer_accessibility::control_name`**, bounded at `NAME_BYTES` = 1024, is what GTK sets as a
   control's description and Qt as its accessible name (`Host::control_spoken`). The bound is a
   choice: a kibibyte is several sentences of speech, far past a name a person identifies a field
   by, and 4096 controls of it are 4 MiB.
3. **A tooltip stays the whole name**: it is made for the one control shown.

## Consequences

GTK places the 64-level chain's described controls with the high-water mark up 8.4 MB (from 264
MB) and the 4096-level chain's in 1.0 s, up 71 MB; Qt names 4096 controls in 4 MiB and 1.4 ms. An
assistive technology hears a deep field by its nearest levels, which is where two fields' names
differ when their ancestors are shared.
