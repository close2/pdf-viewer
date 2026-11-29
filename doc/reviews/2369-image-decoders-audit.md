# Review 2369 — the image decoders audited: JBIG2, CCITT, JPX, DCT and inline images

A read-only audit of main at `1770b6cff`, worked in the worktree `pdf-viewer-audit5`. Nothing was
built and nothing was run except `git`, `grep` and `jq`. The question was correctness on the image
path, not its budgets, which 2307 and 2313 audited. Does each codec's glue do what §7.4.6 to §7.4.9
and §8.9.5 to §8.9.7 say, and where the standard leaves a choice, is the choice stated? The
findings are in `doc/reviews/2369-image-decoders-audit/findings.json`, in 2038's schema: 5
findings, 1 medium and 4 low.

## Not filed again

These earlier findings touch the image path. They were read for overlap and are not filed again:
2038-T05, T06, B11, B14 and B54; 2142-B01, B03, B07, D01 and D03; 2307-S17; 2313-S02, S06, S07 and
S08; 2333's colour findings; and 2364-D14 (the JBIG2 fork's retirement). The audit came across the
fixes for two of them: B14's premultiplied channel is now `premultiplied_opacity_channel`, and
D03's non-stream globals are now refused by name. It did not check whether the others still hold.

## What was checked and held

| Clause | What the tree does | Verdict |
|---|---|---|
| §7.4.6 Table 11 | `/K` by sign; `/EndOfBlock` overriding `/Rows`, with `/Rows` binding only under `false`; `/EncodedByteAlign` before each line's end-of-line codes; `/BlackIs1` as one exclusive-or in the packer; `/DamagedRowsBeforeError` only with `/EndOfLine` true and `/K` ≥ 0, concealed as the clause states; every entry refused by name when it has the wrong type (ADR 3273) | holds |
| §7.4.7 | `/JBIG2Globals` absent, null, a stream or refused by name; JBIG2's 1-is-black inverted once, at the packer; the fork decodes every region type (generic, refinement, text, halftone, pattern and symbol dictionaries, immediate and intermediate) and striped pages of unstated height; nothing is refused for being unsupported (`Error::Unsupported` has no constructor in use) | holds |
| §7.4.8 Table 13 | the marker, then the entry, then the default, in that order; transform 2 as YCCK→CMYK in the encoder's own convention; the inversion left to `/Decode` (§8.9.5.2); progressive decoded; arithmetic and lossless coding outside the clause's baseline-and-progressive and refused by the codec | holds; one comment defect (**G05**) |
| §7.4.9 | `/ColorSpace` wins and the colour specifications are stripped; an `Indexed` declaration takes raw indices; precedence and then approximation choose among specifications; enumerated 12, 16, 17, 18, 20, 21, 24 and Lab drawn; chroma key ignored; depths of 1 to 16 bits kept and deeper ones scaled; the grid must match (argued by ADR 0340); `/Decode` ignored without `/ColorSpace` (ADR 0468) | holds, except where `/ColorSpace` is absent (**G02**, **G03**) |
| §8.9.5.2 | one table per component, multiplication before division, clamped to the permitted range; a base image's wrong-length or non-numeric array refused (ADR 2812) | holds |
| §8.9.5.3 | `/Interpolate` decides the magnified case and nothing else, written down as a choice in `pdf-render` | holds |
| §8.9.6.2 to §8.9.6.4 | stencil `/Decode [1 0]` on every route; an explicit mask must be `/ImageMask true`; colour key tested on raw samples before `/Decode`, at the codestream's depth for JPX | holds, except a `DCTDecode` stencil (**G01**) and a contradicted depth (**G04**) |
| §8.9.7 Tables 91–92 | key and name abbreviations; `I` means `Interpolate` as a key and `Indexed` in a space; device names never resolved through resources (erratum, ADR 0255); `/L` used first | holds |
| §11.6.5.2 Tables 143–144 | `/Matte` inverted before the colour conversion; an `Indexed` parent inverts on its table entries; a mask that is no `DeviceGray` read as its values (ADR 1268) | holds, except an absent space (**G02**, **G03**) |

The raster cache key (stream identity, fill, conversion and the `ColorSpace` resource entry) covers
every input a decode reads, so no cached raster can answer for a different stencil colour or
default space.

## Findings

- **G01 (medium).** A `DCTDecode` image with `/ImageMask true` is painted as an opaque greyscale
  picture, so the fill colour is lost. The same stream used as an explicit `/Mask` masks nothing.
  Table 87's delivered-depth sentence makes the file inconsistent, and the tree neither refuses
  it nor reads it as a stencil. `JPXDecode` has `jpx_stencil`; `DCTDecode` has nothing.
- **G02 (low).** A `JPXDecode` image may leave `/ColorSpace` out. On such an image a colour-key
  `/Mask` is called unusable, and a `/Matte` under its `/SMask` is called unreadable, because
  `colour_space` errs on the absent entry. Both are conforming files drawn wrong: one unmasked,
  the other with a halo.
- **G03 (low).** A soft mask that states no `/ColorSpace` is refused. One that states the wrong
  one-component space is applied, on ADR 1268's argument, which covers both cases equally.
- **G04 (low).** A `/BitsPerComponent` that contradicts the codec's depth is ignored without a
  record. `colour_key_entry` still bounds its ranges by that value, so the same entry is read in
  one place and not in another.
- **G05 (low, teaching).** `ycck_to_cmyk`'s comment is two comments merged. Its two halves
  disagree about whether an Adobe JPEG stores CMYK inverted.

## Fix groups, in order

1. **G1-stencil-codecs**: G01.
2. **G2-jpx-codestream-space**: G02, then G03. They share one change, giving the codestream's
   component count to the sites that ask `colour_space` for it.
3. **G3-depth-consistency**: G04, with a repair class beside `IMAGE_DEPTH_ABSENT`.
4. **G4-teaching**: G05.

## Not read

- `pdf-ccitt`'s code tables (`codes.rs`) and its two-dimensional line decoder; only the line loop,
  end-of-line handling, alignment and concealment were read.
- The internals of `hayro-jbig2` past its segment dispatch and page-height handling, the whole of
  `hayro-jpeg2000`, and `zune-jpeg`.
- `dct/cut.rs`, `dct/restart.rs` and `dct/hostile.rs` (the banded decode), `ahead.rs`, most of
  `device_scale.rs` and `combine.rs`, and the PIMA 7667 equations in `jpx.rs`.
- The bodies of `jpx_samples_to_rgba` and `jpx_stencil`.
- How the CPU and GPU backends sample an image (2338 audited the GPU raster).
