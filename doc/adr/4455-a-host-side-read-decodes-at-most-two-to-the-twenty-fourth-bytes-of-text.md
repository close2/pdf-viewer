# 4455 — A host-side read decodes at most 2^24 bytes of text, and says where it stopped

Session 2524. Status: **accepted**. Context: the owner's `doc/questions/A1743` ("add a generous
work allowance (e.g. 2^20 objects entered and displayable decoded-text bytes) with typed cut
reporting to host-side reads outside the confined worker"), review 2498's R12, reviews 2496 (B05)
and 2497 (D06), ADRs 1809, 4393, 4394, 4396.

**The decision.** `pdf_model::displayed_text::DisplayedText` is one `pdf_syntax::Allowance` of the
bound `model/displayed-text-bytes`, figure `DISPLAYED_TEXT_BYTES` = 2^24, made once per read of
text a person is shown: one choice field's `/Opt`, one field's `/V`, one outline's titles, one
`/Threads` list's titles. Each text string is charged its *stored* length before it is decoded,
so a refused string costs nothing. The read stops at the refusal, keeps what it read, and records
one `Cut` on the document's channel (ADR 4393); `pdf_archive::repairs::CUTS` reads it as "not fully
read" (ADR 4397), and the closing gate in `repair_classes.rs` holds the mapping.

**Why a bound here and not ADR 1809's stop.** ADR 1809 gives time to the person, who stops a page
by killing the confined worker. These reads run in the window's own process — at open, on every
frame — where there is no worker to kill, and A1743 places them under an allowance while keeping
ADR 1809 unchanged for the worker and 2307-S01 (moving them into a worker) as the direction.

**Why 2^24.** It is the outline's own item bound (2^16) at a 256-byte title each, a title longer
than any line a panel shows; a list box or a thread list is smaller than an outline in every
document the corpus holds. It sits beside ADR 4396's 2^20 objects entered: the two together say
how much of the file a host-side read will look at, and how much text it will make of it. The
amplification it stops is a string shared by reference — `Document::get` shares its bytes and the
decoding does not — so 100 000 options naming one mebibyte asked for 100 GiB.

**And the list box's rows.** `list_box_options` joined every option before variable text cut the
value at `MAX_CODES` codes; it now joins at most four times that many characters, which is still
past the cut, so the truncation is still reported.

**Costs.** One subtraction a string. A real outline of 65 536 titles averaging more than 256 bytes
would lose its tail, said by name; none is known.
