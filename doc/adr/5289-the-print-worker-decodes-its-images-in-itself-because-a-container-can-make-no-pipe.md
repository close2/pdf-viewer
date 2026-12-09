# 5289 — The print worker decodes its images in itself, because a container can make no pipe

Session 2635. Status: **accepted and built** (`quorra-print-worker`'s first statement,
`crates/print-windows/tests/confined_worker.rs`' `a_confined_job_draws_the_images_it_decodes`).
ADRs 0218, 5159, 5199, 5285.

## Context

ADR 5285 lets a process start the decoder's worker under Windows' layers. Asked of the notebook —
`quorra-print --confined --report json --dry-run` over pdf.js's `alphatrans.pdf`, which holds a
`DCTDecode` image — the job ended with status 0 and its report said:

> page 1: an image (I1: starting the sandbox worker failed: the worker was not created: CreatePipe
> failed: Zugriff verweigert (os error 5)) was not drawn

The print worker runs in an `AppContainer`, and a process there may not create a named pipe outside
its own namespace. `std::io::pipe` makes named pipes, and so does `std::process::Command`, the
start this round replaced — so a confined print has most likely drawn no image a worker decodes
(JBIG2, JPEG 2000, CCITT, `DCTDecode`) since the confined worker became the default (ADR 5199). No
test saw it: no fixture CI prints holds such an image, and the line is a finding, not a status.
`CreatePipe` was tried in their place and was refused the same way (`HRESULT 0x80070005`): it too
makes a named pipe under its own name.

Linux met this case first. The confined viewer's worker, the transform worker and the virtual
file system's server are each behind a filter that refuses a new process, and each decodes its
images in itself, under its own confinement (ADR 0218).

## Decision

1. **`quorra-print-worker` decodes in itself**: `pdf_sandbox::set_isolation(InProcess)` is its first
   statement, as it is `viewer_confined::confine`'s. A decode is then held to its deadline on a
   thread and to the print worker's own layers — the container, win32k's refusal, the token, and the
   job object, whose 5 GiB ceiling ADR 5078 sized against the confined viewer's, decodes included.
2. **A confined job's image is a test**: `a_confined_job_draws_the_images_it_decodes` prints one page
   holding a `DCTDecode` image — its frame written by the tree's own encoder, so no byte of the
   fixture comes from outside the tree — in the worker and in the process, and holds the report to
   naming no image undrawn and the two packages to each other byte for byte. CI's `print-windows`
   job runs it on Windows with the rest of the file.

## Consequences

- A decoder that crashes ends the print worker rather than one image, and the broker reports the
  worker's death; the job fails whole instead of printing without the image, which is the reader's
  better outcome of the two.
- `pdf-sandbox`'s Windows start asks nothing of a contained starter: one cannot start a worker, and
  the only one there is decodes in itself.
