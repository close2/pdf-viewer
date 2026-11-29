# 4040 — One escape for every worker's words, and for a script's

Session 2400. Status: **accepted**. Context: review 2385 findings W02, W03 and W07; review 2339-U07
and ADR 3983 (the media worker's `sentence`, the one escape there was).

A worker's standard error was echoed to the host's terminal raw and kept as `WorkerDied`'s detail;
`viewer-confined`'s refusal, `pdf-transform`'s `OUT` and `ERR`, `pdf-sandbox`'s `Undecodable` and
`stopped_by`, and a script's `app.alert` and `app.response` lines reached the terminal or a window
title with no escape, so a document could write OSC 52 (the clipboard) or OSC 0 (the title) to the
reader's terminal. The media escape covered general category `Cc` and let bidirectional overrides
through.

`pdf_sandbox::untrusted` is now the one escape, re-exported as `confined_transport::untrusted` and
`viewer_host::untrusted`. Its set is general category `Cc` and Unicode's `Bidi_Control` property
(U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069); each is written as its Rust escape.
`sentence`/`said` cut at a stated bound (`SENTENCE_BYTES`, 4 096) and end a cut sentence with `…`;
`lines` keeps line feeds and tabs, for a log and a verb's output. It lives in `pdf-sandbox` because
that crate's own host reads a worker's sentence and every other host depends on it.

Used by: the supervision's echo and last words, `viewer-confined`'s `refusal`, `quorra-confined`'s
`stop`, the transform broker's `OUT`/`ERR`, `pdf-sandbox`'s two sentences, the media `sentence`,
and `viewer_host::script_asks`' `put`, `title` and `answered` (every host's script lines). A
dialogue's body (`script_asks::text`) is drawn by a widget, not a terminal, and is only cut at
16 KiB.
