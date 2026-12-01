# 4132 — The colon is merge's, and an input is a file named whole

Session 2424. Status: **accepted**. Context: review 2397 findings C11 and C13; RFC 0002 section
4.3.

`input_spec` split every verb's positional at its last colon where the rest parsed as a page
selection, so `render scan:5` opened `scan` and dropped the selection, which only `merge` reads.
RFC 0002 section 4.3 gives the form to one verb: "`merge` interleaves per-input ranges with a
colon". The split is now `Arguments::input`, taken only when the verb is `merge`; every other verb
opens the whole name. The RFC's long form for a merge input whose own name ends in a colon and a
range, `--input a.pdf --range 1-5`, is not built and is recorded in `doc/todo/57`; the
alternative of preferring an existing file of the whole name was rejected because the confined
worker cannot ask whether a file exists, so the two routes would read one command line two ways.

Two edges of the argument grammar go with it. `--` ends the options, so a file whose name begins
with `-` is named after it. And `-` alone is refused by name as standard input, rather than opened
as a file named `-`: the program reads a document from a file it can seek in (ADR 0809's window),
so reading standard input would mean holding all of it in memory under a budget nobody has asked
for; a file named `-` is still reachable after `--`.
