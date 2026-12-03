# 4353 — Every string the accessibility tree carries is one the bus can carry

Session 2508. Status: **accepted**. Context: review 2481 finding A02; ISO 32000-2 §7.9.2.2; the
D-Bus specification's basic types (a `STRING` contains no nul byte); principle 3.

A document's text strings keep U+0000 in their UTF-16BE and UTF-8 forms, and a `/ToUnicode` map can
read a code back as one. They become structure names, field values, option labels, summaries, page
labels and every run's value, and `accesskit`'s AT-SPI adapter writes each as it is. One NUL makes a
message the bus may reject, and that would cost the window its whole accessibility connection.

**Decision.** `tree::bus_safe` is applied at the end of `build_drawn` to every node: each page's
elements and runs, the page node, its status group, the document and the window. It covers the four
string properties this module sets (label, description, value, language) and replaces U+0000 with
U+FFFD. A run's `character_lengths` count UTF-8 bytes per character, so they are counted again with
the value. A character that would pass a length's 255 takes U+0020 instead, which is one byte. A page
whose strings lost any says so in its status group ("N character(s) U+0000 … were replaced by
U+FFFD"). The two names that belong to the host, not to a page, show the replacement character only.

**Why at the end, not at each setter.** A setter that is added later would be a new path to the bus
with nothing in its way. One pass over the finished update has no path to miss.

**Not run.** The finding's second test, a NUL published on a real bus (ADR 0214's harness, in
`tools/drive-windows.sh`), was not run here. With this change no NUL reaches the bus, so that test
would show only the daemon's behaviour.

**Evidence.** `tests/tree.rs::no_string_in_the_update_carries_a_nul`. On main eleven strings carried
a NUL (element name, summary, language, run, option label, field name, page label, report,
document, window). Now none does, the lengths still sum to each value, and the page says so.

**Cost.** One scan of each string per build. A string with no NUL is not copied.
