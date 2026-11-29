# 2375 — Form interaction, audited: focus, tab order, keystrokes, commit and undo

A read-only round on main at `82fb721b5`, worked in the worktree `pdf-viewer-audit6`. It built
nothing. It audited what a person does with a form: the `/Tabs` walk and its five orders, the
focus and blur events and the commit that rides on `/Bl`, what each field flag does while typing,
choosing and toggling, the save, and undo over the log. The review is
`doc/reviews/2375-form-interaction-audit.md`. Its findings are in
`doc/reviews/2375-form-interaction-audit/findings.json`: 14 findings, 4 high, 6 medium and 4 low.

- **F01.** `quorra` aims the keyboard at a screen point. After a scroll, a zoom or a PageDown,
  the keystrokes go into another field, and that field is never committed.
- **F02.** Undo replays only the person's log. Resets, imports and button scripts are erased or
  reversed by an unrelated undo, and none of them marks the document unsaved.
- **F03.** MaxLen, Comb and DoNotScroll keep a prefix, so a character inserted into a full field
  deletes its tail.
- **F04.** Only push buttons answer the keyboard. Space on a focused check box turns the page.
- **F05 to F10.** Medium: save writes uncommitted typing; an undo leaves a field uncommitted with
  no focus; `CommitOnSelChange` is ignored by `quorra`; an arrow wipes a multiple selection; `/D`
  runs before the commit of the field left; Tab out of a file-select field reads no file.
- **F11 to F14.** Low: closed popups are tab stops; Tab wraps within the page; `quorra` refuses
  password fields; `NoToggleToOff` is not enforced in the model.

Reviews 2148, 2175, 2325, 2332, 2336 and 2343 were checked for overlap and not filed again.
A1156's read-only sites are named in the review as the build's, not filed. No subagent was used,
and no owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
