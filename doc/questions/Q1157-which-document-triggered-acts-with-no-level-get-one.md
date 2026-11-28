# Q1157: Which acts a document triggers, and which have no reader level today, should get one?

Asked by round 2316 (review 2316, findings 2316-R06, 2316-R08 and 2316-R09). This blocks nothing. Until it
is answered, each act below behaves as it does today.

## The situation

Seven acts a document asks of this machine have four levels each: links, remote documents, embedded
documents, submissions, scripts, launched documents and media. Four other acts have none.

**Two are done on the document's request without asking:**

- **§12.7.6.4's import of data from a file beside the document.** It is read without a question or a
  sentence in four windows, and refused at every level in `quorra-confined`. A PDF in the same directory
  is read only under the remote-documents level (ADR 1227).
- **Table 29's `/PageMode /FullScreen`.** The window takes the whole screen on opening. Escape leaves,
  but a reader cannot say "ask first" or "never".

**Two are refused at every level by documented decisions:**

- **A launch action naming a program** (ADR 1358).
- **A link whose scheme is not `http`, `https` or `mailto`** (ADR 1155). This includes `ftp`, which
  §12.6.4.8's "resource on the Internet" covers.

There is also a script's `this.print()`. A193 lists printing under Tier 2. The reason the tree gives for
refusing it ("RFC 0004 builds under its own policy") has expired now that printing and its Print
restriction exist.

## The options

1. **Import and full screen get levels (`ask` by default) on the menu's machine group. The program and
   scheme refusals stay as security decisions. `this.print()` stays excluded under A193, with its reason
   reworded.** This is the round's recommendation. The first two are a document acting on the reader's
   files and screen, which is what the four levels exist for. The last three are the sandbox's boundary,
   which principle 3 says is not negotiable.
2. **As option 1, but the scheme list also becomes a level.** `refuse` would cover anything outside
   the three schemes, and `ask` would allow any scheme the desktop has a handler for.
3. **Nothing changes.** Each "no level" is recorded in an ADR as a decision, so that a later audit does
   not reopen it.
