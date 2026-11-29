# 4035 — A page stated directly in `/Kids` is refused by name, never passed over

Session 2399. Status: **accepted**. Context: review 2387 finding Y01; A834; A1188; ADR 1196,
ADR 3945, ADR 3961; ISO 32000-2 §7.7.3.2 (Table 30), §12.5.6.23.

## The decision

`redact` writes a redacted page by replacing its object: the page's slot in the output is
reserved, the closure short-circuits on it, and the producer's content stream is reached from
nowhere (ADR 1196). A page written as a direct dictionary inside its parent's `/Kids` has no
object number, and the loop that applies each page's `/Redact` annotations skipped it with a bare
`continue`. Its annotations were never applied, no refusal was recorded, no read-back check was
made, and the file was written under the name of a redacted copy with the covered text intact.

Table 30 makes `/Kids` "an array of indirect references", so such a page is outside the
standard. A page that carries `/Redact` and has no object number is now **refused by name**, with
the reason, exactly as a page whose walk refuses is: by A1188's default no file is written, and
with `--partial-output` the file is named `NOT-FULLY-REDACTED` and the warning names the page.

## Why not apply it

Applying it would mean writing the parent `/Pages` node afresh with an indirect reference in
place of the direct kid — a second replacement path for one malformed shape, in the writer whose
every path the read-back must prove. A refusal by name loses nothing the reader cannot see. If a
corpus shows the shape is common, that is the trigger to build the replacement.
