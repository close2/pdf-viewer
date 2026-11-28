# 3938 — Table 257's lists are closed, and what places a signature is part of signing

Session 2323. Status: **accepted**. Context: review 2319 G05; ADRs 1043, 2996, 3937; ISO
32000-2 §12.8.2.2.2 (Table 257), Table 31, Table 224, §8.10.1, §12.5.5.

## The question

`revision::verdict` ranked `Kind::Unclassified` as `Unrankable` at `/P` 2 and 3, so a page's
content replaced was "a change this program will not put a name to" where Table 257 says "other
changes shall invalidate the signature" and the kind's own comment says no level permits it. With
ADR 3937 both answers withhold the word, but only one is what the clause says.

## Decision

`Kind::Unclassified` is `NotPermitted` at every level Table 257 states. `Unplaceable`, a `Mixed`
update and `CatalogReplaced` stay unranked: the first two are objects this reader could not
judge, and a replaced catalog may restate the same document.

Ranking that way is only right where the classifier names every permitted operation's objects,
so two passes are added before it:

- **What an appearance draws with** (`drawn_with`): objects the update *added* that a claimed
  appearance stream reaches through its resources (fonts, form XObjects; `/Parent` and `/P` not
  followed, bounded by `MAX_DRAWN_WITH`) take the appearance's kind. A redefined object is not
  taken: it was the signed revision's.
- **Containers** (`extend_containers`): a page whose only changed entry is `/Annots`, a form whose
  only changed entries are `/Fields` and `/SigFlags` (also inline in the catalog), or a redefined
  array, whose every member gained or lost is a signing takes `Signing`; one whose members are
  signings and annotations takes `Annotation`. Placing a second signature on a certified document
  (Table 31 and Table 224) is then signing, which level 2 permits.

## Cost

A fill that writes `/NeedAppearances` or new `/DR` fonts into the form dictionary is still
`Unclassified`, and is now said as not permitted rather than unranked; FILLING_WRITES was not
re-read against §12.7 here. An indirect `/Annots` array is handled; an inline `/AcroForm` whose
`/DR` changed is not.
