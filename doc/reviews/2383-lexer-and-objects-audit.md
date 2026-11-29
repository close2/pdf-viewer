# 2383 — The lexer and object syntax audited against §7.2 and §7.3

A read-only audit of main at `795f3ddc6`. It built nothing and ran no gate. I worked in the worktree
`pdf-viewer-audit3`.

The question is what `pdf-syntax` reads each token and object as, set against ISO 32000-2 §7.2
(character set, white space, delimiters, comments), §7.3 (the nine object types, §7.3.4's two string
forms, §7.3.5's names, §7.3.8's streams, §7.3.10's indirect objects) and Annex C. Most weight goes to
an object read as a different value than the clause makes it. The code read is `lexer.rs`,
`parser.rs`, `document/objects.rs`'s `load` and `defined_at`, `document/parsing.rs`'s
`with_stated_length`, and the repair table in `repair.rs`. `pdf-model`'s content reader's string-end
scan (`content/reader.rs`, `LiteralStringEnd`) was checked against the lexer and agrees.

Audit 2243 covered §7.1 to §7.3 a month ago; its findings (B01 to B06) and those it inherited from
2038 and 2142 are not filed again, and neither are 2326's (the reader) or 2307's (budgets).

The findings are in `doc/reviews/2383-lexer-and-objects-audit/findings.json`, ids `2383-K01` to
`2383-K06`: **6 findings: 2 medium and 4 low.** None is high: each wrong value comes with a logged
repair, so nothing here is silent.

## The findings

| id | severity | one line |
|---|---|---|
| K01 | medium | An array or dictionary opener where a key belongs is skipped alone, so the value it opens is read as the outer dictionary's entries. An inner `>>` then closes the outer dictionary, and the shortened object is returned as Ok. |
| K02 | medium | A reference whose generation is past 65 535 (or whose number is past u32) is read as its object number. `/Rotate 90 70000 R` is 90, where §7.3.10 makes it null. |
| K03 | low | An object header's generation past 65 535, or negative, is read as 0, so `5 0 R` resolves to an object that §7.3.10 does not define at generation 0. |
| K04 | low | A salvaged prefix in the real form with an integral value (`7.x`, `5.0.0`) comes back as an integer, while `7.` alone is a real. |
| K05 | low | A comment between `stream` and its end-of-line marker becomes the first bytes of the data. The padding recovery skips only spaces and tabs. |
| K06 | low | Six behaviours that are right have no test pinning them to a clause: `truefalse`, missing `endobj`, a comment inside a dictionary, `stream` + CR alone, `+.5`, and integers between 2^31 and 2^63. |

**Values that change today.** K01 and K02. K01 needs a damaged dictionary, but the damage it
needs is one lost key whose value is a dictionary. The page then reads with entries from the inner
dictionary and without the entries after it. K02 needs a generation no conforming file writes.
The parser reads it as a direct integer that the clause makes null, and every reader of that key
sees the number.

## What holds

Probed by reading, each against its sentence:

- Table 1's six white-space bytes, NUL included, and the eight general delimiters, with the braces
  regular outside a type 4 program (erratum #365). A comment ends before CR or LF, and it is skipped
  wherever white space is, inside dictionaries too.
- Every Table 3 escape. An octal escape takes one to three digits, and high-order overflow is ignored
  (`\777` is FFh). A backslash before CR, LF or CR LF is dropped with the marker. An unescaped CR or
  CR LF is one LF, and LF CR is two. Any other escaped byte stands for itself.
- In a hexadecimal string, white space is ignored and an odd final digit is taken as 0. A stray
  byte is logged, and the odd count is recorded for ISO 19005.
- A name's `#xx` is expanded, `#00` is kept and logged, and a malformed escape is kept literally and
  logged.
- Numbers: `+.5`, `-.5`, `1.` and `.5` are reals. `-.`, `.`, `-` and `--5` are keywords and never
  zero. A run of more than fifteen digits is read through the standard library at the same value.
  An integer past 64 bits is read as the nearest real and logged. An exponent is read and logged
  (ADR 0733). A magnitude past a double's range is the largest finite double, never zero.
- `truefalse` is one keyword and is refused where an object is expected.
- A missing `endobj` is tolerated and logged. A stream keyword followed by CR alone, or by
  padding, is read and logged. A direct `/Length` is trusted only where `endstream` follows it. An
  indirect one is applied by the document under the same check. The end-of-line before a searched
  `endstream` is trimmed.
- A reference at another generation than the header's reads as null (§7.3.10).

## What was not read

The cross-reference readers (§7.5, `xref.rs`) and the rebuild (`repair.rs`, 2326's subject),
object streams beyond their use of the same parser, `filter.rs`, the writers (2243 and 2363 read
them), and the content-stream grammar in `pdf-model` beyond its string-end scan.

## Suggested fix groups, in order

1. **dictionary-key-recovery** (K01): in key position, a composite opener has its whole value
   parsed and discarded, or the dictionary is refused. The second fits the module's rule better.
   `parse_damaged_dictionary` needs the same decision.
2. **identifier-range** (K02, K03): a reference outside the identifier's range reads as null and
   consumes all three tokens. A header outside it defines nothing that `N 0 R` can reach. The two
   repair descriptions are restated to name the clause's value and the negative case.
3. **number-salvage-form** (K04): `salvage_number` returns which form its prefix spelled, and the
   token type follows the form rather than the value.
4. **stream-keyword-recovery** (K05): the padding guard takes a comment before the marker, under
   the same `/Length` check.
5. **pins** (K06): one test per behaviour, each citing its clause and asserting the repair class by
   name.
