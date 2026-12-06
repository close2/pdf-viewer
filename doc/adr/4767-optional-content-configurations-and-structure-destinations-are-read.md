# 4767 — Optional content configurations and structure destinations are read

Session 2570. Status: **accepted**. ISO 14289-1 section 7.10; ISO 14289-2 sections 8.7 and 8.8;
ISO 32000-2 §12.3.2.3 and Table 202.

## Context

Record 2568 left four inputs under 7.10/8.7 and two under 8.8 that veraPDF fails and our check
passed. Both parts word 7.10/8.7 the same way: when the catalog's `/OCProperties` has a `/Configs`
entry holding at least one configuration, every configuration, the default `/D` included, states a
non-empty `/Name`; and no configuration states `/AS`. Section 8.8: "All destinations … whose target
lies within the same document shall be structure destinations".

## Decision

`pdfua::navigation::optional_content` reads both sentences for either part (`Unmet::OptionalContent`).

`pdfua::navigation::destinations` reads part 2's destinations (`Unmet::Destination`, once per place):
the catalog's `/OpenAction`, and each link annotation's and outline item's `/Dest` or `/A`. A go-to
action, and each action in its `/Next` chain, goes to its `/SD` where it states one and to its `/D`
otherwise. A destination is a structure destination when it is an array whose first entry is a
structure element dictionary (§12.3.2.3). A named destination is read as the value it is filed
under. Remote and embedded go-to actions target another document and are not read. The second
paragraph of 8.8 ("Where content actionably points to other content") is about the author's intent
and is not read.

## Where veraPDF reads otherwise

7.10-1 asks for a `/Name` in every configuration whether or not `/Configs` is present. Part 1's
sentence makes the `/Name` conditional ("when both of the following conditions are true"), and we
keep the condition. If an input fails veraPDF only because of that, it stays.

## Consequences

A part 2 file whose `/OpenAction` is the common `[page /Fit]` breaches 8.8. The sentence says "All
destinations", and Table 29's `/OpenAction` is a destination.
