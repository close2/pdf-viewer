# Q1240 — Is a form XObject media clip in scope, now that playing is opened?

Source: round 2339, review `doc/reviews/2339-media-audit.md`, finding 2339-U04.

## What is being asked

ISO 32000-2 §13.2.4.2, Table 285: "If D references a form XObject, the associated player is
implicitly the interactive PDF processor, and the form XObject shall be rendered as if it were any
other data type. The F and D entries in the media play parameters dictionary … apply to a form
XObject just as they do to a QuickTime movie."

Today a rendition whose clip is a form XObject is judged viable and then not played. The window
says "playing is excluded by CLAUDE.md principle 5's clause 13 entry". ADR 1960 put the form XObject
on the excluded list when all playing was excluded. Since A946 and A1006, the entry admits "audio and
video decoded and presented by this program", and it still excludes "the playing of video" beyond
that and the rendering of 3D artwork. A form XObject clip is neither audio nor video. Drawing it
means the page renderer drawing a form in the screen annotation's rectangle under Table 291's `/F`
fit, for Table 291's `/D` duration, repeated `/RC` times.

## Options

1. **In scope.** Build it: draw the form in the annotation's rectangle for the simple duration,
   fitted by `/F`, and remove the note. Recommended. The clause names this processor as the
   player, nothing new is decoded, and the exclusion's reason ("a media engine, not a rendering
   question") does not fit a form XObject.
2. **Still excluded.** Restate the exclusion so that it names the form XObject clip and gives its
   reason, and correct the note so that it cites that sentence.

## What the tree does meanwhile

Exactly what it does today: the clip is judged and not played, and the reader is told so.
