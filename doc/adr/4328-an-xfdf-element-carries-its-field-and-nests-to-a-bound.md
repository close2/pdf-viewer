# 4328 — An XFDF element carries its field down, and the elements nest to a bound

Session 2502. Status: **accepted**. Context: review 2496 finding B12, `forms_data`'s
`MAX_FIELD_DEPTH`, XFDF 3.0.

**The decision.** Each open element's frame carries the innermost recorded field at or above it,
inherited from its parent and replaced by a `<field>` that records one. A `<value>` or a
`<value-richtext>` reads its field from its own frame in constant time, and no longer searches every
open element. `MAX_ELEMENT_DEPTH`, four times `MAX_FIELD_DEPTH`, bounds how deep elements are read.
That is room for a path at the name's bound with an unnamed element around every part. Past it an
element is read as unknown, so nothing under it is read, and `owed` names the cut. The unnamed
`<fields>` that the name's bound never counted can no longer make an import in the host quadratic.
