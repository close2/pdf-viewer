# Q1635 — Is the fresh copy encrypted at revision 6, or under its own handler?

Source: review 2471, finding `2471-M02`; A1223, ADRs 4172 and 4219.
Status: **open**. It is answered when
`A1635-is-the-fresh-copy-encrypted-at-revision-6-or-under-its-own-handler.md` exists beside this
file.

## Why it needs the owner

A1223 agreed to Q1223's option 1. Its reading says: refuse the update by name, and "let hosts offer
a whole-file 'save a copy' freshly encrypted under revision 6 via `Protect`".

ADR 4219 built the copy differently. The copy keeps the source's own handler at revisions 2 to 4,
and derives a new RC4 or AES-128 key from a new sixteen-byte identifier. Algorithm 3's `/O` is kept,
so both of the source's passwords still open the copy. The ADR rejects revision 6 for two reasons:
it needs both passwords again, which nothing in an opened document yields (ADR 1161), and it would
change what a reader of the copy is asked for.

That is a reasonable argument, but it changes an owner's agreed answer, and A1223 still says
"Owes: none". It has one further consequence. The file this program writes fresh is encrypted with
algorithms ISO 32000-2 lists as "deprecated in PDF 2.0": RC4, and 128-bit AES in CBC mode.

## Options

1. **Keep the handler, as built.** A1223 gains a line recording the change, and ADR 4219 an owner
   pointer. The copy opens with the same passwords as the source, and is as weak as the source.
2. **Revision 6, as A1223 agreed.** The window asks for the user and owner passwords for the copy,
   and writes `/V 5 /R 6` with AES-256. The copy no longer uses a deprecated algorithm, but the
   reader types passwords to save.
3. **Both.** Option 1 by default, with option 2 offered beside it in the same question to the
   reader.

## Recommendation

Option 3. Option 1 keeps "save a copy" a single press for the person who only wants their edits
kept, which is what the refusal interrupted. Option 2 is what A1223 asked for, and it is the only
way this program writes an encrypted file that does not use what the standard deprecates.

Until the owner answers, the tree stays as built.
