# 4179 — A form XObject media clip is drawn by the page renderer in its screen annotation's rectangle

Session 2436. Status: **accepted, built**. Supersedes ADR 1960 §2's second bullet. Context:
`doc/questions/A1240` (Q1240 option 1, the owner, 2026-11-29); ADRs 1960, 3350, 3407, 3553, 3610;
ISO 32000-2 §12.6.4.14 Table 218, §13.2.2, §13.2.4.2 Table 285, §13.2.5 Tables 290–292, §13.2.6
Table 294; `crates/pdf-model/src/media.rs`, `crates/pdf-model/src/media/form_clip.rs`,
`crates/viewer-core/src/viewer/media.rs`.

## The decision

Table 285: "If D references a form XObject, the associated player is implicitly the interactive PDF
processor, and the form XObject shall be rendered as if it were any other data type." ADR 1960 put
this on the clause 13 entry's excluded list when all playing was excluded. A1240 brings it into
scope: nothing is decoded but the form, and the player is this processor. So:

1. **Judged for this program's player, for every host.** `Walk::played_here` answers true for a
   clip whose data, or the data a chain of sections ends in, is a form, whatever `Players` the host
   states; `Data::Form` carries the stream. `/TF` governs no temporary file, so it is `None`, and
   `Viewer::media` asks no level: nothing is handed over.
2. **Drawn by the page renderer.** The view state holds a `FormInRect` per screen annotation; the
   interpreter paints Table 294's `/B` at `/O` over the annotation's appearance, then runs the form
   as an appearance stream is run, placed by `form_placement` and clipped to `/Rect`. On the screen
   only, and only where the annotation is shown, as ADR 3407's background.
3. **The clock is the viewer's.** `Open::form_clocks` counts `Command::Tick`s down from
   `Playing::active_seconds` and takes the form off the page at zero; `Query::TimerDue` answers the
   time left, so a host ticks only while one runs.

## What binds a form clip, and how each is honoured or stated

- **`/D` (Table 292)**: `/T` in seconds; `/F` infinity; `/I` the intrinsic duration, which §13.2.5
  makes infinity "For a media type having no notion of time (such as a JPEG image)", or a section's
  begin-to-end span where one is stated. Where the simple duration passes the intrinsic one, "the
  player shall freeze the media in its final state", which for a form is the form.
- **`/RC`**: the active duration is the simple duration times `/RC`; zero "means repeat forever".
  At its end the form comes off the page, SMIL's removal at the end of an element's active
  duration, a reading the clause does not state otherwise.
- **`/F`**: 0, 1, 2 and 4 as Table 291 states them over §12.5.5's transformed box, 5 as 0 (the
  windows' default, ADR 3553), top-left registration (ADR 3553). **3** asks for "A scrolling user
  interface", and a rectangle on a page has none: non-viable in `MH`, set aside in `BE` and drawn as
  4, said.
- **`/C`**: a "player-specific controller user interface" is not drawn on the page: non-viable in
  `MH`, set aside in `BE`, said. Table 218's stop, pause and resume act on the clip in the viewer.
- **`/A`**: false starts the clock paused, the form drawn ("The first frame is displayed").
- **`/V`**: honoured by the silence a form already is.
- **Table 294 `/W`**: 3, the default, is the rectangle; 2 is a hidden window and draws nothing,
  said; 0 and 1 are non-viable in `MH` and set aside for 3 in `BE`. `/B` and `/O` are painted under
  the form, "if the media object does not entirely cover the rectangle or if it has transparent
  sections".
- **Table 218**: `/OP` 0 replaces a form associated with the annotation (and a clip handed on
  takes the form off it); `/OP` 4 resumes one; `/OP` 1, 2 and 3 are performed in the viewer and
  never reach the host for a form clip.

## Costs and what is left

One field in `ViewState`, one in `Open`, one clip and one appearance run per playing form per
render. `/F` 3's scrolling for a form (a scroll offset in the view state and the hosts' wheel) and
a controller over a form are not built; a sound the window plays in the same annotation is not
stopped by a form clip's `/OP` 0.
