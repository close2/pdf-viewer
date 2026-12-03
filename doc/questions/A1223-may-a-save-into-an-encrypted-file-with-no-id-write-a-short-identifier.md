Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: none — built in session 2434: `pdf_syntax::write::UpdateError::UnstatedIdentifier` (ADR 4172)

> Q1223: agreed

Reading:
Option 1. Refuse incremental saves by name into an encrypted revision 2, 3, or 4 file that lacks a trailer `/ID` (since its decryption key depends on an empty first identifier and no incremental update can both remain openable and meet Table 15's 16-byte `/ID` minimum). Keep the source file untouched and let hosts offer a whole-file "save a copy" freshly encrypted under revision 6 via `Protect`.

Decision changed by A1635 (2026-12-02): the copy keeps the source's revision 2–4 handler as the one-press default (ADR 4219), and revision 6 via `Protect`'s algorithm is offered beside it in the same save-a-copy question, with the legacy choice labelled weak by its cipher (ADR 4331).
