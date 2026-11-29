# 3969 — Every whole-file verb removes the signatures it cannot keep, and says so

Session 2350. Status: **accepted**. Context: review 2335 findings J02 and J10; `merge.rs`'s
§12.8 reading (ADR 2154); ISO 32000-2 §12.8.1, §12.8.2.2, §12.8.2.3, Table 225, Table 263.

## The decision

- **One rule for `split`, `merge`, `pages` and `optimize`**, in `pdf_transform::signatures`. A
  file the serializer or the linearizer writes is never the file a signature was computed over,
  so §12.8.1's recomputed digest differs and "the signature shall be considered invalid". Every
  signature field crosses without its `/V`, and a warning names each field. `merge` and `pages`
  already did this; `split` and `optimize` carried every signature with a `/ByteRange` that
  named unrelated bytes.
- **`optimize` removes and warns, and does not refuse.** The review offered a refusal unless
  asked. It is not taken: the source is not touched, the output is a new file beside it, and the
  warning (exit 3) names every signature the output no longer states. A reader who wanted the
  signatures still has them in the file they came from. A refusal would only make that reader
  ask twice, and it would be the one verb of four that answers the same fact differently.
- **`/Perms` goes with them.** Table 263's `/DocMDP` and `/UR3` are signature dictionaries.
  `split` and `merge` already leave `/Perms` behind by name; `optimize` now removes it and warns.
- **Table 225's bit 2 is cleared where no signature is left (J10).** "If set, the document
  contains signatures that may be invalidated" is false of such a file. Bit 1 stays, because the
  fields cross. A source whose field hierarchy runs past the walk's depth bound, or which states
  a signed field as a direct object, keeps bit 2, because a signature may then still be in it,
  and the warning says which.

## Cost

A signed document's rewrite is an unsigned document, and the report says so. Keeping a
signature through a rewrite would need §7.5.6's incremental update, which these verbs are not.
