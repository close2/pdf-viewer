# 5925 — A radio set's first holder of each state is read once

Session 2715. Status: **accepted** and **built**. Context: ISO 32000-2 §12.7.5.2.3, §12.7.5.2.4,
Table 229 bit 26; review 2496 finding B10, gathered by review 2498's R08; ADR 2448 (`Document::derived`).
Code: `crates/pdf-model/src/appearance.rs` (`Field::an_earlier_button_answers_to`, `FirstHolders`,
`first_holders`).
Test: `pdf-model` `forms_suite` `hostile_forms::a_radio_set_drawn_with_a_replaced_value_asks_each_kid_once`.

## Context

With `RadiosInUnison` clear, a value this reader replaced turns on only the first button of the set
answering to its name. Each widget answered that by walking `/Kids` from the start until a kid held
the state, so a set whose holders stand after many non-holders cost K² resolves a draw. The finding's
fixture (every kid holding the state) stops at the first kid and is linear; the premise holds for a set
whose first half answers to `/b` and second half to `/a`, 20 000 widgets: past a 10 s bound on `main`,
1.7 s here.

## Decision

The first holder of each state is a fact of the bytes, so it is kept in a `Document::derived` memo per
set, keyed by the object a widget names as `/Parent`: the `/Kids` a widget finds are a function of its
own dictionary and of that parent, so every widget stating no `/Kids` of its own shares one answer,
built by one pass over the set. A widget with no indirect `/Parent`, or stating `/Kids` itself, keeps
the walk; its kids are its own bytes, so that walk is linear in the file. The choice of the first
holder is unchanged.
