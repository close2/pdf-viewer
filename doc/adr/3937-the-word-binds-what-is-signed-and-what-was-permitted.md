# 3937 — The word *valid* binds what is signed and what was permitted after it

Session 2323. Status: **accepted**. Context: review 2319 G01, G02, G03; ADRs 1076, 3229, 3230;
ISO 32000-2 §12.8.1, §12.8.2.2.2 (Table 257), §12.8.2.3, §12.8.2.4, Table 255.

## The question

`Verdict::reached` took the digest's `Integrity`, the key's `Authenticity`, the path, revocation
and timestamps. Three things that decide whether the document a reader sees is the one signed
were reported beside the word and never stopped it: a `/ByteRange` that leaves out more than the
signature value or stops inside its revision, a later change the `/DocMDP` level or the `/UR3`
rights do not permit, and a change to a field a `FieldMDP` transform locks, whose comparison had
no caller. The report could say "valid" and, two sentences later, that the standard makes the
signature invalid.

## Decision

`verdict::Binding` is a required input of `Verdict::of` and `Verdict::reached`, read after
question 1 and before question 2, and of `level::determine`'s re-run through `level::Asked`. It
is made only by `Binding::of_range(signature, file)`, so no caller can state the range whole
without measuring it, and carries what the comparison came to through `with_later`.

- **Range** (`Reservation::RangeLeavesBytesUnsigned`): the gap must be the signature value
  (`Excluded::TheSignatureValue`), or `TheDigitsOfTheSignatureValue` or `Nothing`, which leave no
  byte but the value's digits unsigned and so hide nothing; the departure from §12.8.3.3.1's "fit
  precisely" stays a sentence, not a reservation. The range must cover its revision
  (`covers_its_revision`, ADR 3230) for every dictionary: Table 255's `shall` for CAdES, RFC 3161
  and document timestamps reduces to that test, and for the others a range stopping inside its
  revision leaves the rest of it parsed and unsigned whatever the sub-filter says.
- **Later changes** (`Reservation::ChangedAfterSigning`, `binding::Later`): `NotPermitted` where
  Table 257, Table 258 or a FieldMDP lock does not permit a change ("shall invalidate");
  `NotRanked` where this reader could not rank one; `NotCompared` where a transform exists and the
  two states were not compared. The last two withhold because the word would otherwise claim an
  answer nobody reached. The first transform to stop it, in the order `/DocMDP`, `/UR3`,
  `FieldMDP`, is named.
- **FieldMDP** (G02): `signature::field_mdp_of` reads one signature's transforms;
  `viewer_core::notes::Compared` takes the comparison once and gives it both to the verdict and to
  `modifications`, which now says the §12.8.2.4 sentence.

## Cost

A FieldMDP transform with no `/Data` (Table 256 requires one) is `NotCompared` and withholds the
word once anything changed after it. A signature whose range ends a byte short of `%%EOF` with
only white space after is withheld; the strict reading is kept because the clause states where
the range ends. The census example (`signature_algorithm_census`) passes the range half only.
