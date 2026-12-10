# 5648 — A written appearance carries the annotation's opacity

Session 2680. Status: **accepted**. Context: review 2367 finding E01; ISO 32000-2 §12.5.2
Table 166, §8.4.5 Table 57.

## Context

`pdf_model::appearance::for_annotation_in` builds the stream the archive conversion writes as an
annotation's `/AP /N`. The viewer applies `/CA` and `/ca` outside a construction it draws itself,
but Table 166 says `/CA` "shall not be used if the annotation has an appearance stream ... in that
case, the appearance stream shall specify any transparency". Once written, every reader drew the
mark opaque. The premise holds: the stream set no graphics state, and nothing else recorded the
opacity.

## Decision

Where `/CA` or `/ca` is below 1.0 and the stream draws anything, the stream's resources gain an
`ExtGState` (`AnnotationOpacity`) stating both, read as the viewer reads them — `/ca` absent takes
`/CA` — and the content selects it before its first mark. The viewer's own path is untouched: it
does not draw `for_annotation_in`'s stream. Under a PDF/A-1 target the stated opacity is now in the
output for the second verdict to see, instead of lost unseen.

## Consequences

`appearance::opacity_tests::a_written_appearance_carries_the_annotations_opacity` holds `/CA` alone,
`/CA` beside `/ca`, and the opaque cases that write nothing. `/BM`, which Table 166 places under the
same sentence, is left as written.
