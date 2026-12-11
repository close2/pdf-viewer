# 6430 — A content stream drawn only in part, written as its window's prefix, is the loss `damaged-data-as-decoded`

Session 2778. Status: **accepted** for the reading. The construction is built by ADR 6461, which
found step 3's premise false: the run rewrite reads a stream's whole decode, not its window, so it
never writes such a stream. Answers the question ADR 6405 left. Context: `crates/pdf-archive-convert/src/base_standard.rs` (`restated`,
`first_damage`, `drawn_in_part`, `settled`); ADR 0587 (the prefix that belongs to one route only),
ADR 3521 (section 5.1 over the log), ADR 3522 (damaged data written as decoded), ADR 2803 and ADR
2638 (the run rewrite), ADR 6357 (a pumped part logs its damage); ISO 32000-2 §7.4.1, §7.4.3 and
§7.8.2; ISO 19005-2 and ISO 19005-4 section 5.1.

## Context

Since ADR 6405, section 5.1's search finds a content stream whose whole decode refuses the data
while the window it is drawn through draws a prefix. Such a stream is refused by its own sentence,
`DRAWN_IN_PART`, unless a photograph takes it off its page. The question left was whether writing
that prefix as the stream's data restates what the reader showed, or loses something an operator
has to authorise.

## The reading

- §7.4.3: "Any other characters, and any character sequences that represent impossible
  combinations in the ASCII base-85 encoding, shall cause an error." The clause says nothing about
  the groups decoded before the error, and §7.4.1 says nothing of a filter's output once it has
  failed. So the prefix is this reader's recovery and not the standard's data. ADR 0587 keeps it for
  the window's population alone, because a prefix of §7.8.2's sequence of instructions is a
  shorter sequence of the same kind, and the reader drew it.
- Writing the prefix as the stream's data is therefore ADR 3522's construction applied to the
  window's bytes. It restates the drawing rather than repairing the data. The encoded bytes from the
  impossible group on do not cross, and another reader may recover more, fewer or other bytes from
  them. That is ADR 3522's loss, `damaged-data-as-decoded`, word for word.
- **So it is a loss, and not a new one.** The loss, its rewrite word, its report sentence, its
  `xmpMM:History` entry and its grants (`discard` under `as-shown` and `as-if-printed`, the `try`
  list under `state-every-loss`) apply unchanged. No question for the owner is needed.

## The construction, for the round that builds it

1. `drawn_in_part` returns the prefix it pumped and the pump's `Damage`, as `Found::Drawn(prefix,
   damage)`, bounded by `max_stream_len` as now.
2. `restated` writes the prefix as one `FlateDecode` stream. This needs a sibling of
   `rewrite::reencoded_through_flate` that takes the bytes, because the whole decode refuses
   them; a content stream has no image codec, so every `/Filter` and `/DecodeParms` entry goes.
   It records a `DamagedDataRestated` naming the stage that refused, from the walk in
   `first_damage`, and the damage. `DRAWN_IN_PART` is then left only for a stream whose prefix
   cannot be taken.
3. The run rewrite (`as_drawn`, ADRs 2638 and 2803) reads a page through `stream_source`, the same
   window. Where it writes the same page's content streams again, it has to start from the same
   prefix, and the stream has to be written once. `settled` decides between `answered.at` and
   `drawn.at` for the id, and the precedence in `rewrite/streams.rs` is read so that neither writes
   over the other.
4. Test first: `damaged_data_as_decoded::a_content_stream_only_its_window_decodes_is_refused_by_its_own_sentence`
   becomes two tests. With nothing authorised, the conversion is refused naming
   `damaged-data-as-decoded`. With `discard`, the stream is written as the prefix under
   `FlateDecode`, held conforming, and checked by veraPDF at 2b and 4. The photographed test stands.

## Why it is not built here

The round built ADR 6429 first. Step 3 needs `as_drawn`'s writer read, a path over three hundred
lines, and it did not fit the round's calls.
