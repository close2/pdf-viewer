# 2389 — Sound and the audio worker audited

A read-only round on main at `14e5d9775`. I worked in the worktree `pdf-viewer-audit5`. Nothing was
built, run or fixed. The round read ISO 32000-2 §13.3 (Table 305), §12.6.4.9 (Table 212) and
Table 291's `/V`, `/RC` and `/D` in `doc/md/`, and compared them with three things: the sample
decoder in `pdf-media-worker`, the RIFF WAVE writer used for the hand-off, and the player's
conversion, levelling and passes in `viewer-host`. It also read the sound helper `quorra-sound`
(wire, client, serve loop and binary) and checked it against ADRs 3297, 3317, 3341, 3343, 3457 and
A946. The findings are in [`2389-sound-audit/findings.json`](2389-sound-audit/findings.json), in
review 2038's schema: **7 findings, none high, 3 medium, 4 low**. No owner question was needed.

Every prior finding that names sound, audio, AAC, PCM, µ-law or the helper was listed and set
aside. Those include 2278-B03 (XFDF A-law written with no `/E`) and 2307-S12. They also include
2309-P07 and P08, 2315-E12, 2339-U01 to U08 (U02 covers ADPCM and MP3 being judged viable and then
refused), 2342-H03, 2364-D04, D05 and D12, 2365-B04, and 2385-W05 and W10.

## The findings, in order of what they cost a reader

- **S01 (medium).** A sound longer than about 175 s on a 48 kHz stereo device is refused before
  any of it plays, and on an eight-channel device the limit is about 44 s. The bound is
  `MAX_PLAYED_SAMPLES` (2^24), counted after conversion to the device's rate and channels and over
  the whole clip, before Table 289's section shortens it. Its comment says "six minutes"; the
  arithmetic says under three. Song-length WAVE and AAC clips, which A946 opened, are the ordinary
  case.
- **S02 (medium).** A helper that exits after it has opened the device is never replaced. Every
  later sound in that window is refused until the window restarts, although ADR 3317 says "the
  next sound tries again".
- **S03 (medium).** A device that fails mid-pass, or a helper that dies mid-pass, never ends the
  sound for the window. The failure is one line on the helper's standard error. The pass's report
  is never told `Ended`, so the title still says the sound is playing, a `/Synchronous` sound holds
  the reader until Escape, and a clip's pictures freeze on the sound's clock.
- **S04 (low, security).** The helper runs unconfined, and nothing limits it to the sound device.
  The written justification is "nothing a document wrote crosses it". That overstates the case: the
  sample values are the document's own, though its bytes are not.
- **S05 (low).** Table 212's `/Mix` true is said aloud and not honoured. ADR 3341 left it "for a
  later round", and no todo carries it.
- **S06 (low).** The 12.6.4.9 and 13.3 ledger notes still open with "the playing is excluded",
  a claim A946 retired.
- **S07 (low).** An AAC unit refused before the first decoded unit gets no silence in its place.
  The priming trim then cuts real sound, and the clip, with its pictures, starts 1,024 frames early.

## What holds

- **Table 305's encodings decode as the clause says.** Every code is read most significant bit
  first across byte boundaries, and stereo is interleaved left first. `Raw` is offset binary about
  the middle of 0 to 2^B − 1, and `Signed` is two's complement placed in the top bits. The worker's
  µ-law decoder is ((2q + 33) << s) − 33 on the inverted code, and its A-law decoder XORs with
  0x55 and then takes 2q + 1 or (2q + 33) << (s − 1). Both were checked against the reference G.711
  expansions, and both put bit 1 = 1 as the positive polarity. `ALaw` is read although `doc/md/`
  drops its row, and the code says why. `/CO` refuses with a sentence. µ-law or A-law codes of any
  width but eight are refused rather than misread.
- **The hand-off WAVE.** A packed sample is placed in the top of its container. The sign is flipped
  exactly where WAVE's signedness rule and Table 305's encoding differ, which covers 8-bit Signed
  and wider Raw. Companded codes are written unchanged under tags 6 and 7, with a `fact` chunk.
- **Runs are cut on whole frames** at lcm(frame bits, 8) / 8 bytes, so no run splits a packed
  sample.
- **Conversion is a stated choice** (ADRs 3301 and 3405): a box filter down, a straight line up,
  rational positions with no drift, and channels averaged modulo the device's count or mixed by
  speaker with BS.775 weights.
- **Play parameters.** `/V` is a fraction of the recorded level, held to full scale, and zero is
  silence. `/RC` takes fractional counts and treats zero as forever. Table 292's durations cut or
  freeze. `/Volume`'s negative half is silence, and that is said as a choice. `/Repeat`'s presence
  sets `/Synchronous` aside.
- **The level.** `MediaFiles` defaults to `ask`, and a sound played here goes through the same
  four answers as a hand-off.
- **Bounds before allocation.** The worker answers at most 2^24 source samples. The helper's wire
  refuses a `SAMPLES` count past 2^24 before it reads. AAC output is checked for 1 to 128 channels,
  at most 2,048 frames a unit, and no change of format after the first unit.

## Read, and not read

Read by range: `pdf-media-worker`'s `sound.rs` (whole), `aac.rs` (`decode`, `top_aligned`),
`wave.rs` (`read_format`, `extensible`), and the head of `client.rs` `samples_streamed`. From
`pdf-model`, `media/wave.rs` (`SampleFormat::read`, `wave`, `sample`) and `media/playing.rs`
(`of_sound_action`, Table 291's entries). From `viewer-host`, `sound.rs` (`streamed`, `fed`,
`first_run`, `handed`, `refused`, `silence_saying`, `described`, `worker_format`), `sound/convert.rs`
(head, `Converter::push` and `write`, `arranged`), `sound/passes.rs` (whole) and `sound/helper.rs`
(whole), plus `policy/media.rs`'s `MediaFiles`. All of `quorra-sound`'s `lib.rs`, `helper.rs` and
`client.rs` (spawn, play, pause, `read_replies`) were read, as were the binary to the end of
`stream` and `wire.rs`'s bounds.

Not read: `aac.rs`' `Session::new` beyond its signature; `rusty_aac` itself (how implicit SBR sets
the first unit's rate); `mp4.rs`'s audio sample entry; `sound/clock.rs`, `reversed.rs`,
`painting.rs` and `window.rs`; `held.rs`'s reader; the GTK and Qt players' wiring; ADR 3408's
Windows and macOS paths; and `fuzz/fuzz_targets/media_sound.rs`.

## Fix groups, in order

1. **sound-length**: S01. Count the bound over what the helper holds, after the section cut. Then
   decide between a longer bound and a bounded ring that re-decodes for each repeat, and correct
   the comment's arithmetic.
2. **sound-helper-life**: S02 and S03. Add a wire reply for a device failure. Make the end of the
   pipe end the waiting pass. Drop a dead sink so that the next sound opens a new helper.
3. **sound-aac-timeline**: S07. Make a refused unit silence from the configuration's own format.
4. **sound-mix**: S05. Mix `/Mix` true over the sound that is playing.
5. **sound-helper-confinement**: S04. Confine the helper to the device and the sound server, or
   restate the justification as what actually crosses.
6. **sound-ledger-sweep**: S06.
