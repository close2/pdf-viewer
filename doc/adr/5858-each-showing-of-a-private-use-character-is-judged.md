# 5858 — Each showing of a Private Use character is judged on its own

Session 2706. Status: **accepted**.
Context: ISO 19005-2 section 6.2.11.7.3; ISO 32000-2 §14.9.4; veraPDF rule 6.2.11.7.3-1 on `102924`
at 2a (code 131 of `SMBRYE+Wingdings-Regular`, mapped to U+F0A7, no `/ActualText` in the file).

## Context

The survey records, per string, the marked-content identifiers of the showings it could not settle
inline, keeping a bounded number (`elided` when more were dropped). The row reported a string only
where no kept identifier reached an entry **and** none was dropped. `102924` shows the string under
more sequences than are kept, so it was never judged, though no kept showing is covered.

## The reading

Section 6.2.11.7.3 asks about every character, so each showing is a character of its own: one
showing no replacement text covers is a failure, whatever the others have, and a kept prefix can
establish it. **Ours was wrong** twice — the `elided` silence and the "every showing" condition.

## Decision

A string is reported where any kept identifier reaches no entry. A showing past the bound is not
judged; an identifier reaching no element stays a silence (`reaches_replacement_text`).

## Consequences

- Test: `each_showing_of_a_private_use_character_is_judged_on_its_own`, failing before.
- For lane 4: a 2a conversion meeting the row needs an `/ActualText` for the character, which the
  file does not hold; the converter's existing Private Use handling (ADR 2889) is what to consult.
- **Read against the converter (ADR 5887).** A tagged page whose Type 3 font maps a shown code to
  U+E000 was written at 2a and passed ours while veraPDF failed 6.2.11.7.3-1: this row skipped every
  Type 3 font (ADR 5886). It is now **refused** by name (`fonts/actual-text-covers-private-use-characters`,
  the converter declining to decide what the character was for). The refusal is the row's answer;
  nothing for lane 4 unless an owner-supplied `/ActualText` is to become a remedy.
