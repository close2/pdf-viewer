# 3983 — The host escapes a media worker's sentence

Session 2353. Status: **accepted**. Context: review 2339 finding U07; RFC 0015 sections 4.4 and 4.7
(the worker is assumed compromised on the host's receiving side).

## The decision

`pdf_media_worker::wire::sentence` is the one place the host turns a worker's text into a
`String`: a refusal, a track reply's note, a run end's sentence. It cut the length and kept every
character, so a compromised worker could write an escape sequence to the reader's terminal through
`println!("note: …")`, or a control character into a status line. Now every character for which
`char::is_control` holds is written as its `escape_default` form (`\u{1b}`, `\r`), and the length
bound applies to the escaped text, cut at a whole character or a whole escape.

**At the receiving end rather than at each window**, because the receiving end is where the wire's
other checks already stand, and the windows that say these sentences are four.

## Cost

A sentence an honest worker sends is unchanged: it escapes what a file wrote before saying it.
