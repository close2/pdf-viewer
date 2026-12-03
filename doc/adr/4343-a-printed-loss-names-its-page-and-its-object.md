# 4343 — A printed loss names its page and its object

Session 2506. Status: **accepted**, built. Builds ADR 4337's "named with page and object number".

## Decision

1. `Unsupported::Annotation` carries the annotation's object (`None` for a direct dictionary in
   `/Annots`, which has none). The interpreter keeps the annotation being drawn while its appearance
   runs, so every report raised on the way, an undecodable stream included, carries it. The viewer
   words it "an annotation (object *n*) was not drawn: …".
2. **The page number is the print page's to add**, because the interpretation of one page does not
   know which page of a job it is and the screen's reports already travel with their page.
   `Query::PrintPage` puts "page *p*: " before every sentence the interpretation produced; its own
   refusal already began "page *p* will not print".
3. Check 1's sentences are built with both: "field *name* (object *n*, page *p*) …".

## Consequences

A print job's reports can be read away from the page they came from, which a windowless job's are:
there is no screen beside them.
