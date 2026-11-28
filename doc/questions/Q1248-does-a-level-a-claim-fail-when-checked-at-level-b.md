# Q1248 — When a file is checked at a lower part 2 level than it claims, does the claim fail?

Source: round 2341, review `doc/reviews/2341-pdfa-validator-audit.md`, finding 2341-A03.

## What is being asked

ISO 19005-2 section 6.6.4 requires a Level A file to state A, a Level B file to state B and a Level U
file to state U. Clause 5.2 says a Level A file meets every requirement of the part. Clauses 5.3 and
5.4 exempt Levels B and U from 6.2.11.7 and 6.7 only, and section 6.6.4 is in neither exemption.
(This is paraphrased; the part is not quoted in this tree.) Today the validator accepts A, B or U at
every part 2 target. A03 shows the plain case: a file stating B is passed at 2u, and it should not
be. This question is about the other direction. A file states A, and a person asks whether it is
PDF/A-2b.

## Options

1. **The claim is part of the level.** At 2b, only B passes; at 2u, only U passes. This is the
   literal reading of section 6.6.4, and it matches how this crate already treats part 4's flavours.
   Under it, a 2a file is not a 2b file.
2. **A higher claim satisfies a lower target.** At 2b, A, B and U pass; at 2u, A and U pass. This
   reads Level A as including Level U and Level B, which is how clause 5's structure reads. A file
   stating B is still refused at 2u. Recommended, because it makes "is this 2a file also 2b" answer
   yes, and only the wrong-direction claim fails.

## What the tree does meanwhile

It accepts any of A, B or U at every part 2 target. A fix round can make a lower claim fail against
a higher target (B at 2u, B or U at 2a) without waiting for this answer, because both options agree
on those cases.
