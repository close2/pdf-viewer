# 3982 — Only a media type the table names is handed to a player

Session 2353. Status: **accepted**. Context: review 2339 finding U03; ADR 3202 (the temporary
file is named by this program); ADR 2171 (`launched`'s program test); ISO 32000-2 §13.2.4.2,
Table 285 `/CT`.

## The decision

ADR 3202 named the temporary file for an embedded clip `clip.<ending>` where `/CT` was a type
`MEDIA_ENDINGS` names, and plain `clip` otherwise, "which the opener reads by its content". That
was argued against a document choosing the handler by a name. It was not argued against the
opener choosing the handler from content: a desktop entry (`[Desktop Entry]` … `Exec=`) or a Java
archive passes the seven magic prefixes `begins_as_a_program` screens, and the opener would then
start the program the content names.

**The screen is inverted.** `file_name_for` answers `None` for a type the table does not name, and
`handing` refuses such a clip by name at every level, `open` included, before the level is asked:
the sentence names the stated type, or that the clip states none. `hand_media` checks again that a
`Handed::Written` file is named `clip.<an ending in the table>`, so no route to it reaches the
opener with a file whose handler is chosen from content. Every type in the table is a sound or a
picture's container, so its ending names a player. The magic-prefix screen stays beside it.

## Cost

An embedded clip with no `/CT`, or a type the table lacks (a §13.4 movie embedded without
`/Subtype`, say), is no longer handed to this machine's player at all. The sentence says why, and
the table is the place to add a type.
