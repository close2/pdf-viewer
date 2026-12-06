# 4766 — Part 2's structure type rules are read where they are dictionaries

Session 2570. Status: **accepted**. ISO 14289-2 section 8.2.5; ISO 14289-1 section 7.9.

## Context

Record 2568 left seven inputs that veraPDF fails under section 8.2.5 and our check passed, and
three under part 1's section 7.9. Section 8.2.5 has thirty-two subclauses. Most of their sentences
are about the author's intent (what is a paragraph, a title, a quotation, a bibliography, code meant
to be read as text), and no reading of the dictionaries can decide those.

## Decision

`pdfua::type_rules` reads, over part 2's tree after role mapping, each sentence that is a fact about
types, kids, attributes or `/Ref`. Each breach is `Unmet::TypeRule`, reported once per section and
sentence:

- 8.2.5.8: a `TOCI` states `/Ref` on itself or on a child element;
- 8.2.5.12: no `H`;
- 8.2.5.14.1: no `Note`, and an `FENote` and its citations name each other in `/Ref`, read both ways;
- 8.2.5.14.2: an `FENote`-owned `NoteType` is `Footnote`, `Endnote` or `None`;
- 8.2.5.20: one `Link` or `Reference` element holds link annotations of one target only;
- 8.2.5.23 and 8.2.5.24: `Ruby` and `Warichu` hold their sequences;
- 8.2.5.25: a list whose items hold an `Lbl` states a `ListNumbering` other than `None` (ISO 32000-2 Table 382's
  default), and an `LI` holds no real content directly;
- 8.2.5.27: a `Caption` is the first or last of its parent's kids;
- 8.2.5.29.1: MathML's `math` stands only as a child of a `Formula`, and a `MathML` associated file
  of a `Formula` states `/AFRelationship /Supplement`.

Part 1's section 7.9 is read the same way: each `Note` has a non-empty `ID`, and no two `Note`
elements have the same one.

Not built, each with its reason. 8.2.5.12's second sentence ("Where a heading’s level is evident")
and 8.2.5.13 depend on the content's meaning. 8.2.5.26's header sentence ("sufficient semantic
information … If the algorithm results in default values for Scope … that are insufficient")
depends on whether a scope is sufficient, which ISO 32000-2 §14.8.4.8.3's algorithm does not decide
(veraPDF's `hasConnectedHeader` is its own reading). 8.2.5.31's bibliography role depends on what
the author intended the section to be.

## Where veraPDF reads otherwise

- 8.2.5.29-1: veraPDF accepts `math` under another MathML element. The sentence says "only as a child
  of a Formula structure element", and we keep that.
- 8.2.5.27-1: veraPDF counts only element kids. The sentence says "first child" and "last child".
  §14.7.2's kids include content items, so we count those too.
- 8.2.5.23-1: veraPDF asks for exactly `RB RT` or `RB RP RT RP`. The sentence asks for "a single RB
  … and a single RT" and fixes the order only for the parenthesised form, which is how we read it.
