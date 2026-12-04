# Q1870 — May the decode allowance refuse every undecoded chain once it is spent?

Source: round 2525, building `doc/questions/A1711`; ADR 4463; review 2490 finding `2490-N06`.
Status: **open**. It is answered when
`A1870-may-the-decode-allowance-refuse-every-undecoded-chain-once-spent.md` exists beside this file.

## Why it needs the owner

A1711 says that past the per-document allowance, "further failing filter chains" are refused by
name. Whether a chain will fail is known only by running it: `TooLarge` is answered only once the
chain has inflated to `Limits::max_stream_len`. So the build refuses **every** chain the memo does
not already hold, once the document's refused decodes have thrown away four bounds (4 GiB by
default). A valid document never gets there, because its decodes succeed and a success is never
charged. But a file that has hit the allowance also loses its valid streams that are not decoded
yet, each refused by name.

## Options

1. **Keep it as built.** Past the allowance, every undecoded chain is refused, and the cut is on
   the channel.
2. **Run later chains under a smaller per-chain bound.** Small valid streams would still decode.
   Thrown-away work then grows with k again, at the smaller bound's rate, and a second figure is
   needed.
3. **Raise the figure.** For example, sixteen bounds before the allowance runs out.

## Recommendation

Option 1. The figure only counts work a file threw away, and a file needs four gibibytes of it
before anything is refused.
