# 6141 — Miri's first time read, and the free-record plant scaled under it

Session 2742. Status: **accepted**.
Context: ADR 6061 (three count-bound walks declined the interpreter, an estimate of about thirteen
minutes), ADR 0450 (each test declines by itself, never a `--skip`), ADR 0463 (a sampled plant under
`cfg!(miri)`), ADR 2024 (each ceiling about twice a healthy run).

## Context

ADR 6061 left `xref.rs`'s `a_stream_sections_free_records_keep_no_room_after_the_read` at its
100 000 records, 259 s of the job here, because `xref.rs` sits under two stamped teaching stages.

## What CI said

The first full run since ADR 6061 is run 48583838841 on 2940dbff5, job 149286640001: **passed in
15 min 17 s** (15:45:50 to 16:01:07), two minutes of build and 782 s from the first test to the
last, 155 passed and 20 ignored. The slowest, by the gap before each result:
`an_lzw_pump_and_the_whole_decode_agree` 312.1 s, the free-record plant 167.1 s,
`the_log_is_bounded_per_class` 161.5 s, `the_fixed_format_parse_agrees_with_the_standard_library`
38.9 s, `an_owner_entry_unwraps_to_the_padded_user_password` 23.4 s. ADR 6061's estimate of about
thirteen minutes was two short, and the plant is those two. The run on b997c0e80 before it was
cancelled by a push at fifteen minutes with only the plant unprinted, the same picture.

## Decision

**The plant is 1 000 records under Miri and 100 000 elsewhere** (`cfg!(miri)`, ADR 0463's form).
Its subject is a vector's capacity after the read, which is a memory question, so ADR 0450's rule
keeps it under the interpreter rather than declining it; the claim — no room kept for free
records — is the same at a thousand as at a hundred thousand. Here it runs in 2.9 s under Miri
(`cargo +nightly miri test -p pdf-syntax --lib -- xref::tests::a_stream_sections…`).

**Nothing else is taken out.** With the plant scaled the job is the two minutes of building and
about ten of testing, under half its ceiling, which is ADR 2024's healthy run. The two slowest tests
are a decoder's state machine and a bounded log, each a value walked through code whose memory
operations are the subject Miri is there for; taking them out would be raising the job's speed at
the cost of what it checks, and nothing asks for that while the job sits at half its ceiling.

## Consequences

The next full run on main after this merge is the measurement the estimate is owed; a round
reading it at over twenty minutes takes the next slowest by the same rule. The two stamped stages
over `xref.rs` were re-read and stamped (`how-a-page-lands-on-the-screen.md` Stage 1,
`how-a-form-field-is-filled.md` Stage 6); neither says anything about the test, and nothing in
them changed.
