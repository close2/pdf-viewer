# 4077 — No count of operators stands in for a form decided once

Session 2410. Status: **accepted and built**. Supersedes ADR 3929. The owner's amended answer
`doc/questions/A1135`, its third point; review 2391's Y01. Code: `pdf-model`'s `content/run.rs`
(`Interpreter::run`), with `content/barren.rs`, `Interpretation::barren_operators`,
`list_budget::Kept` and `examples/barren_work_census` removed. Tests: `tests/hostile_budgets.rs`;
`viewer-confined`'s `tests/confined.rs`
(`a_page_whose_forms_keep_nothing_and_never_finish_is_cancelled`).

## Decision

`MAX_BARREN_OPERATIONS` and everything that fed it are gone, and nothing numeric replaces them.
ADRs 4075 and 4076 end the fan-outs S04 names exactly: the one whose forms mark nothing, and the
one whose marks the clip keeps out. Their answers are taken from bytes the reading would have read
anyway, so a form is lexed at most once to be decided whatever its length — Y01's point, that the
work of a reading is the bytes decoded and lexed and not the operators dispatched, is met by not
bounding the operators at all: the page's own stream is bounded by its bytes (`max_stream_len`), a
reading that keeps something by `MAX_LIST_BYTES`, a chain by `MAX_FORM_DEPTH`.

## What is left, and whose it is

A fan-out that neither decision reaches and that keeps nothing — a leaf that states a painting
operator which paints nothing (`f` with no path), or a state operator ADR 4075 does not admit, or
marks inside the box that miss a clip whose bounds the box meets — is a time problem and not a
resource problem. ADR 1809 gives that to the person: "As long as it isn't a resource problem (only
a time problem) we should allow it". The window's progress moves while it runs, and the confined
worker is stopped by the person's cancel (ADR 0241); the new test opens forty levels of
`/F Do /F Do` over `f` in a confined viewer, finds it unfinished after two seconds, cancels, and
gets the host's thread back.

## Cost

A page that read nested streams paid one comparison of eight lengths per reading for ADR 3929; it
now pays one scan of a form's head, once per form, and one memoised clip-bounds look per `Do`. Page
one of a document that invokes no form pays nothing. The launch gate's counted figures are the
round's record.
