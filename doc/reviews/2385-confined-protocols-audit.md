# 2385 — The confined process protocols audited

A read-only audit of main at `795f3ddc6`. It built nothing and ran no gate. I worked in the worktree
`pdf-viewer-audit5`.

The question is whether the boundary between each confined worker and its host holds as a
protocol when the worker is hostile: one encoder and one decoder per message, lengths bounded
before allocation on the host side, unknown tags refused, a stale worker binary refused, answers
matched to questions, descriptors, death, text, and host decisions taken on a worker's word. The
evidence is the code. Each finding names the failing test a fix round writes first.

The findings are in `doc/reviews/2385-confined-protocols-audit/findings.json`, ids `2385-W01` to
`2385-W11`: **11 findings: 1 high, 5 medium and 5 low.**

## The findings

| id | severity | one line |
|---|---|---|
| W01 | high | `quorra-confined` writes any `Event::Saved` the worker sends to `<name>.edited.pdf`, with no save pending and no check that the bytes extend the document. `pdf-vfs` already refuses a non-prefix update (`check_appended`); this window's tests assert the opposite. |
| W02 | medium | Worker-chosen text reaches the host's terminal and title unescaped: the worker's standard error echoed raw, `viewer-confined`'s refusal sentence (also unbounded, also in the title), `pdf-transform`'s `OUT`/`ERR`, and `pdf-sandbox`'s error detail and `stopped_by`. |
| W03 | medium | A script's `app.alert`/`app.response` text is printed by `quorra` with `println!`, unescaped and bounded only by the frame. A document writes to the reader's terminal through an honest worker too. |
| W04 | medium | `pdf-vfs` lists the worker's image file names as directory entries and cache keys after a UTF-8 check alone: `..`, `/`, NUL, control characters. Attachments are sanitised on the host and images are not. |
| W05 | medium | `PDFVFS01`, `PDFMDW01` and `QTRANSF1` did not move through wire changes (8, 9 and 1 commits). Only `pdf-sandbox` sends a build stamp. Hosts find workers beside or above the executable, so a stale worker is found. |
| W06 | medium | The transform broker opens a staged file per admitted `SINK_OPEN` with no count: descriptor exhaustion in the unconfined broker, and one name opened twice is renamed twice, the last silently winning. |
| W07 | low | The media `sentence()` escape covers `Cc` only, so bidirectional formatting characters pass. |
| W08 | low | Trailing bytes accepted by `pdf-vfs`'s answer and refusal decoders and most of `pdf-transform`'s; `pdf-sandbox` maps any colour tag past 3 to `Unknown`. |
| W09 | low | `viewer-confined` decodes an answer without its question; `quorra-confined` ignores a reply of the wrong variant (`Ok(_) => {}`). |
| W10 | low | Worker counters adopted unchecked: the script worker's `steps` (the XFA step budget is never spent by a worker that reports 0), the media PCM rate. |
| W11 | low | Two doc comments in `confined_transport::host` are spliced onto the wrong item (`stream`, `died`). |

**What a compromised worker can make the host do today.** W01 writes a file of the worker's
composition beside the reader's document, unasked. W02 and W03 write escape sequences to the
reader's terminal (clipboard, title, screen). W03 needs no compromise: a document's script does
it at any script level above `off`. W04 puts names in a mounted directory that no generator
produced. W06 exhausts the broker's descriptors.

## The brief's list, item by item

- **One encoder and one decoder, round-trip tested.** `viewer-confined`, `pdf-vfs`, `pdf-sandbox`
  and `pdf-script-worker`'s `form_wire` have round trips and cut or flip tests. The media wire
  has round trips for about half its frames (layout, movie, box, found, video track, picture and
  run end have none in `wire.rs`). `pdf-transform`'s broker loop has none for the sink, read,
  document and password frames. These are listed rather than filed. Review 2307-S12 and 2366-Z06
  already hold the missing fuzz targets, which are the stronger form of the same test.
- **Lengths bounded before allocation.** Held everywhere I read or the census read. The
  transport grows a payload as it arrives (ADR 3931). `viewer-confined`'s `Reader::list` reserves
  at most 256. The media and script counts are checked against constants and the bytes that
  remain. `pdf-sandbox` checks `payload_len` against `bounds.response` before `vec!`. The one
  unbounded size is a string, which is W02 and W03.
- **Unknown tags.** Refused at every frame kind and every message discriminant read, except
  W08's colour tag.
- **A stale worker binary.** W05.
- **Ordering and matching.** Every protocol is strictly one question and one answer, or a
  worker-led conversation (`pdf-transform`), or a credited stream with sequence numbers
  (`confined_transport::stream`, which ends a worker for any broken contract). No answer carries
  an id. A worker can answer ahead or answer wrong, but it gains no power over a worker that
  answers wrong when asked. An answer after cancellation cannot arrive, because cancellation kills
  the process. The one desynchronising error, a header past `MAX_MESSAGE`
  (`TransportError::UnrecognisedFrame`), is followed in every host by dropping the worker:
  `quorra-confined` stops, `pdf-vfs` clears `alive`, `pdf-sandbox` kills on any error, and the
  media and script clients drop their host. Held. W09 is the unnamed mismatch.
- **Descriptors.** Only host to worker: the document beside an open command, and the ring once
  per worker. The worker's output is a pipe, so no descriptor can reach the host. Held.
- **Death and restart.** No host treats a missing answer as success. `Resuming` restarts only on
  `WorkerDied`, and everything else stops the window and drops the worker. The media run end
  refuses an empty closing as `Distrusted`. Held.
- **Strings.** Strict UTF-8 in `viewer-confined`, `pdf-vfs`, `pdf-transform` and the script wire.
  The escape is W02, W03 and W07.
- **Host decisions on a worker's word.** W01, W04, W06 and W10. Held, with the evidence: the
  link, remote-document, submission and media hand-off levels are decided in `quorra-confined`
  (`viewer_host::link`, `remote`, `handing`), not in the worker. `pdf-vfs`'s written update is
  prefix-checked. A list target is bounded by `MAX_PIXELS` unless the host said `Oversize`. A
  ring item names its own slot and is checked against it. The greeting's confinement is the
  worker's report, but it is sent before the worker has read a byte of the document.

## Not read

`pdf-vfs`'s `serve.rs` and `pdf-sandbox`'s request reader (both worker-side, decoding the host);
`pdf-vfs`'s `commit.rs` and `consent.rs`; `pdf-script`'s edit reader (`wire.rs` from line 1252)
and how the host applies a script's edits; the media presentation's timing arithmetic over the
worker's composition offsets and edit list; `quorra-sound`'s helper protocol; the Windows hosts.

## Fix groups, in order

1. **host-checks-worker-claims** — W01, then W04, W06 and W10. W01 first: it is the one
   that writes to the reader's disk.
2. **worker-text-escaped** — W02, W03 and W07: one host-side function with one character set,
   used by the transport's last words, every refusal sentence and the script dialogs.
3. **greeting-build-stamp** — W05: move `pdf-sandbox`'s build stamp into
   `confined_transport::greeting`, so that every worker is refused by build.
4. **codec-strictness** — W08 and W09.
5. **teaching** — W11.

Two Sonnet subagents took the decoder census (media and script; `pdf-vfs`, `pdf-transform` and
`pdf-sandbox`), and one took the magic census over `git log`. Their load-bearing claims were
confirmed by hand before filing. Findings already held elsewhere and not re-filed: 2307-S02,
S03, S12, S14; 2317-C02, C03; 2366-Z06; 2339-U07; 2315-E12; 2342-H05 (the overwrite without a
question, of which W01 is the unsolicited and unchecked part).
