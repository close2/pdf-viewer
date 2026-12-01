# 4133 — A flag that takes one value is given it once, and a flag is never a value

Session 2424. Status: **accepted**. Context: review 2397 findings C13 (third edge) and C17.

Every single-valued flag took its last value silently: `--to 2b --to 4` converted to 4, `-o a.pdf
-o b.pdf` wrote b.pdf. `Arguments::parse` now refuses a second value for any valued flag outside
`REPEATABLE` (`--info`, `--font`, `--authorise`, and `pages`'s four edits, which compose in order),
counting `-o` and `--output` as one flag, and names both values. Choosing either would be a guess
at which the person meant; a script that builds a command line by appending is told at once. A
switch given twice still means what it means once. `--font` repeats, one family each, and a second
program for one `/BaseFont` is refused by name for the same reason.

A valued flag whose next argument is itself one of this program's flags (`-o --report=json`) is
refused, naming both, rather than taking it as the value: that is a value forgotten far more often
than a file named like a flag, and the inline spelling `-o=--report=json` still says the value is
meant.
