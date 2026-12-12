# 6965 — print-job's, viewer-confined's and pdf-vfs's refusals carry their cause

Session 2845. Status: **accepted**. Context: review 2038's fix queue, the audit lane's typing of
refusals after ADRs 6885 and 6901; CLAUDE.md principle 1 (every error typed and propagated). Code:
`print_job::xps::ZipError::{NameNotText, Inflate}`, `ReadError::Table(DisplayListError)`,
`ImageAsPng::NotTheImagesGrid`; `viewer_confined::Uncarried::cause`,
`ProtocolError::NotText::cause`; `pdf-vfs`'s `WireError::NotText::cause` and the worker's
`NotPresent` and `Refused` sentences. Tests: `a_part_name_that_is_not_utf8_says_where_it_stops`,
`a_deflate_stream_that_does_not_decode_carries_the_decoders_words`,
`a_codestream_of_another_grid_says_so_rather_than_undecoded`, two
`a_refused_field_carries_what_the_message_stated`, `an_uncarried_list_names_the_display_lists_refusal`
and `page_zero_says_why_it_is_no_page`.

## Context

`print-job` held 33 `map_err(|_| ..)` sites, `viewer-confined` 25 and `pdf-vfs` 9. Most were a
count or a width. The rest dropped a cause a reader of the refusal could use, and five reported a
value other than the one the message stated: three XPS readings named the attribute where its
value belonged, a generation number past a `u16` was reported as `u32::MAX`, and a resolution past
a `u32` as `0`.

## Decision

The kinds are ADR 6885's:

1. **Carried.** A ZIP part name that is not UTF-8 holds its `Utf8Error`; a deflate stream that does
   not inflate holds the decoder's words, as a sentence beside `Deflate`'s because `io::Error` is
   neither `Clone` nor `Eq`. `ReadError::Table` holds the display list's `DisplayListError`. A
   wire string that is not UTF-8 holds its `Utf8Error` on both transports. `Uncarried` gains
   `cause: Option<Uncodable>`, set where a print page's marks did not encode, so the sentence the
   worker sends names which of the list's refusals it was. `pdf-vfs`'s worker puts the selection
   grammar's `ParseError` and the information file's `Utf8Error` in its sentence.
2. **The value stated, not another.** The page size, root transform and em size refusals carry the
   attribute's text; the generation number and the resolution carry the number on the wire.
3. **Told apart, not carried.** `ImageAsPng::Undecoded` meant both "the sandbox refused" and "the
   frame is not the image's grid"; the second is `NotTheImagesGrid`. The sandbox's words are not
   kept: `ImageAsPng` is a tally a job reports by kind, and a sentence would split one kind into as
   many rows as the decoder has words.
4. **Kept, the reason at the site.** Integer and slice conversions that refuse only past a width;
   `try_reserve` after the length was checked (the allocator is the one cause, which `NoRoom`
   names); `FileBytes::from_handle`, `FileBytes::whole`, `add_clip`, `add_soft_mask` and
   `LanguageTag::stated`, each refusing one way; a float parse whose text the refusal already
   carries; and three brushes the writer asks for after the classification admitted them, where a
   refusal is the two disagreeing, which `WriteError::Inconsistent` names.

No site turned a refusal into a silent default. Two sentences were untrue and are corrected: a
document on disk on a platform that passes no descriptor crosses whole, so `Command::Open`'s
refusal there is a want of room, not the platform; and `NoRoom` for a table's reservation counted
elements where it says bytes.

## Consequences

`ImageAsPng`, `ReadError`, `ZipError` and `Uncarried` change shape. No crate outside `print-job`
names `ImageAsPng::Undecoded`, `ReadError::Table` or a `ZipError` variant, and every construction of
`Uncarried` is in `viewer-confined`. Sentences change only where a refusal now names its cause.
