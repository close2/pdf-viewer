# Q1346: Should a host say who wrote an annotation a person adds?

Asked by round 2379 (review `doc/reviews/2379-annotation-authoring-audit.md`, "Not filed, and
why"). This blocks nothing. Annotations are written without the entry today, as ADR 0196 decided.

## The situation

ISO 32000-2 Table 172's `/T` is "the text label that shall be displayed in the title bar of the
annotation's popup window when open and active", and every commenting tool fills it with the
author's name. ADR 0196 leaves it out because "a person's name is not something any part of this
program knows". Since ADR 1160 the save has had one input from the host, the clock. A name could
reach the save the same way, as a host statement that the core writes and never invents. A
document reviewed by three people through this program shows three unlabelled threads.

A name is personal data, and once written it stays in the file's earlier revisions under §7.5.6.
That is why this is a question and not a fix.

## The options

1. **A host setting, empty by default.** The person types a name once in the host's preferences.
   The core writes `/T` only where one is set, and the sandbox gains nothing because the host
   states the name, as it states the clock. This is the round's recommendation.
2. **The same, but seeded from the operating system's account name**, with the field shown for
   the person to change before first use.
3. **Keep ADR 0196 as it is**: no `/T`, ever.
