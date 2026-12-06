# 4719 — A mount states the language its host says the person types in

Session 2561. Status: **accepted**, built for `pdf-vfs` and `quorrafs`; the viewer's save left.
Context: ADR 4603 (its cost section); record 2546's left item 2; ISO 16684-1 section 8.2.2.4;
ISO 14289-1 section 7.2.

## Context

ADR 4603 gave `update` a way to state the language of text a person typed
(`Edit::SetInformationIn`), and said where the language may come from: the person, through
whoever took the text from them — never a guess from the document's text, never the machine's
locale. The command line has `--lang`. A mount had nothing: a title written into
`meta/info.json` went in as `SetInformation`, and in a document claiming ISO 14289 the claim was
taken as `LanguageUndetermined`.

## Decision

- `pdf_vfs::Config::language: Option<String>`, `None` by default: the host's own setting for what
  its person types in. It is a host's decision, as the restriction policy beside it is.
- `Query::SetInformation` carries it across the worker boundary (the wire's optional text after
  the file's bytes), and the worker writes `Edit::SetInformationIn` where it is stated and
  `Edit::SetInformation` where it is not. Nothing on the worker's side supplies one.
- `quorrafs --lang <tag>` (or `--lang=<tag>`) is the FUSE host's setting. A tag of the wrong shape
  is refused by `update` itself (`Refusal::Pattern`), as on the command line.

## Left

The viewer's save types text into a file too — an annotation's `/Contents`, a field's value — and
its claim is settled in `pdf_model::pdfua` and reported by `viewer-core`'s editing. Both were being
edited by other rounds in the same batch (2557, 2558), so the viewer's half is the next round's:
the host's setting reaches the save the way it reaches a mount, and the save states it where the
part reads it (ADR 4603's two places).
