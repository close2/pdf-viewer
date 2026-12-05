# 4549 — Markup references its parts by relative path, and the reader refuses any other

Session 2538. Status: **accepted**. Corrects ADR 4421's package; tightens ADR 4428 point 1's
read-back half.

## Context

The first Windows run of `quorra-print` (CI run 47484041053, job `print-windows`) stopped before
spooling: `IXpsOMObjectFactory1::CreatePackageFromStream1` returned `0x80520601`. Microsoft's
`xpsobjectmodel_1.h` names it `XPS_E_ABSOLUTE_REFERENCE` (`MAKE_HRESULT(1, FACILITY_XPS, 0x601)`;
the `windows` crate's `Win32::Storage::Xps` carries the same value), and the method's page says:
"The OpenXPS document contains XML elements that use absolute URIs to reference other parts in the
document."

The writer wrote every markup reference as the target's part name: `DocumentReference
Source="/Documents/1/FixedDocument.fdoc"`, `PageContent Source="/Documents/1/Pages/1.fpage"`,
`Glyphs FontUri="/Resources/Fonts/….odttf"`, `ImageBrush ImageSource="/Resources/Images/0.png"`.
ECMA-388 requires each of these to reference its part "by relative URI" — section 9.1.2's
\[M2.80], 9.1.3's \[M2.81], 9.1.4's \[M2.82] — and defines the term nowhere: the URI grammar
its section 3 cites (W3C's "BNF of Generic URI Syntax") has no relative form at all, and in RFC
3986, which OPC's part names rest on, `/Documents/…` is a relative reference too (an
absolute-path reference). Windows reads the clause as a relative-*path* reference. Every one of
the standard's own examples writes the relative path (`Source="Pages/1.fpage"`,
`FontUri="../Resources/Fonts/Times.TTF"`).

Our reader resolved a leading `/` as a part name and so passed the package Windows refused.

## Decision

1. **The writer writes a relative-path reference** (RFC 3986 section 4.2) from the part that holds
   the markup to the part it names, at all four places: `names::reference(from, to)`. A relative
   path meets \[M2.80] to \[M2.82] on either reading of "relative URI", so this is no departure
   from the standard — it is the reading on which both the clause and the consumer agree.
2. **The reader holds the narrower reading**: a markup reference with a scheme, a network path,
   an absolute path, an empty reference or a `..` above the package root is
   `ReadError::NotRelative`. This is a choice, not a derivation: the reader is the inverse of one
   writer (its module comment), its job in check 3 is to refuse what the consumer the writer prints
   through refuses, and the consumer has stated its reading in an error code. Dot segments are
   resolved as RFC 3986 section 5.2.4 removes them, since the references now carry `../`.
3. **Relationship targets keep the part name.** OPC (ECMA-376 Part 2) resolves a relationship's
   `Target` as a URI reference against its source and admits an absolute path; the error code
   speaks of XML elements, not relationships. A further refusal from Windows there is read the same
   way, against OPC, before the writer moves.

## Consequences

Every read-back test now asserts the rule, since each writes a package and reads it with the
tightened reader: with the reader alone changed, the glyph-run and gradient read-backs failed
with `NotRelative` (eight before nextest stopped), and all pass once the writer writes relative
paths. The CI job is the only test against Windows' own
object model; what it refuses next is named from the same headers.
