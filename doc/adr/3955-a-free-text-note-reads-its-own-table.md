# 3955 — A free text note reads Table 177, and a missing `/DA` is a stated repair

Session 2337. Status: **accepted**. Context: ADR 3477; review 2332 finding M04; ISO 32000-2
§12.5.6.6 Table 177, §12.7.3 Table 224.

A `FreeText` note's quadding is its own `/Q`, default 0 ("Default value: 0 (left-justified)");
the interactive form's `/Q` is Table 224's default for variable text *fields* and is not read for
a note. Table 177 makes the note's `/DA` "(Required)", and it is not inheritable. A note without
one is still laid out — the alternative is a note that shows nothing — with the form's `/DA`,
and the reading is recorded as the repair class
`model/free-text-default-appearance-from-form` (§12.5.6.6), mapped in `pdf-archive` to section
5.1 alone, as the other annotation-entry repairs are. A note with neither `/DA` keeps the refusal
it had. The caret, offset and selection questions read through the same layout, so they agree.
