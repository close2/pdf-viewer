# Q1177: Is a stated removal of producer bytes a loss that the statement page lists?

Asked by round 2320 (review 2320, findings 2320-L06 and L08). This blocks nothing. Until it is
answered, Stated removals are named in the report and in `xmpMM:History`, and not on the page.

## The situation

ADR 3913 cuts character data outside every simple value from an XMP packet. The XMP data model reads
no value there, so the ADR records the cut as *Stated*, not as a loss: no profile is asked, and
`state-every-loss` lists nothing on its appended page. The bytes were the producer's text,
though, and a person reading the packet saw them. Other Stated rewrites write and remove nothing a
reader computes. This one removes bytes.

## The options

1. **A Stated rewrite that removes producer bytes is listed on the statement page** whenever a
   profile states its losses. Every other profile is unchanged.
2. Stated rewrites stay off the page, and `state-every-loss.toml` says so as a recorded choice.

## Recommendation

Option 2 for this case, with the sentence added to the profile. A packet's stray text has no meaning
the page could name. Listing it would mainly teach a reader to skip the page. Finding 2320-L06's
23 unstated losses are the real gap, and they are owed regardless.
