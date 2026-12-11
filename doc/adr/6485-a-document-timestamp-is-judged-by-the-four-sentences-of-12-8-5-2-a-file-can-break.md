# 6485 — A document timestamp is judged by the four sentences of §12.8.5.2 a file can break

Session 2785. Status: **accepted**. Context: ADR 6437, which left the `DocTimeStamp` population to
this row; ADR 3230, the reading of "the entire PDF file" `pdf_signature` holds; ADR 1039, whose trust
anchors are a host's. Clauses: ISO 19005-4 section 6.5.3; ISO 32000-2 §12.8.1, §12.8.5.2, §12.8.5.3
and Table 255.

## What binds a file

Part 4's section 6.5.3 sends a timestamped file to ISO 32000-2's document timestamp clause in its
first sentence; its last is conditional on an aspiration and binds nothing a file states
(`crate::coverage`). §12.8.5.1 states a purpose and §12.8.5.3 a process, so the file's rules are
§12.8.5.2's, four sentences, each a check of
`signatures/timestamped-file-follows-the-base-standard`:

1. "The timestamp token shall be an Internet RFC 3161 TimeStampToken, as updated by Internet RFC
   5816 , obtained from a trusted timestamp authority." `/Contents` is read by
   `pdf_signature::timestamp::token_of`, and what it is instead is the finding. Two of its refusals
   are the reader's bounds rather than the token's departures (an imprint digest this program does
   not compute, a serial number past RFC 3161's 160 bits) and pass unjudged.
2. "The ByteRange key shall cover the entire PDF file, including the signature dictionary but
   excluding the Contents value." Read by `Signature::coverage`, `excluded` and `signed_end`, under
   ADR 3230's reading: the end of the file, or of the revision the timestamp's own update ends, which
   §12.8.5.3's later timestamps need of an earlier one. The string is accepted with or without its
   delimiters, as the Annex B.1 row accepts it; the rule that it fit the gap precisely is
   §12.8.3.3.1's, the PKCS#7 sub-filters' clause.
3. "The hash value computed over that byte range shall be sent to a timestamping authority and the
   TimeStampToken which is received shall be placed in the Contents key." Its trace in a file is the
   token's imprint, which Table 255's `Contents` entry states as a rule of the file; read by
   `Signature::integrity`, which also holds the `TSTInfo` to a `message-digest` attribute.
4. "The existence of one or more document timestamps shall be determined by examining signature
   fields (see 12.7.5.5, "Signature fields")." With §12.8.1's "The timestamp signature dictionary of
   a document timestamp signature shall be the value of a signature field and shall contain a
   ByteRange entry", a `DocTimeStamp` dictionary no field holds fails; *held* is ADR 6437's.

## Not judged

- **Trust, and the token's signature.** Anchors are a host's (ADR 1039), and a signature verifying
  under the certificate the token itself carries says nothing about a *trusted* authority.
- **RFC 3161's rules past the grammar `pdf_signature` reads**, and RFC 5816: neither text is held
  (`doc/md/rfc/` holds RFC 3125 and RFC 5280).
- **§12.8.5.3's validation material**: what was *used* is the verifier's process, and the path turns
  on the anchors. Its sentence on the `DocMDP` restrictions binds a processor.
- **A `Sig` dictionary stating `ETSI.RFC3161`**: Table 255's `SubFilter` entry under §12.8.1, not
  §12.8.5.

## The corpus, and the converter

A census of the 3 413 PDF files under `doc/veraPDF-corpus`, `doc/corpora` and `doc/corpora-own`,
object streams expanded with qpdf, finds no `DocTimeStamp` and no `ETSI.RFC3161`; it found one
planted inside an object stream that a search of the raw bytes missed. No corpus verdict moves, so
the unit tests build their token from RFC 3161's grammar, and four of five fail with the predicate
neutered. The converter answers as the other signature rows: `crate::signatures` removes every
signature field's value, a `DocTimeStamp` among them, and the assertion is the loss.
