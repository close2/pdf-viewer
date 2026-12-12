# Q2357 — Does A2308 take §12.5.6.23 out of `departed` while four refusals remain?

Source: round 2856; ADR 7053 §3; `doc/questions/A2308`; ADR 6165 stage 4.
Status: **open** — answered when `A2357-does-a2308-take-12-5-6-23-out-of-departed-while-four-refusals-remain.md` exists beside this file.

## What is asked

A2308 chose option 1 and "Owes: ... ending §12.5.6.23 departed status". Q2308 had said the row
would leave `departed` once the deep raw path was built and tested, and ADR 6165's stage 4 said the
same. Round 2856 built and tested it (ADR 7053). But the row's note names more than that one case as
the reason it is `departed`, and these are still refused by name:

1. a `JPXDecode` component that is irreversible and deeper than twenty-four bits — ISO/IEC 15444-1's
   irreversible transform is real-valued and the decoder reconstructs it in `f32`, exact to 2^24
   (ADRs 2470, 6165);
2. a 38-bit component's integer 0 outside the region, which a 38-bit codestream cannot state
   (E-2's `Mb` of at most 37; the owner's A2246 chose refusal for it);
3. a two-input calculator function under a function-based shading the region meets, which no
   stitching function divides (ADR 2528).
4. a deep raw codestream of **five and more** components: the writer carries it back raw (ADR 7053),
   but the tree's decoder (`hayro-jpeg2000`'s raw-codestream parser assumes grey or sRGB) reads no
   such source, so the page is refused at its decode. Ending it is a `pdf-sandbox` change (a JP2
   header with no colour box given to a bare codestream of other than one, three or four
   components) that a later round can make; it needs no answer from the owner, only a round.

Each is a case where "they shall remove all traces of the specified content" is not carried out, so
by the ledger's own statuses the row is still `departed`. The round left it `departed` and wrote the
note to name only these four.

## The options

1. **Keep `departed`** until these four are ended or each is re-argued. *Recommended*: the status
   is a claim about the clause, and these are four places the claim would be false.
2. **Take the row out of `departed`** with the four named as recorded limits, if A2308 meant that
   the owner accepts them as the row's settled cost.

Which does the owner want?
