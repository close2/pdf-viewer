# 4593 — A stream's data is a view of the file

Session 2545. Status: **accepted**. Context: review 2490's N12, review 2498's construction C1 (its
third part) and fix group F2; ADRs 0795, 0809, 4413 and 4414; ISO 32000-2 §7.3.8.1 and §7.3.8.2;
`CLAUDE.md` principles 2 and 3.

**The decision.** `pdf_syntax::Stream::data` is a `pdf_syntax::SharedBytes`: an immutable range of
a reference-counted buffer that dereferences to `[u8]`. Where the document holds the file in memory
— as a host's `Vec` (`Arc<Vec<u8>>`) or an `Arc<[u8]>` — the parser is given that buffer
(`Parser::sharing`) and cuts each stream as a range of it rather than a copy; so does a `/Length`
applied after the parse (`Document::with_stated_length`). Decrypted data and a caller's own bytes
are taken as given, a `Vec` without a copy.

**Why.** §7.3.8.1 places a stream's data in the file, and §7.3.8.2's `/Length` counts "bytes of the
PDF file". A copy per stream is free on a valid file, whose streams are disjoint, and is a file's
length per stream on a hostile one: a table may place k objects at headers inside one payload that
no `endstream` ends, so each extent runs to the end of the file. Review 2490 counted 10 000 headers
in a megabyte at about 5 GB. The object cache keeps every object it parsed and has no budget, so
the copies were what it held; with views it holds the file once and k handles, and no budget is
needed for this shape.

**A file on disk** (ADR 0809) is read a window at a time, and a window is no buffer the document
keeps, so its streams are still copies. `FileBytes::charge_copied` counts them against the file's
length. That bound is reached by no valid file, because disjoint extents sum to less than the file.
Past it, the file is read whole once (`FileBytes::whole`, as a scan reads it), every later parse
reads from that copy, and every later stream is a view of it. What a hostile file can make a reader
on disk hold is about twice its length plus the copies under the bound. An intact file on disk
costs what ADR 0809 made it cost.

**The decoded-stream memo keys on the view.** `DecodedStreams` keyed an entry by the address and
length of its encoded `Arc`, holding the `Arc` so that the address stays an identity. It now holds
the `SharedBytes`, which pins the same buffer: two live views with one first byte and one length
are the same bytes of one immutable buffer, so the soundness argument is unchanged.
`NestedContent::identity` is the view's first byte. Two stream objects share it only where the file
places both at the same bytes, which makes them one stream's content.

**What a reader of an `Arc<[u8]>` pays.** `Document::decoded_stream_data` still answers an
`Arc<[u8]>`. A stream with filters decodes from the view, and that costs nothing new. A stream with
no filter is handed out as it is where its data is a whole shared slice. A view is copied once and
the copy kept in the decoded memo (`Document::unfiltered`). The first build copied it on every
decode, and the turn walk caught it: a Type 3 glyph procedure in a tiling, decoded once per glyph,
put `ContentStreamNoCycleType3insideType3.pdf`'s turn and step outside their bands. With the memo
both are back inside them. Changing `Decoded::data` to `SharedBytes` would remove the one copy as
well. That reaches about 365 call sites, so it is left for a change of its own.

**Measured.** `tools/state.sh launch`, before and after: 49 figures banded, 0 outside. The open's
instruction counts and live heap moved by at most 0.1%. The turn walk after the memo: 36 judged, 0
outside. The figures are in record 2545.
