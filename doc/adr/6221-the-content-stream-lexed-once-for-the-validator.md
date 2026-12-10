# 6221 — The content stream lexed once for the validator

Session 2752. Status: **implemented**. Context: `crates/pdf-model/src/content/reader.rs`
(`ContentReader`, `PartLexing`, `Record`), `crates/pdf-archive/src/survey.rs` (`Survey::lexed`),
`crates/pdf-archive/src/table/file_structure.rs` (`record_content_span`), `crates/pdf-archive/src/reach.rs`
(`read_stream_names`); ADR 6142 (the four conditions), ADR 6181 (the third consumer), ADR 6085.

## Context

A part-4 report lexed each content stream three times: the content survey through
`pdf_model`'s `ContentReader`, the hexadecimal walk with `pdf_syntax::Lexer` for ISO 32000-2
§7.3.4.3's `HexadecimalStrings`, and the exemption's `read_names` with a `Lexer` again for the
names the stream states. ADR 6142 named four conditions under which the survey's lexing is the
other two's answer, and a cost owed a measurement first: the viewer's time to first page.

## Decision

**A reader can keep what lexing found, per part, and the survey's readers do.**
`ContentReader::keeping_lexing` (a page's `/Contents`) and `keeping_lexing_as` (one of §7.8.2's
other four, by object) fold each token into a `PartLexing` — the lexer's `HexadecimalStrings`,
the name tokens, and each stretch stepped over after a `BI` — and `take_lexing` hands over the
parts whose reading was the reading of the part alone. ADR 6142's conditions, as built:

1. **Per part.** The window records where each part's bytes end in the whole content
   (`Part::ended_at`), and a token is the part's its first byte is in. Only a string can begin
   in one part and end in the next, across Table 31's white space; one that does drops both
   parts, and so does an inline image whose data runs across.
2. **Read to the end.** Nothing is handed over unless the reader handed out the content's end and
   raised no issue — damage, a bound, a token too long — and nothing was read in bulk or stepped
   over as a string. A form whose decode stated damage is not kept (`stated_damage`).
3. **The same bytes stepped over.** Every `BI` must be followed at once by a stretch stepped over,
   or its part is dropped; the stretch is kept, and the hexadecimal walk takes the part only where
   its own scan of the whole data, under its own resources, resumes where the survey's did. The
   names are not taken from a part with an inline image at all: the survey steps over the image's
   dictionary, and `read_names` reads its names.
4. **The first reading of an object.** The survey keeps the first exact reading by object; every
   exact reading of one object found the same, since the record holds nothing that depends on
   where it was drawn.

Not in an encrypted document: the window decrypts `/Contents` under its role (ADR 3241) and the
two consumers decode through `decoded_stream_data`, which need not choose the same crypt filter.
The exemption takes the record only where the report has already walked the survey
(`Examination::lexed_streams`), never walking it from there (ADR 6085's log order).

**Off the viewer's path by type, because a field was not free.** The record first sat in an
`Option` tested once a token. Over `callgrind_interpret` under `perf stat -e instructions:u`,
pinned: ISO 32000-2's page 101 went from 1 412.6 M to 1 422.3 M (+0.69 %), the owner's
78-million-token `demo_heavy_engineering_A1.pdf` page 1 from 74.48 G to 75.06 G (+0.77 %), and
`issue19971.pdf` and `tracemonkey.pdf` page 1 by +0.25 %. It is now `ContentReader<'a, const
KEEPS_LEXING: bool = false>`: every reader that draws is the default, every fold sits behind
the constant, and the counts are page 101 1 412.6 M → 1 416.7 M (+0.29 %), the heavy page
74.480 G → 74.503 G (+0.03 %), `issue19971.pdf` +0.08 %, `tracemonkey.pdf` +0.15 %. Page 101 by
stage: reading the window +788 instructions, lexing every token +36 K of 73.6 M (+0.05 %); the
rest lies past the operand stage, in interpreter code this change does not touch — where the
compiler places and inlines the reader's instantiation, not work done a token, which the heavy
page would show seventy-eight million times. These probes build with LTO off and sixteen codegen
units; the launch gate's clocked figure is the merge's (`t2-launch_path`).

**The windowed decode stays.** The brief asked for the survey's decode to take the whole read's
where it exists. Within a report it never does: `read_whole` walks the survey first, which is
ADR 6085's log order, and the window already takes the memo's decode where the memo holds one
(`StreamSource::Whole`). The reverse — the whole read taking the survey's — has nothing to take,
because a window holds no whole decode, which is what it exists not to allocate.

## Measured

Over ADR 6085's thirty dearest at PDF/A-4, a report each, pinned to one core, three runs:
94.28 G → 83.18 G instructions (−11.8 %). The reports of all 4 385 files of both corpora at all
six targets are byte-for-byte the same before and after (1 188 909 lines). Shown by
`crates/pdf-model/tests/kept_lexing.rs`: each part equals a `Lexer` of the part alone, with its
image's places; a string run into the next part hands over neither; a `BI` read past drops its
own part only; a reading stopped short hands over nothing.

## Consequences

The whole read's decode of the streams the survey pumped is the one duplicate left between them,
and removing it needs the survey to decode whole — the allocation the window exists to avoid.
`read_names` still lexes the streams the survey never opened and those with inline images.
