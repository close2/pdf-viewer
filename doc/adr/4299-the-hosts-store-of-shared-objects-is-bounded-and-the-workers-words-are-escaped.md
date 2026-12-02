# 4299 — The host's store of shared objects is bounded per fingerprint, and every event line is escaped

Session 2464. Status: **implemented**. Context: review 2466's B04 and B03 (medium), ADR 4289 (the
store), review 2385's W02 and ADR 4040 (a worker's words reach a terminal escaped). It cites no clause
and moves no ledger row.

## B04: one fingerprint holds at most eight entries

ADR 4289's `display_list::Shared` finds a decoded outline, image samples or shading kind by a
fingerprint. The fingerprint is the length plus, past 4 KiB, only the first and last 2 KiB. Then
every candidate in the bucket is compared byte for byte. The worker chooses the bytes. So `K` images
of one length that agree at both ends share one bucket, and each image of the next list is compared
with every image of the held one, nearly to its end. That costs `K × K × L` bytes on the host per
turn, with no budget over it. Failing first:
`colliding_samples_hold_a_bounded_number_of_entries_under_one_fingerprint`, which measured 128 entries
under one fingerprint.

`Pool::keep` now holds at most `MOST_UNDER_ONE_FINGERPRINT` (8) entries per fingerprint, and the
oldest gives way. Finding an object therefore costs at most eight comparisons, so a decode compares
at most eight times the bytes it carries. Honest pages seldom share a fingerprint. Same-size scans
with blank margins are the case that does, and eight covers the page on hand and several turns on
either side. What gives way is decoded afresh, as an object nothing holds already is. The fixed keys of
`DefaultHasher` under short objects are left as they are: the same bound caps what a precomputed
collision buys.

Rejected: hashing whole objects. ADR 4289 measured that a scanned page's 37 MB would cost tens of
milliseconds per turn. It also bounds nothing, because a bucket a worker fills by a hash collision is
the same bucket.

## B03: every line `quorra-confined`'s event arms print goes through one escape

`FreshCopyOffered`'s refusal, the notes of `Refused`, `Warned` and `Reported`, a supply note's
reason, an embedded file's name and a script's console line all reached the terminal raw.
A compromised worker writes them whole, and an honest one may pass on a note the document wrote. The
arms in `events.rs` now print only through `say!`, which passes the line through
`viewer_host::untrusted::said` at `SENTENCE_BYTES`. That is every line, not only the ones
known to carry a worker's string, so an arm added later cannot be the one that was missed. The
window's own words hold no escaped character and pass through unchanged. The test
`the_workers_words_reach_the_terminal_escaped` checks a hostile line's escape and bound, and that
`events.rs` holds exactly one `eprintln!`, the macro's.

Rejected: escaping at the decoder. Some of these strings are also keys, such as a file's name that a host
looks up, and the GTK and Qt windows show them in widgets rather than on a terminal.
