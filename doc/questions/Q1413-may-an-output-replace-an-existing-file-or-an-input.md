# Q1413: May `-o` replace a file that already exists, or an input?

Asked by round 2397 (review `doc/reviews/2397-transform-cli-audit.md`, findings `2397-C01` and
`2397-C02`). This blocks nothing: the document-chosen half of C01 (repeated names in one run,
names beginning with a dot) is fixed whatever the answer.

## The situation

`quorra-transform` stages each output and renames it onto its name, so whatever was there is
replaced at exit 0 and without a word. That includes an input: `optimize in.pdf -o in.pdf`,
`merge a.pdf b.pdf -o a.pdf`, `archive in.pdf --to 2b -o in.pdf` and `redact in.pdf -o in.pdf`
replace the producer's file, and for archive and redact the losses are not reversible. It includes
a name the document chose: `attachments --save-all -o ./` names each file by the attachment's own
name. RFC 0002 section 4.3 says what `-o` means and nothing about a file already there. qpdf
refuses an output equal to an input unless `--replace-input` is given; pdftk and poppler replace
silently.

## The options

1. **Never replace an input; replace any other file the person named.** An output equal to an
   input (same device and inode) is a usage error; `--replace-input` lifts it, as in qpdf.
   Document-chosen names never replace an existing file. The round's recommendation.
2. **Never replace any existing file without `--force`**, inputs included.
3. **Keep replacing**, and say so in the usage; only the document-chosen names are fenced.
