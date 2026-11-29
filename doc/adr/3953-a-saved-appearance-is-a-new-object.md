# 3953 — A saved appearance is a new object, never the producer's number

Session 2337. Status: **accepted**. Context: ADR 1676 (`write_states`), ADR 1425; review 2332
finding M01; ISO 32000-2 §7.5.6, §12.5.5, §12.7.4.3.

A save that regenerates a text or choice widget's `/N`, and a retyped `FreeText` note's, writes the
stream under a newly allocated object number and points the widget's or note's `/AP` at it; the
producer's stream object is left as it was. §7.5.6's update replaces an object for every reader of
the file, and a generated form commonly gives every blank field one `/Tx BMC EMC` stream, so the
number it was written under is not this field's to replace: writing there drew the value in every
widget naming it. The stream's *dictionary* is still carried (`/Matrix` and whatever else the
producer stated), and the `/AP` dictionary is written onto the widget itself, because one held
indirectly may be another widget's too. `write_states` already argued both for buttons. The cost
is one unreferenced object where the stream was the widget's alone, which a reader ignores.
Test: `saved_appearance_objects_audit`, read back from the saved file.
