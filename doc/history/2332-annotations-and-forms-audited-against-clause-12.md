# 2332 — Annotation and form appearances audited against clause 12

A read-only round on main at `780363e65`, built nothing; worked in the worktree `pdf-viewer-audit4`.
It audited what a reader sees and does with annotations and forms: synthesised appearances,
variable text, button and choice states, filling, calculation, the reset, and the incremental
update a fill writes. The review is `doc/reviews/2332-annotations-and-forms-audit.md`, and its
findings are in `doc/reviews/2332-annotations-and-forms-audit/findings.json`: 6 findings, 1 high,
2 medium and 3 low.

- **The most serious** is M01. Saving a filled text or choice field, or retyping a FreeText note,
  writes the new appearance under the producer's /N object number. A stream shared with other
  widgets then shows this value in all of them. The button path already refuses this, and says
  why.
- **Lost input** (M02): a reset of one field with no /DV removes /V from the ancestor it
  inherits from, so sibling fields that were not reset lose their value in the file.
- **Wrong pixels** (M04): a FreeText note without /Q or /DA takes the AcroForm's, where Table
  177 states a left-justified default and a required /DA.
- **Smaller** (M03, M05, M06): stale /R and /D streams after a fill; a list-box label with a
  line break; an auto-size choice that draws long lists at one point.
- **What holds**: §12.7.4.3's layout and its named choices, /MaxLen per A834, §12.7.5.2's button
  states, choice /V read as the displayed name, Table 167, the markup geometry, and an update
  that appends to the producer's bytes.

Reviews 2148, 2175 and 2194 and reviews 2307 to 2327 were checked for overlap, and none of their
findings is filed again. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
