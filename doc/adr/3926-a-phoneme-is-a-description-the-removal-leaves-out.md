# 3926 — `/Phoneme` is a description the removal leaves out

Session 2306. Status: **accepted**. Context: ADR 3725; ISO 32000-2 §14.7.2 (Table 355), §14.9.6,
§12.5.6.23.

## Context

ADR 3725 restates an element whose content the removal reached without `/ActualText`, `/Alt`, `/E`
and `/T`, and its ancestors without the first three. Table 355's PDF 2.0 `/Phoneme` was kept.

## The reading

Table 355: `/Phoneme` is a "pronunciation hint. It is an exact replacement for content enclosed by
the structure element and its children". It spells the removed words as they sound; kept, it is a
trace §12.5.6.23 asks removed. `/PhoneticAlphabet` names an alphabet and no content. §14.9.6 puts
both in structure elements only, so marked-content property lists (`redact/marked.rs`) are
unchanged.

## Decision

`ELEMENT_DESCRIBING` in `redact/traces.rs` is `/ActualText`, `/Alt`, `/E` and `/Phoneme`: a reached
element and every ancestor lose all four, and a split's new element is not given them (ADR 3925).
`an_element_whose_content_was_reached_loses_its_phoneme` holds it.
