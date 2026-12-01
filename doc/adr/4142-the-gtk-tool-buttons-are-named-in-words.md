# 4142 — The GTK tool buttons are named in words

Session 2426. Status: **accepted**. Context: review 2392 finding Q11; ADR 4046 (the Qt half).

GTK gives a button's label to AT-SPI as its name. The four header buttons were labelled `‹ › − +`,
so a screen reader announced the previous page as a quotation mark.

**Decision.** Each button keeps its glyph and carries the Qt window's words ("Previous page", "Next
page", "Zoom out", "Zoom in") as its accessible label (`Property::Label`) and as its tooltip.

**Evidence.** `chrome_tests::the_tool_buttons_are_named_in_words` builds the header under Xvfb. GTK
has no reader for an accessible property's value. So the test checks that the label is present
with `gtk_test_accessible_has_property`, and reads the words from the tooltip they are set beside.
