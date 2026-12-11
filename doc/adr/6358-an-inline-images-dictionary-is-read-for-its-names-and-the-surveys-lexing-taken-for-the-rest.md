# 6358 — An inline image's dictionary is read for its names, and the survey's lexing taken for the rest

Session 2769. Status: **implemented**. Context: `crates/pdf-archive/src/reach.rs`
(`read_stream_names`, `image_dictionary_names`); ADR 6142 (the four conditions), ADR 6221 (the
survey's lexing kept per part, and what it left), ADR 6325 (the whole read's decodes), ADR 6085.

## Context

ADR 6221 let the exemption's `read_names` take the content survey's lexing of a stream, and left it
lexing two kinds itself: streams the survey stepped over an inline image in, because the survey
steps over the image's dictionary with its data and the dictionary can name a colour space
resource (ISO 32000-2 §8.9.7), and streams the survey holds no lexing of.

A census over ADR 6085's thirty at PDF/A-4, by a temporary probe counting `read_stream_names`'s
calls: 4 791 took the survey's lexing. 11 calls (6 streams, nearly all of it one file,
`447403.pdf`) lexed 171.9 MB where the survey stepped over 201 images, 160.7 MB of it image data
that the lexing scans past. 163 calls lexed 3.9 MB the survey holds no lexing of, in three files:
162 page parts or glyph procedures and one form.

## Decision

**A stream with inline images takes the survey's names, and only its images' dictionaries are read
here** (`image_dictionary_names`). The survey's part lexing equals a `Lexer` of the part alone
outside the stretches it stepped over, each from where a `BI` ended to where the survey resumed
(ADR 6221). Each stretch is read as the whole lexing reads it from that place: names up to `ID`, a
later `BI` moving where the image begins, then the same `inline_image::scan` under the same empty
resources. That is ADR 6142's third condition, held against this function's own scan rather than
the hexadecimal walk's: where every scan resumes where the survey did, the two readings meet the
same tokens everywhere else, and the survey's names with the dictionaries' are the whole lexing's
answer. Where one does not, or the data ends before an `ID`, the stream is lexed whole as before.
The data is still decoded, for the dictionaries and the scans; the whole read decodes these streams
anyway (ADR 6325), so the memo's misses do not move.

**A stream the survey holds no lexing of is lexed here, as before.** Where the survey never opened
it, this is its one lexing. Where the survey read it and withheld its lexing, the hexadecimal walk
lexes it too, but that walk scans each image under the resources in force and from its `BI`, so its
lexing could answer here only for a stream with no image, and a join would order the walk before
the exemption. At 3.9 MB over the thirty, about 2 % of what this function lexed, it is left as
measured.

## Measured

As round 2752 measured: a release probe with LTO off and sixteen codegen units, the thirty at
PDF/A-4, `instructions:u` pinned to one core, three runs each, with ADR 6357's change in both:
**80.37 G → 80.04 G (−0.41 %)**, every run within 0.01 %; the memo's misses 9 329 both. The reports
of all 4 385 files of both corpora at all six targets are byte-for-byte the same before and after
(1 188 909 lines).

`tests/reach.rs`'s `a_colour_space_an_inline_images_dictionary_names_is_invoked` reads a `/CS` that
names a colour space resource after the survey has walked the stream, and with no survey walked.
Planted, with the dictionaries' names dropped, its first assertion fails.
