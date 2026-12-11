# 6437 — A signature no signature field holds fails both parts, a user rights signature included

Session 2779. Status: **accepted**. Context: ADR 1003, whose population is the field tree; ADR 5638,
which answered a signature row in the converter in the same change. Clauses: ISO 19005-2 sections
5.1 and 6.4.3; ISO 19005-4 sections 5.1 and 6.5.1; ISO 32000-1:2008, 12.7.4.5, 12.8.1 and Tables
252 and 258; ISO 32000-2 §12.7.5.5, §12.8.1, §12.8.5.2 and Tables 255 and 263.

## The conflict, and what settles it

Each part lets a conforming file hold user rights, certification and approval signatures, and
requires all of them to be specified through signature fields. For two of the kinds that is the base
standard's own rule: ISO 32000-2 §12.8.1 says "The signature dictionary of a certification signature
shall be the value of a signature field and shall contain a ByteRange entry", and the same of an
approval signature, as ISO 32000-1:2008, 12.8.1 does before it. For the third it is the opposite:
both editions send a usage rights signature's dictionary to the permissions dictionary's `UR3` entry,
"(not from a signature field)".

Each part's section 5.1 settles it. A conforming file adheres to the base standard *as modified by*
the part, and the part's sentence names user rights signatures among the ones it requires in a
field. So in a PDF/A file a `UR3` signature is a signature field's value too. The other reading —
that the sentence binds only the kinds the base standard already puts in a field — leaves the part's
naming of user rights signatures saying nothing, which is the reading
`doc/habits/reading-the-specification.md` rejects. veraPDF's part 2 witness `6-1-12-t01-pass-a`
carries its `UR3` signature in a field: agreement, and evidence only.

## The population

- The values of the permissions dictionary's `DocMDP` and `UR3` entries, which Tables 258 and 263
  define as signature dictionaries.
- Every object a cross-reference section names whose `Type` is `Sig` (Tables 252 and 255), the
  population every row of the crate binds (`Examination::objects`).

*Held* is the `/V` of a field-tree node whose `/FT`, stated or inherited, is `Sig`, compared by
object number; a permissions entry written as a direct dictionary is held by no field. Not judged: a
dictionary that states no `Type` and is no permissions entry, because both tables make the entry
optional; a `DocTimeStamp` dictionary, which is none of the three kinds, and whose own field rule
(§12.8.5.2) belongs to `signatures/timestamped-file-follows-the-base-standard`; a field below the
walk's depth bound of thirty-two.

## The corpus, and the converter

A census of the 2 910 PDF files under `doc/veraPDF-corpus`, `doc/corpora` and `doc/corpora-own`, each
read with its object streams expanded, finds no signature dictionary of either kind outside a
signature field. The census reported one when a planted file had its field's `/V` pointed elsewhere.
So the row moves no corpus verdict. The doc comment saying the corpus holds a signature that only
`/Perms` names is struck.

The converter answers the row the way it answers the Annex B.1 rows: `crate::signatures` already
removes every signature its three routes reach, including the permissions dictionary's two entries.
`tests/archive_unconsidered.txt` makes a row's check and its converter answer one change, so this
validator round edits `decision/annotations_and_attachments.rs`, a converter file the converter
lane's round does not touch.
