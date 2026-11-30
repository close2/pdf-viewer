# 4104 — A report that counts readings stays the reading's, and a bounded decode stays bounded

Session 2417. Status: **accepted**. Companion to ADR 4103; ADR 4077 gives the remainder to the
person's cancel (ADR 1809). Tests: `pdf-model`'s `tests/hostile_budgets.rs`
(`a_fan_out_whose_leaf_shows_text_in_no_font_counts_every_reading`).

## Which reports depend on the invocation

ADR 4103 decides once only what every invocation would say identically. These would not, and a
form whose reading leaves them is read at every `Do`:

- **A nesting past `MAX_FORM_DEPTH`.** Whether it is reached depends on where the form is invoked.
  `Answer::Yes` carries the depth below a form, and a form invoked where a reading would reach the
  bound is read, as under ADR 4075.
- **`Text`'s count of operations shown with no font.** It counts every text-showing operation the
  page met, so a second reading changes the report. Text is a reader's in any case and never
  decided away (ADR 4075). The fuzz target's slow unit `4ebcaa2b` is such a fan-out: 2^17 readings
  of a leaf showing text with no `Tf`, 6.7 s in a debug build, under libFuzzer's 60 s timeout.
- **A marked-content sequence's record that a refusal happened inside it.** It belongs to the
  sequence and not to the form; ADR 4103 raises it again at every `Do` left unread.
- **Any report whose words name the label the form was invoked by**, such as a damaged stream's
  `DamagedContentStream`, which names the `Do`'s operand. Two names for one stream would say two
  sentences. A stream that is damaged, cut by a bound or lexed with a repair stays undecided, as
  under ADR 4075.

Not built, though the argument would carry it: a `Do` of a stream that is neither an image nor a
form (`Do on /X`). No fixture asked for it, and a form not decided costs time only.

## The other slow units

Three of round 2410's five slow units (`6a4f53b8`, `92025b01`, `b53d1390`) are mutants of
`form_bomb.pdf`: a transparency group form whose content inflates to 41.9 MB, invoked twice. Each is
read twice because §11.6.6 composites a group whatever it holds, and each reading is bounded by
`max_stream_len`. In a debug build they take 1.8 s to 5.6 s, against 1.0 s for the seed. That is
linear work under a bound, and nothing is repeated past it, so it is left as it stands.
