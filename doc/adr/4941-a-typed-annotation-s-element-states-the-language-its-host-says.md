# 4941 — A typed annotation's element states the language its host says

Session 2592. Status: **accepted**, built in `pdf-model` (`ViewState::set_typing_language`,
`pdfua::file_annotation`, `view::writing`'s filing); the host's route through `viewer-core` left.
Context: ADR 4603 (where a person's language comes from), ADR 4719 (its left item), ADR 4358 (the
filing); ISO 14289-1 section 7.2; ISO 32000-2 §14.9.2.2.

## Context

A save that adds an annotation to a document claiming PDF/UA files it under a new structure element
(ADR 4358). The annotation's `/Contents` is what the person typed, and ISO 14289-1 section 7.2 asks
the natural language of text to be determined. Where the catalog states no `/Lang`, nothing did, and
the save kept the claim all the same: the part's own check (`pdfua::check`, "an annotation's
/Contents") found the saved file unmet where the save had said it kept it.

## Decision

1. **`ViewState::set_typing_language(Option<String>)`**, the host's statement of what its person
   types in, on `set_annotation_author`'s route (ADR 4175) rather than a parameter of `Saving`: it is
   a host's setting like the author, held per document and read by every save, `save` as well as
   `save_with`. A tag of the wrong shape is refused (`NotALanguageTag`); an empty one is none.
   `pdfua::is_language_tag` is the one shape check, which `update`'s `--lang` now calls too.
2. **`pdfua::file_annotation` takes the language** and writes it as the new element's `/Lang` unless
   the nearest language its ancestors or the catalog state is already that tag (BCP 47 compares
   without case). §14.9.2.2 makes the element's entry the language of "all text in the structure
   element", which here is the annotation's alone. `attachments --to-page --lang` passes its
   language the same way, and its own after-the-fact rewrite of the element is gone.
3. **Only what the person typed**: an addition of their own whose `/Contents` (as added, or as
   retyped since) states something. An imported comment's text is the other file's, and no host was
   told its language.
4. **Without a language, the claim goes and says why**: a typed `/Contents` in a document whose
   catalog states no `/Lang` is `Unshown::LanguageUndetermined`, as it is in `attachments`.

## What is not here

- **A typed title** (ADR 4603's second place) has no site in the viewer: its save writes no document
  information and no packet, so `SetInformationIn`'s shape has nothing to attach to there.
- **The host's route**: a `Command` carrying the setting into `Viewer`, the confined protocol's
  field, `viewer-ffi`'s policy call and `viewer-host`'s preference. Each of those files was being
  edited by another round of the same batch (2591), so the route is the next round's; until then
  `viewer-core` states no language and a save into a PDF/UA document without a catalog `/Lang`
  takes the claim, by name.
- A field's typed value (`/V` under a `Form` element) and a retyped note the producer filed keep
  the element they had; stating the language there rewrites a producer's element, and is its own
  decision.
