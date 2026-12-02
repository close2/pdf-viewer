# Q1607 — How is XFA's dynamic half built?

Source: `doc/todo/78` section 4 (the layout processor placed "a new crate, `xfa-layout`, over
`pdf-model`"), `doc/questions/A840`, `doc/questions/A1122`.
Status: **open** — answered when `A1607-how-is-xfas-dynamic-half-built.md` exists beside this file.

## Why it needs the owner

`doc/todo/78` priced XFA 3.3's layout and data binding as a crate over `pdf-model`, drawing into the
display list directly. Where the layout lives decides whether it can be taught and reused apart from
this viewer, what the text measurement depends on, how a form's scripts reach the data, and what page
one of a `/NeedsRendering` document pays. The owner stated the shape before the first layout round
started; this file records the question that answer settles.
