# 5943 — A CID-keyed CFF's ROS is first, and veraPDF's warning says otherwise

Session 2717. Status: **accepted**.
Context: Adobe Technical Note #5176 section 18 and Table 10; ISO 32000-2 §9.7.4.2 and Table 124
(`CIDFontType0C`: "shall conform to Adobe Technical Note #5176"); ADR 3446 (the CID-keyed rewrite);
round 2712's record (veraPDF 1.30.3 warns on every Table 117 output).

## Context

Every output of the three Table 117 fixtures passes veraPDF, which logs on each "The Top DICT does
not begin with ROS operator".

## The reading

The note requires `ROS` to be the first operator of a CIDFont's Top DICT. The written program's Top
DICT is `1d 00 00 01 87 1d 00 00 01 88 1d 00 00 00 00 0c 1e …`: three five-byte integers and then
`ROS`, so ROS is first. Every CFF writer in `pdf-font` (`cff_rekeyed`, `type1_to_cff`,
`embed/cff`) writes it first.

The warning is veraPDF's. Its `CFFFontProgram.isCIDFont` (1.30.3, read from the class's bytecode)
looks for `12 30` at an offset guessed from the first operand's width alone (5, 6, 7 or 9 bytes in),
which holds only where the three operands sum to the first's width plus four; otherwise it parses
the whole Top DICT, and `containsROS` logs the sentence **when that parse finds ROS**, then returns
true. Called on our program directly it logs the warning and answers `isCIDFont = true`. An Adobe-
style minimal encoding (`f8 1b f8 1c 8b 0c 1e`) misses the guess the same way. The sentence is not a
finding about the font.

## Decision

No change to the writers. `cid_keyed_by_map`'s test now parses the written Top DICT and holds its
first operator to `ROS`, so the reading is checked rather than remembered.
