# 2778 — A packet header's `begin` respelled, and a stream drawn only in part read as a loss

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2778` (`main` after 2775).
ADRs 6429 and 6430; 6431 to 6436 unused; Q2279 unused.

**The header's `begin` (ADR 6429).** pdfCabinetOfHorrors `balloon_a1b_jp2k.pdf`'s catalog packet has a NUL as
its header's `begin` value. That is its one byte XML 1.0 section 2.2 admits nowhere, and the fresh packet of
`metadata/xmp-packets-well-formed` would have lost every property the producer recorded. The header is a
processing instruction (XML 1.0 section 2.6, ISO 16684-1 section 7.2) and lies outside the data model. U+FEFF,
which §14.3.2's EXAMPLE writes, is true of the UTF-8 bytes. So the answer is `Mechanical`,
`packet-header-begin-respelled`. `producers_packet` respells the value before any parse.
`prepare_fresh_packets` passes a packet over where the respelled bytes break none of the three packet rules,
for every packet the rows failed at or for none. A fourth framing edit writes it, and `answer_of` and
`decided_by_the_file` take it ahead of the fresh packet and of any configured answer. Fixture
`packet_header_begin` failed first (`Unauthorised`, the fresh packet) and now passes. A control keeps the fresh
packet where the respelling leaves a packet malformed.

**Moved.** `balloon_a1b_jp2k.pdf`, refused at 2b and 4 on `main`, is written at both with nothing authorised.
This tree holds both outputs conforming, and veraPDF finds them compliant at 2b (144 rules, none failed) and at
4 (109, none failed). The written packet holds every element its producer's held.

**The window's prefix (ADR 6430).** §7.4.3 makes an impossible group an error and says nothing of the groups
before it, and §7.4.1 says nothing of a filter's output once it fails. So the prefix the window draws is this
reader's recovery (ADR 0587). Writing it as the stream's data is ADR 3522's construction on the window's bytes,
at ADR 3522's loss `damaged-data-as-decoded`, unchanged. It is a loss, but not a new one, so no question is
needed. It is not built: the run rewrite has to start from the same prefix and write the stream once, and that
needs `as_drawn`'s writer read. ADR 6430 sets out the four steps.

**Ledger:** no row changed. **The walk:** Stages 1 to 5 and the whole walk rest on files changed here; each was read
whole, nothing was false, and all six are stamped. **Trap 10's shape:** `quorra-transform archive` converts in
`quorra-transform-worker`, which `--bin quorra-transform` does not rebuild; a first probe read `main`'s worker.

**Gates.** `final.sh` over `-p pdf-archive-convert` with `fuzz` (a public enum gained a variant), `gates_bins` and
`archive_corpus`, stamps equal: fmt 0, clippy 0, bins 0, windows 0, nextest 0 (1176 of 1176, 24 skipped), doc 0,
conf 100 (538 of 539: this record's Gates paragraph, unwritten until the run ended, passes since), fuzz 0,
gates_bins 0, archive_corpus 0 (8 of 8); audit difference 0 and 0.

**Left, in order.** (1) ADR 6430's four steps: the window's prefix written under `damaged-data-as-decoded`, with
the run rewrite's precedence. (2) Whether an empty `/ToUnicode` destination maps a code (the font reader's lane).
(3) Q2257's answer. (4) ISO 16684-1 section 7.3's text, which would reopen the eight packets no mark leads.
