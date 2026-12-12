# 6734 — A bilevel image past the budget under a mask keeps its refusal, and the refusal names why

Session 2816. Status: **accepted**. Context: ADR 6669 (the reduction), ADR 6733, `doc/questions/A2264`.
Clauses: ISO 32000-2 §8.9.6.3, §8.9.6.4, §11.6.4.3, §11.6.5.2.

## The question

ADR 6669 draws a `CCITTFaxDecode` or `JBIG2Decode` image past `MAX_SAMPLES` from the mean of each
k × k square of its samples only where nothing pairs with those samples by position: no `/Mask`, no
`/SMask`. Round 2816 was asked to reduce the image and its mask together where both reduce by the same
k onto the same grid, and to keep the refusal by name where they cannot.

## What a mean under a mask is

§8.9.6.3's stencil and §11.6.5.2's soft mask each give every sample of the image its own opacity
αᵢ beside its colour cᵢ. A square of n such samples, drawn over a backdrop B, shows
Σ (αᵢ cᵢ + (1 − αᵢ) B) ÷ n: an opacity of Σ αᵢ ÷ n and a colour of Σ αᵢ cᵢ ÷ Σ αᵢ, the mean of the
products. Two separate means do not give it. Two samples, the image white then black, the stencil
marking the first only: the square is white at half coverage, where the image's mean (mid grey) at the
stencil's mean (half) is grey at half coverage, a picture neither stream holds. So a reduced decode
under a mask needs, for each square, the count of each of the four pairs (mask bit, image bit), and the
two streams decoded in one pass beside each other; the worker decodes one stream a request.

§8.9.6.4's colour key is a test on each one-bit sample, which a mean is not, and stays refused for that.

## The decision

**The refusal stands, and now says which entry kept the image from being drawn reduced.**
`ImageError::TooLarge` carries `not_reduced`, read by its sentence: "image of N samples exceeds the limit
of 268435456, and is not drawn reduced: its /Mask (§8.9.6.3) marks each sample, and a mean under it
needs each square's pairs of samples (ADR 6734)", and likewise for an `/SMask` (§11.6.5.2), a colour-key
`/Mask` (§8.9.6.4), a `/Mask` this reader does not apply, a filter that is neither of the two one-bit
ones, levels that are neither greys nor a stencil's, and a grid past the 2³⁰ a reduced decode is
given room for. `None` on every route the reduction does not reach.

**The joint reduction is not built here**, for its size against this round's three hours and the gates
it owes, not its difficulty; no corpus document is yet known to want it (ADR 6669's census of 44
bilevel images past 2²⁸ did not read their masks, and round 2816's record states what a census that
does found). What it needs, in order:

1. A paired request: both sources (CCITT parameters or JBIG2 globals each), the side k, and the four
   levels the parent reads off its own route (the image's two greys, the mask's two opacities).
2. In the worker, the mask decoded first and held packed (one bit a sample, at most 2³⁰ of them, the
   128 MiB `hayro-jbig2` already holds for a page), then the image's rows counted beside its rows a
   square at a time: Σ αᵢ and Σ αᵢ cᵢ exactly, as integers, and one grey and one opacity a square.
3. Two bytes a square, so k is chosen for 2²⁶ squares to keep the answer within half the response limit;
   the parent's raster is four bytes a square (256 MiB at most), with §8.9.6.3's shape or §11.6.5.2's
   opacity as its alpha, as the unreduced route carries them.
4. Tests against a full-resolution reference: the corpus scan as image and its complement as stencil,
   reduced at 2, 3 and 5 through the worker, against Σ αᵢ cᵢ ÷ Σ αᵢ and Σ αᵢ ÷ n counted a sample at a
   time; a `/Matte` (§11.6.5.3) keeps its refusal, its pre-blending being on the full grid.

## Evidence

`pdf-model`'s image tests: a planted 16 400² CCITT image with a stencil `/Mask`, and one with an `/SMask`,
are refused, each naming its entry and clause; a colour-keyed one names §8.9.6.4.
