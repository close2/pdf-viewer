# 4006 — REQ-4.5-01 a)'s scope text is V1.2.1's, bibliography markers included

Session 2359, a clause round. Status: implemented. Rows: §12.8.3.4.5. Context: ADRs 2897, 4003;
`doc/questions/A855`, `doc/questions/A1171`; ETSI TS 119 172-4 V1.2.1 clause 4.5.

## Context

ADR 2897 carries REQ-4.5-01 a)'s heading and sentence as printed, V1.1.1's. V1.2.1 prints the same
heading and a sentence that differs in two ways: its first word is lower case, and its two
legislative references carry the bibliography markers `[i.2]` and `[i.1]`.

## Decision

`Scope::text` is V1.2.1's sentence as printed, both markers kept. The item asks for the
text that follows it, the markers are in it, and dropping them would make the string a paraphrase that
claims to be the text; a reader who wants them resolved has the standard. The heading is unchanged.
The test pins both against V1.2.1, and `viewer_core::notes`'s report test follows.

## Consequences

The report prints `[i.2]` and `[i.1]`, which mean nothing without the standard's bibliography; that
cost is accepted as the price of printing the clause's text rather than a version of it.
