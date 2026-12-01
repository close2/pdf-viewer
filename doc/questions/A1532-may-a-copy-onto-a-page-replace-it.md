Status: complete
Given: 2026-12-01, in conversation — transcribed by the round
Owes: amend RFC 0003 section 5.2; add `Write::ReplacePage` in `pdf-vfs` (one §7.5.6 update through the confined worker) and route overwrites of an existing `pages/NNNN.pdf` to it on both KIO (`Overwrite`) and FUSE (`O_TRUNC`), leaving copies to a new position as insertion/append

> agreed

Reading: The recommendation is accepted. Add `Write::ReplacePage` as the sixth write verb in `pdf-vfs`, replacing page N with the copied document's page(s) in a single §7.5.6 update through the confined worker, and use it on both KIO and FUSE whenever an existing `pages/NNNN.pdf` is overwritten (making overwrite = replace consistent across both faces and matching user intent in Dolphin and `cp`). Copying to a new position stays an insertion/append; if middle-insertion via the folder view is ever needed later, it can use a non-colliding name rather than overloading overwrite.
