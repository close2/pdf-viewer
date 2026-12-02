# 4304 — A raster goes back in a sealed region

Session 2465. Status: **accepted**. Context: the owner's `doc/questions/A1609` (construction 2 of
`doc/questions/Q1609`); ADR 3514 (a descriptor passed beside a frame); ADR 3515 (the shared mapping's
`unsafe` in `inherited-descriptors`); ADR 1945 (that crate is the confined helpers' one place for
`unsafe`); ADR 0888 (`OwnedFd`'s `F_GETFD`).

## Context

An 80-megabyte raster used to cross the worker's pipe. The worker framed it, the kernel copied it
twice, and the parent copied it out of the payload once more.

## Decision

1. **The parent makes one region a request**: a `memfd` (`MFD_ALLOW_SEALING`), sized to the most the
   answer can hold, and sealed against shrinking and growing before the worker sees it. For a
   `DCTDecode` frame that size is its header's grid (and its `DNL`) at four bytes a pixel, or one for
   a luminance plane, capped at the response bound. `crate::region` holds it.
2. **It travels beside the request.** On Linux the worker's standard input is one end of a socket
   pair, and the descriptor goes with the request's first bytes (`SCM_RIGHTS`). The request header
   gains eight bytes that state the region's length, because the worker's filter admits no `fstat`.
   The wire's magic is `PDFSBX06`. The worker reads with `recvmsg`, which its filter admits on
   descriptor 0 alone. Other platforms keep the pipe and send no region.
3. **The worker writes the bulk and gives the region back before it answers.** It maps the region,
   copies the answer's bulk in, a mebibyte a task across its pool, and unmaps it. It then closes the
   descriptor through `inherited_descriptors::give_back`, which skips `OwnedFd`'s `F_GETFD` question.
   Its answer carries the status bit `IN_REGION` and, where the bulk would have been, the bulk's
   length. A bulk that does not fit goes in the frame as before.
4. **The parent reads only what nothing can write.** It adds `F_SEAL_WRITE`, which the kernel refuses
   while any writable mapping of the object is alive, so a worker that kept one is refused. It reads
   the seals and the size back and checks the stated length against the region it made. Only then
   does it map the object read-only and copy the bulk out, once.
5. **Every kind of answer can use it.** Every answer has one bulk: a raster's samples, a bilevel
   image's rows, an encode's JPEG. The parser takes that bulk from the frame or from the region and
   holds both to the same arithmetic. Which requests get a region is `Connection::region_for`'s
   choice alone. Today only `DCTDecode` does. JBIG2 and JPEG 2000 move when a measurement asks.

## Consequences

- `region.rs`'s three tests hold a region that carries what was written, a region still mapped for
  writing refused, and a length past the region refused before any read. `protocol.rs` holds an
  answer through the region equal to the same answer through the frame, a bulk past its region
  framed, and an answer in both places refused. None of them compiled before this change.
- The decoder's filter is wider by `recvmsg` on standard input. It already admitted `mmap` for every
  argument and `close`.
- `inherited-descriptors` gains one `unsafe` block, the `close` of a descriptor taken by value.
