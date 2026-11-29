# Q1347: What does an import do with a comment whose name the page already holds?

Asked by round 2379 (finding 2379-N02). The fix round can make the smallest safe change, refusing
by name, without this answer. The answer decides whether that change stays.

## The situation

ISO 32000-2 Table 166 makes `/NM` "a text string uniquely identifying it among all the annotations
on its page". An FDF or XFDF import copies each comment's `/NM` as it stands and checks it against
nothing. The ordinary review round trip is to export comments, send them, and import them back
with replies added. That round trip puts a second copy of every comment on the page under the
same name. The standard states uniqueness and says nothing about what an importer does with a
collision, so any policy here is a documented choice under principle 5.

## The options

1. **Replace.** The page's annotation of that name is replaced by the imported one, as a §7.5.6
   replacement under its own object number, and this is reported. A re-imported thread updates in
   place. It also lets a comment file overwrite a producer's annotation, so it would pass through
   the restriction policy as a modification.
2. **Rename.** The incoming annotation gets a fresh `/NM`, and the import's `/IRT` strings that
   named it are rewritten. Nothing is lost, and a re-import still draws every comment twice.
3. **Refuse by name**, in `Imported::refused`. Nothing is duplicated, and an updated thread cannot
   come back in. This is the round's recommendation for now, with option 1 as the target once
   deletion and replacement exist (finding N05).
