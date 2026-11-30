# 4072 — A rich media video always shows its controller bar, and /Toolbar is set aside

Session 2409. Status: **accepted and built**; supersedes ADR 3866's decision 3. Code: `pdf-model`'s
`media/rich_media.rs` (`activated`, `present`, `Presentation::toolbar`). Clauses: ISO 32000-2
§13.7.2.2.5, Table 338. Owner's answer: `doc/questions/A1388`. Review 2391 finding Y07.

## Context

§13.7.2.2.5 opens:

> The RichMediaPresentation dictionary contains information about how the annotation and user
> interface elements should be visually laid out and drawn by an interactive PDF processor. The
> visibility of the Toolbar is specified, and it will only take effect if the
> RichMediaConfiguration subtype is 3D .

ADR 3866 decision 3 read Table 338's `/Toolbar` as a `Video` configuration's controller bar, so an
entry the clause gives no effect for video decided whether the reader could stop or seek it — and,
its default being false for non-3D content, every video that stated nothing played with no bar.

## Decision

1. **`/Toolbar` decides nothing for a `Sound` or `Video` configuration.** `Presentation::toolbar`
   keeps what the dictionary states (`None` where nothing), and a stated value of either kind is
   said as set aside, citing the clause.
2. **A video's controller bar is this program's choice, and it is always shown** (A1388, option
   1): the reader can always stop or seek what a document starts. It is Table 307's bar
   (`Playing::controls`, ADR 3595) over the pictures. The specification decides nothing here, and
   this is recorded as a choice.
3. A sound shows nothing, so it has no bar, as before.

## Tests

`rich_media.rs::embedded_is_the_rectangle_opaque_unless_transparent_and_a_video_always_has_its_bar`:
no `/Toolbar`, `/Toolbar true` and `/Toolbar false` all give the bar, and each stated value is said.
