# 4071 — A rich media snapshot stands above the background its clip plays over

Session 2409. Status: **accepted and built**; ADR 4080 builds the pictures' remainder below. Code:
`pdf-model`'s `content/annotations.rs` (`draw_annotation`). Clauses: ISO 32000-2 §13.7.2.3.5,
Tables 338 and 344. Builds on ADR 3889; review 2391 finding Y03.

## Context

Table 344's `/Snapshot` is "an image XObject ... to be displayed when the view is invoked", with
the default "No image shall be used, the currently active rich media content is displayed", and
under the table:

> If the Snapshot entry exists, the image it describes shall be displayed in place of the current
> artwork. Because the snapshot image should be integrated by the player with other elements, such
> as user interface controls for video playback, the colour space of the image may be modified by
> the interactive PDF processor.

Table 338's `/Transparent`: "If false, the rich media artwork shall be drawn over an opaque
background prior to composition over the page content." The default configuration — `Video`,
`Embedded`, `/Transparent` false — plays in the rectangle over that background, which the window
says with `PlayingIn` (ADR 3407) as its player takes the clip. ADR 3889 drew the snapshot as the
annotation's appearance, and the page painted the background after every appearance, so the image
was drawn and covered for the whole hold.

## Decision

1. **The snapshot is artwork, and the background is under artwork.** Where the annotation's
   snapshot stands (`AnnotationView::snapshot`) and a clip plays in its rectangle, the page paints
   Table 338's background first and the image over it. Elsewhere the order is Table 294's: the
   background over the appearance, as a media object covers what the annotation draws.
2. **When each shows.** Before a player holds the clip, the rectangle is the background; while a
   player holds it, the snapshot over the background; once it has left every player and the
   rectangle, the normal appearance (`rich_media_snapshot.rs::the_snapshot_stands_above_the_opaque_background_the_clip_plays_over`).
3. **The remainder: the pictures.** The windows' players paint the clip's pictures over the
   rectangle whatever the page shows, so while a video's pictures play they cover the image the
   clause puts "in place of the current artwork", and the clause's second sentence has the player
   integrate the image with its controls. Withholding the pictures while a snapshot stands, the
   controller bar drawn over the image, is the hosts' work (`viewer-host`'s `video.rs` and the
   four windows' picture looks); the 13.7.2.3.5 row is `partial` until it is built (ADR 4074).
