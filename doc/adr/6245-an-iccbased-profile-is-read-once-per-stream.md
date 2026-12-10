# 6245 — An `ICCBased` profile is read once per stream

Session 2755. Status: **accepted**. Context: ISO 32000-2 §8.6.5.5 (Table 65); ADRs 0069, 2448,
4619, 5687, 5958. Code: `crates/pdf-colour/src/colour/profiles.rs`,
`crates/pdf-colour/src/colour/parsing.rs` (`parse_icc_based`, `read_profile`).
Test: `crates/pdf-colour/src/colour/profiles.rs::two_arrays_naming_one_stream_share_one_reading_of_it`,
which failed with the memo's lookup answering nothing and passes with it.

## The finding

The census of both corpus caches (session 2755) ran every document's first page under a wall clock.
`GHOSTSCRIPT-696439-0.pdf` (Tika issue tracker) did not finish in 120 s; poppler draws the page in
6 s. The page draws 1 905 images, and each names the same 2.6 MB CMYK profile through an inline
`[/ICCBased 5 0 R]` array. Every draw parsed the space twice — once for the image's colour, once for
its decode — and every parse inflated the stream and read the profile's tables again. A profile of
the run: `zlib`'s inflation 43%, `memset`/`memmove` 23%, `icc::Profile::parse_reporting` and its
`mft` tables 18%.

The decoded-stream memo does not reach it: the images' own decodes evict a stream that large, and the
parse of the tables sits above the memo anyway. `shading::Cache::spaces` (ADR 0069) solved the same
shape for shadings, keyed by the *space's* object; an image's space is usually an inline array, which
has no identity to key by.

## The decision

The profile branch of `parse_icc_based` is a function of the stream alone — its bytes, its
damage, and its own `/Range` — and reads no resources, no graphics state and no `Reading`. So its
answer is kept per **profile stream object** in a memo held by the document
(`Document::derived`, ADR 2448), which lives exactly as long as the immutable bytes it is derived
from. Both answers are kept: a profile, and a stream that gave none. The bound a reading reached is
kept with it, and a hit records the cut and reports the refusal exactly as the first reading did, so
nothing a page reports depends on whether the memo was warm.

The memo holds at most four profiles' worth of decoded bytes (`4 × MAX_PROFILE`, 64 MiB); past
that a profile is read and not kept. A poisoned lock answers nothing and the caller reads the stream.

## What it costs

One `HashMap` lookup under a mutex per `ICCBased` parse, and the profiles held for the document's
life under the bound above. An inline stream cannot be an `ICCBased` operand (§7.3.8 makes every
stream indirect), so no answer is unkeyed except one reached without a reference, which is read as
before.
