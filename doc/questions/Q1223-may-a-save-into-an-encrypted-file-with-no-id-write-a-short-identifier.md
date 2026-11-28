# Q1223 — May a save into an encrypted file with no `/ID` write a short identifier?

Source: round 2334, finding 2334-P01 (`doc/reviews/2334-encryption-audit.md`).

## What is being asked

Some old files are encrypted with the standard security handler at revision 2, 3 or 4 and state no
trailer `/ID`. Table 15 requires one, and the reader records `ENCRYPTION_ID_MISSING`. These files
open: the producer and this reader both hashed an empty first identifier into §7.6.4.3.2 Algorithm 2
step (e). When a person saves an annotation or a field into one, §7.5.6's update writes a new
`/ID`, as Table 15 asks. The file's key is a hash of `/ID[0]`, so the saved file then opens for
nobody, whatever password is given. That is the bug, and it is fixed either way. The question is
what the save does instead, because the standard leaves no conforming answer: Table 15 wants `/ID`
strings of "a minimum length of 16 bytes", and only an empty first string keeps the key.

## The three answers

1. **Refuse the save by name** (the recommendation): "this file's key depends on an identifier it
   does not have (§7.6.4.3.2 step e), so an update cannot be appended". The person keeps an
   unchanged file. A host may offer a whole-file "save a copy" encrypted afresh under revision 6
   with passwords the person supplies (`Protect`, ADR 1161), and that copy is conforming.
2. **Write `/ID [<> <digest>]`**: the saved file opens everywhere this one did. Its first identifier
   breaks Table 15's 16-byte minimum, and the departure is recorded as a repair.
3. **Write no `/ID` at all in that update**: the source's own state is kept and repeated, and
   Table 15's requirement goes unmet exactly as it was before the save.

## What is done meanwhile

Nothing has changed in the tree. The fix round for review 2334's group A builds answer 1 unless
this question is answered otherwise. Answer 1 is a refusal, which can later become answer 2 without
revisiting the shape.
