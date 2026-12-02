# 4300 — A worker's thread asks the host only inside an exchange the host waits on

Session 2464. Status: **implemented**. Context: review 2466's B01 (high), record 2458's trap ("anything
the worker does that may ask the host must happen inside an exchange the host is waiting on"), ADR
4244 (the read ahead on a thread of the worker), ADR 0880 (the face port), ADR 4227. It cites no
clause and moves no ledger row.

## The defect

`pdf-view-worker` arms `pdf_font::provider` with `confined_transport::link::ask_the_host` before its
confinement. ADR 4244's read ahead runs `ReadAhead::read` on a thread of its own after the frame
that started it has been answered, while `quorra-confined` rests. A page it reads that names a face
it does not embed reaches `provider::offered` and so `ask_the_host`, which writes a request to a host
that reads nothing and then reads the socket beside the serving thread's own `Link`. The next frame's
bytes go to whichever thread is in `recvmsg`. Reproduced first: two pages, the second naming an
unembedded `/Verdana`; read ahead, rest 200 ms, turn — the worker died with "a frame whose kind or
length this build does not define" (`a_face_a_page_read_ahead_wants_is_asked_inside_an_exchange`).

## The decision: the question waits for the next exchange

`confined_transport::link` now knows whether the host waits on this process. The worker's serve loop
runs each frame's work inside `while_the_host_waits`, from the frame's reading to the write of its
answer. Every way a thread writes on the port (`ask_the_host`, `tell_the_host`, `send_to_the_host`,
`exchange_with_the_host`) takes the port through one gate. Between exchanges it waits. The exchange
closes only once every thread waiting at the gate has gone through, and no request is in flight, because a
request holds the port's lock for its own whole exchange. So the answer is written after every request
the host is to read before it.

Rejected:

- **A lock around the race.** The two readers would still read one socket while the host reads
  nothing, so the request would still get no answer.
- **Disarming the port on the read-ahead thread and answering *nothing***. The face would
  then be the compiled-in one, and the font loaded with it would be kept in the document's
  `FontCache`. The turn onto the page would then show that page in the wrong face. Withholding the answer
  stays correct only if every cache downstream refuses what was loaded without it. The gate gives
  the right answer a little later, so nothing downstream has to refuse anything.
- **Thread-local marks.** A page read in pieces runs on the pool's threads
  (`content::divide`), which a mark on the reading thread does not reach. The gate is the process's.

What it costs: a page read ahead that wants a face not yet asked waits until the next frame, where
the turn onto that page would ask the same question, and the answer is remembered (`provider`'s
`OFFERS`) for whichever asks second. A process that never calls `while_the_host_waits` (the
transform worker, `pdf-vfs`) is unchanged. Its threads all run inside an answer.
