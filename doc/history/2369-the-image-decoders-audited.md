# 2369 — The image decoders audited: JBIG2, CCITT, JPX, DCT and inline images

A read-only round on main at `1770b6cff`, worked in the worktree `pdf-viewer-audit5`. It built
nothing and fixed nothing. It checked the image path against §7.4.6 to §7.4.9, §8.9.5 to §8.9.7
and §11.6.5.2: CCITT's Table 11, JBIG2's globals and region coverage, DCT's Table 13 and Adobe
marker, and JPX's colour precedence, opacity and depths. It also checked `/Decode`, the three
kinds of mask, `/Matte`, inline-image abbreviations and `/Interpolate`. The review is
`doc/reviews/2369-image-decoders-audit.md`. The findings are in
`doc/reviews/2369-image-decoders-audit/findings.json`: 5 findings, 1 medium and 4 low.

- **G01.** A `DCTDecode` image mask is painted as an opaque grey picture, not a stencil in the
  fill colour. As an explicit `/Mask` it masks nothing.
- **G02.** On a `JPXDecode` image that takes its colour space from the codestream, a colour-key
  `/Mask` is dropped and a `/Matte` goes unread, because `colour_space` errs on the absent entry.
- **G03.** A soft mask that states no `/ColorSpace` is refused, while one that states the wrong
  one-component space is applied on ADR 1268's argument.
- **G04.** A `/BitsPerComponent` that contradicts the codec's delivered depth is ignored without a
  record, and the colour key is still bounded by it.
- **G05.** `ycck_to_cmyk`'s doc comment is two merged comments that disagree on the Adobe
  convention.

Most of what was checked held: Table 11's entries, the full JBIG2 region set, Table 13's ranking,
the §7.4.9 precedence choice, stencil `/Decode [1 0]`, the inline abbreviations under the erratum,
and the raster cache key. One premise was tested and dropped. The JPX grid-mismatch refusal looked
inconsistent with the DCT route, but ADR 0340 argues the contrast from §7.4.9's own "shall match".
Earlier image findings (2038, 2142, 2307, 2313, 2333, 2364-D14) were read for overlap and are not
filed again. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
