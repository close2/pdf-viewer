# 4392 — A script's words and a document's text reach a terminal only through the hosts' one escape

Session 2514. Status: **accepted**. Context: review 2483 finding J04; review 2501 finding I03;
ADR 4040 (`untrusted::said`, one escape for every host); reviews 2385 W02/W03 and 2466 B03;
principle 3.

`console.println`'s line and a thrown value's text reach `Outcome::sentences`, then
`Event::Reported`, and `quorra` printed each with `println!("note: {note}")`. A thrown value was
also not cut to any length at the engine. The GTK window's `say` printed every sentence raw, and
set it raw on the status label. `quorra` printed a link's note, a launched file's name, a refused
drop, an open failure, and field names raw. Each of these carries text from outside the program,
such as a `/URI`, a `/T`, or a dropped file's name. So `console.println('\u001b]52;…')` or a
`/URI` holding an OSC sequence could write to the reader's terminal.

**Decision.** The hosts escape the text at the point where they print it, as ADR 4040 decided,
rather than in `pdf-script`. `pdf-script` depends on no host crate, and a compromised worker's
`Outcome` has to be escaped by the host in any case.

- `viewer_host::policy` escapes the URI inside `uri_note` and `handable_uri`, and the argument
  inside the handler's exit note, so every host receives an escaped link sentence.
- The GTK window's `say` escapes once, for the terminal and the status label, and every GTK
  sentence passes through it.
- `quorra` prints the named sites through `said`, which is `untrusted::said` at
  `SENTENCE_BYTES`. The Qt window already escaped.
- The engine cuts a thrown value's text to `MAX_LOG_CHARACTERS`, as it cuts a logged line.

**Left.** `quorra` has about three hundred `println!` sites. Only those the reviews named go
through `said`. A census of the rest for text from outside the program has not been made.
