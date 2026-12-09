# Q2160 — May the Windows face need an optional Windows feature turned on once?

Asked by round 2659, 2026-12-09. **Not blocking**: the face is built on the Projected File System
(ADR 5477) and works wherever the feature is on; the question is whether that is the face to ship.

## The situation

`quorrafs-projected` projects a document's tree into a folder through ProjFS. ProjFS is in every
Windows 10 1809 and later, but as the optional feature `Client-ProjFS`, off by default; an
administrator turns it on once (`Enable-WindowsOptionalFeature -Online -FeatureName Client-ProjFS`).
On the notebook it needed no restart. Where it is off, the program refuses by name and says how.

The alternative is the Cloud Files API (`cldapi.dll`, OneDrive's), on in every Windows and usable
without an administrator. It is shaped for a remote store: a registered sync root, placeholders
the provider creates, transfers in 4 KiB units, and the shell's cloud badges on every name. It
also asks before a delete or a rename, so RFC 0003 section 5.3's refusals carry over.

## The question

1. Ship the ProjFS face, with the one-time feature as an install step `quorra`'s Windows installer
   or its first-run sentence names.
2. Build the face on the Cloud Files API instead, so that nothing needs an administrator.
3. Both: ProjFS where it is on, the Cloud Files API where it is not.

Recommended: 1. ProjFS asks exactly the questions RFC 0003 section 7 gives a face, so the face
stays thin; the cost is one administrator step, the kind a person who installs a file-system face
already expects. 2 is the right answer if no step at all is wanted.
