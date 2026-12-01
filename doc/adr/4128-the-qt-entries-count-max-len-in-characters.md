# 4128 — The Qt entries count /MaxLen in characters, as the model does

Session 2423. Status: **accepted**. Context: review 2392 finding Q06; ISO 32000-2 §12.7.5.3,
Table 232; ADR 2816 section 1 (the native controls cut as the model does).

Table 232 defines `/MaxLen` as "The maximum length of the field's text, in characters".
`pdf-model`'s `held_to_max_len` counts code points, and so do the GTK entries and the Qt multiline
control. The Qt single-line and password entries used `QLineEdit::setMaxLength`, which counts
UTF-16 units. So `/MaxLen 3` took one character outside the Basic Multilingual Plane, and a paste
was cut between the two halves of a surrogate pair. The lone half reached the field's value as
U+FFFD.

**Decision.** `window.cpp`'s `capInCharacters` gives each of those entries a `CharacterCap`
validator. `QLineEdit` runs it on every change before it emits `textEdited`. The validator cuts to
the cap in code points, the same way as the multiline control: first the characters the change put
in front of the cursor, then any rest off the end. No entry in `window.cpp` calls `setMaxLength`.

**Evidence.** `window_checks` (offscreen Qt) inserts U+1F600 four times into a one-line entry and
a password entry, each capped at 3. It also pastes `ab` followed by two U+1F600. Before the fix
the entry held "😀\u{FFFD}" and "ab\u{FFFD}". Now it holds three U+1F600, and "ab😀".
`no_entry_counts_max_len_in_utf16_units` keeps `setMaxLength` out of the file.
