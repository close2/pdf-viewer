# Q1198: May the viewer show the revision a signature signed?

Asked by round 2326 (review 2326, finding 2326-F13). This blocks nothing. Until it is answered, the
viewer reports what changed after a signature was made and shows only the current document.

## The situation

§7.5.6 appends every update and leaves the earlier bytes as they were, so the document as it stood
when it was signed is still in the file, as a byte prefix. ISO 32000-2 §12.8.1 NOTE 1 states what
that is for: "if the signature is valid, the state of the document can be recreated as it existed
at the time of signing". The tree already opens that prefix as its own immutable `Document`
(`pdf_signature::revision::Comparison::signed_revision`) and compares it object by object with the
current one. The comparison reaches the reader as notes. The pages themselves do not: no command
draws the signed revision. The NOTE is informative, so nothing in the standard requires this. The
question is whether it belongs to "what a reader does with an open document".

## The options

1. **Offer each signature's signed revision as a view**, read-only, with a title that names the
   signature and says it shows the document as signed. Drawing it is the ordinary page path over
   the prefix's `Document`; `Document` stays immutable and nothing is written.
2. Keep the comparison as notes only, and record in an ADR that showing the signed revision was
   weighed and declined, with the reason.

## Recommendation

Option 1. The reading and the comparison exist already; what is missing is a command and a title.
It lets a person see what they would otherwise have to trust a list of changes for.
