# 4579 — Table 353's flags are read through an indirect reference

Session 2543. Status: **accepted**, built. Context: ISO 32000-2 §7.3.10, §14.7.1 Table 353; ADR
0834.

## Context

The carry read `/MarkInfo` through its reference but each flag as it was written, so a catalog
stating `/MarkInfo << /Marked 42 0 R >>`, object 42 being `true` — the corpus's
`7.21.7-t01-pass-a.pdf` and `-b.pdf` — was carried as unmarked. The split, rotation and merge then
kept a PDF/UA-1 claim on a file `pdfua::check` reads as `NotMarked`: the third outcome.

## Decision

Each of `/Marked`, `/UserProperties` and `/Suspects` is resolved as the dictionary is: §7.3.10
makes an indirect reference equivalent to the object it names. `pdfua::check` already read the
flag through `get_key`, which resolves.
