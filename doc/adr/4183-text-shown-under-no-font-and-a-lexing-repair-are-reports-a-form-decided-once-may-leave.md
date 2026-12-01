# 4183 — Text shown under no font, and a repair lexing needed, are reports a form decided once may leave

Session 2437. Status: **accepted and built**. Extends ADRs 4075 and 4103; narrows what ADR 4077 leaves
to the person. Code: `pdf-model`'s `content/markless.rs` (`TextScan`, `sets_no_font`,
`shows_operands`, `Said`, `Interpreter::form_reading`), with `content/xobject.rs`. Tests:
`tests/hostile_budgets.rs` (`a_fan_out_whose_middle_form_shows_text_under_no_font_is_decided_once_per_form`,
`a_fan_out_whose_middle_form_runs_on_into_a_fontless_text_object_is_decided_once_per_form`, and the
control `a_form_whose_text_may_draw_is_read_at_every_invocation`).

## Context

Round 2433's ten-minute `page` fuzz run left the slow unit `a6689d88` (26 KB, 10.4 s in the release
fuzz binary). It is three files run together, and its first page dictionary names a pattern, but
recovery resolves each object number to its last definition: the page draws `/F Do /G Do`, `/G` is a
Flate stream with no `/Subtype` (not a form), and `/F` is a fan-out of `/F Do /F Do` forms
seventeen levels deep, then one form, then twelve more levels ending at an object that does not
parse. The one form between is the second copy's `/F Do` running on, without its `endstream`,
into the third copy's header, objects and page content: `%PDF-1.7`, `1 0 obj << … 2 0 R >> endobj`
and `BT /T3 24 Tf (AAAA) Tj ET`. `perf` showed the interpreter, the content lexer, graphics state
clones and `add_clip`: that form was read at every one of its 2^17 invocations, each reading its
304 bytes, while the twelve levels under it were decided once (ADR 4103). The work is exponential
in the number of doubling levels above a form the scan cannot decide.

The scan answered no for that form for two reasons, each its own: it does not admit text, and it
does not admit a stream whose lexing needed a repair (the reference inside the dictionary, which
§7.8.2 does not allow in a content stream).

## Decision

**A show under a font the form's own `Tf` set to none marks nothing, in any state.** §9.3.1's Table
103 has a show draw with the font `Tf` set. A `Tf` whose name reaches no entry of the resources'
`/Font` and is none of §9.6.2.2's fourteen sets no font, and the interpreter then draws nothing for
the show and reads none of its string (ADR 1521). So the scan admits §9.4.1's `BT` and `ET`, Table
103's state operators, Table 106's positioning, a `Tf` that sets no font, and Table 107's shows with
their own operands while no font is in force. The font is tracked through `q` and `Q`. A show under
the invoker's font is not admitted, because the form's bytes do not decide that font. A `/Font`
entry present that resolves to something other than a font dictionary is not admitted either,
because a host may draw it in a substitute face (ADR 2612).

The show leaves two reports. The first is the font name reaching no font, a note, which is a set.
The second is `Unsupported::Text`'s count of shows, which counts invocations. The form is read once
a page (ADR 4103), and what that reading counted is held beside its notes (`Said`). Every invocation
left unread adds it, so the page counts every show §8.10.1's reading at every `Do` would have. The
first test asserts exactly 2^30 for a show at level thirty. A `Do` in hidden optional content returns
before a form is reached, so visibility is not part of the key.

**A repair lexing needed is a report the file earns at every invocation.** `run` logs each class at
the stream's own site, which is in the read-once key (`named`), and the log holds it once. So where
only whether a form marks is asked, such a stream is admitted with a report. Where only marks are
asked (ADR 4076) it is still read.

## What is left

ADR 4077's remainder, narrowed. That is a leaf with a painting operator that paints nothing, text
under the invoker's font, and every operator the scan does not admit. Those remain the person's to
cancel.

## Cost

Per form scanned, one `/Font` lookup per `Tf`, and per text operator a match. A page whose forms
state no text pays nothing new. Per unread invocation, one add.
