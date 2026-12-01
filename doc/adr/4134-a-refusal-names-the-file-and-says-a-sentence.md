# 4134 — A refusal names the file it is about and says a sentence

Session 2424. Status: **accepted**. Context: review 2397 findings C15, C16 and C18.

**The seam counts inputs from 1 and the program names them.** `Refusal`'s sentences said `source
{at}`, the plan's index from zero, beside pages counted from 1. They now say `input {n}` counted
from 1, as do `merge`'s own sentences and warnings; the index stays the plan's, and the new
`Refusal::source` hands it to a caller. `quorra-transform` leads such a failure with the path the
person wrote for that input, so a merge refusing its second file says `b.pdf: input 2: …`.

**A pack directory that is not one is said to be not one.** `--cjk-pack` and `--lgc-pack` read each
file with `if let Ok`, so a misspelt directory or an unreadable file reached the person as "the pack
is not installed". Now only a file that is not there is the pack's absence (a person may install
part of a pack); the directory is first read as itself — a directory answers `IsADirectory`,
nothing answers `NotFound` — which the confined broker answers for the named directory now in its
fences, with no new request kind. No directory is a usage error naming the flag and the path, a
file where the directory is meant is one too, and any other error names the path.

**An attachment that does not decode is refused in a sentence.** `StreamRefusal` has no `Display`,
and the verb printed its `Debug`. `attachments.rs` now matches it, and `MalformedChain` and
`FilterRefusal` under it, exhaustively into a sentence naming the filter or the entry and the
clause (§7.4, §7.3.8.2's Table 5, §7.4.10, §7.6, §7.3.8.1). The sentence lives in the verb rather
than in `pdf_syntax` because it is this verb's report, and the window's (2378-A08) has its own.
