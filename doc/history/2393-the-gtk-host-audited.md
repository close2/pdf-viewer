# 2393 — The GTK host audited

A read-only round on main at `7c762306c`. I worked in the worktree `pdf-viewer-audit5`. It built
nothing and fixed nothing. It read `viewer-gtk` and the parts of `viewer-host` it calls: keys,
reports, restriction levels, text input, scaling, the main-loop and thread line, accessibility,
the hand-offs to portals and other programs, and launch. GTK 4.18.6's and GLib 2.84's sources were
read where a finding rests on the toolkit's behaviour. The review is
`doc/reviews/2393-gtk-host-audit.md`, and its findings are in
`doc/reviews/2393-gtk-host-audit/findings.json`: 13 findings, 8 medium and 5 low.

- **H01, H02.** A print-to-file refusal is overwritten by "printing cancelled". A page that does
  not print leaves a blank sheet, and the window says "the print job was sent".
- **H03, H04, H05, H07, H12, H13.** Sentences that reach only the terminal: launch refusals, an
  assistive technology's refused requests, toggle refusals, `xdg-open` failures and chooser
  failures. Also a preview that is never asked for again.
- **H06.** The link question shows a URI's bidi and control characters raw.
- **H08.** The device's wake can run inline on its own thread before `g_application_run`.
- **H09.** Keypad keys and non-Latin layouts miss the key table.
- **H10.** A read-only field is made insensitive rather than not editable.
- **H11.** A floating media window takes `/D` unbounded, at the whole scale.

Held: native input methods, the reentrancy guards, the wake thread-locals, the page area's
fractional scale, markup escaping, the portal's GVariant quoting, the menu and the ask dialog's
default, and launch deferral. No subagent was used. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
