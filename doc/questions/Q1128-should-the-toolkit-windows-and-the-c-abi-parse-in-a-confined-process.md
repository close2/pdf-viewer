# Q1128 — Should the toolkit windows and the C ABI parse the document in a confined process, as `quorra-confined` does?

Asked by round 2307 (security audit, finding `2307-S01` in `doc/reviews/2307-security-audit/`).
This blocks nothing. Until it is answered, the windows keep their present split and the finding
stays open.

## The situation

`CLAUDE.md` principle 3 says the "renderer runs unprivileged under seccomp-BPF + Landlock, with no
filesystem and no network access". Today one window keeps that sentence for the whole document:
`quorra-confined`. It holds no `Viewer`, no document bytes and no parser. Its worker confines
itself before it reads a byte.

The other hosts hold a `Viewer` over the file's bytes in the unconfined process: `quorra`
(`crates/viewer-ui/src/bin/quorra.rs:200-209`), `quorra-qt`, `quorra-gtk` and the C ABI's sessions
(`viewer-ffi`). `doc/state-of-play.md` says "The three established windows stay in process".
Parsing, decryption, every Flate stream (zlib-rs, Q1129) and every DCT stream (zune-jpeg) therefore
run with the user's own rights. Only JBIG2, JPX and CCITT go to `pdf-sandbox`'s confined decoder.

ADR 0597 measured the tier change and left it as "a cost to weigh, not a decision this round
makes". Its reason was that "neither way out of that — shipping display lists instead of pixels, or
putting `wgpu` inside the confinement — has been argued". Both have since been argued and built for
`quorra-confined`:

- ADR 0607 sends display lists across the boundary.
- ADR 0725 draws them on the host's device.
- ADR 1944 draws pages past the pixel bound from those lists.

So the recorded reason no longer stands. The question is whether the cost does.

## Why this needs the owner

It is a trade between principle 3 and principle 2. ADR 0597 measured about 1.1 ms of spawn and
confinement plus 1.8 ms of document crossing on a 173 kB file, and 40–53 ms of crossing on the
19.2 MB specification. Principle 2 puts page one on the device and time-to-first-page under a gate.
A round may not trade one principle against the other on its own account. The toolkit windows and
the C ABI's embedders are also products whose shape the owner chose.

## Options, and the measurement each needs

1. **Every window and the C ABI become hosts on the confined boundary, as `quorra-confined` is.**
   This needs `launch_path`'s cold-open and time-to-first-page and `turn_path`'s page turn, with
   the confined host against the in-process window on the gate documents, on the device. It also
   needs the large-document crossing figure ADR 0597 left at 40–53 ms re-measured, with a design
   to cut it (a descriptor and `mmap` rather than a copy, as ADR 0812 already does for the
   document).
2. **The confined host becomes the default and the in-process windows stay as an explicit
   `--in-process` choice**, said in the title, as `quorra-transform` does with `--in-process`. This
   needs the same measurement, and an ADR recording the in-process path as a deliberate shortcut
   with its cost written down.
3. **Keep the present split, and record it as a decision.** It needs no measurement. It needs an
   ADR naming the cost: a parser fault in these windows is a fault with the user's rights.

## Recommendation

**Option 2, after the measurement of option 1.**

- The design that ADR 0597 found missing exists and is exercised by `quorra-confined`, so the
  remaining question is a number.
- If the confined default stays inside `doc/checks/launch-path.toml`'s bands, principle 3 is kept
  by default and nobody loses the in-process path.
- If it does not, the measurement says where the gap is. The large-document crossing is the
  likeliest, and the descriptor route already solves it for the document's bytes.

The C ABI follows whichever answer the windows get, because its embedders are hosts in the same
sense.
