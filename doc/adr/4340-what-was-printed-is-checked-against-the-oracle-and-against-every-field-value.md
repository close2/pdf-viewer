# 4340 — What was printed is checked against the oracle, and against every field value

Session 2504. Status: **accepted**, nothing of it built. RFC 0017's first phase builds checks 1
and 2. Check 3 waits for the Windows routes (phase 2), and check 4 waits for the corpus walk.
Context: ADRs 4337 to 4339; `CLAUDE.md` principle 5 (expected values from the clause) and its
"Two questions, two denominators"; pdfium issue 932, Mozilla bug 1715476 and KDE bug 343834.

## Context

The owner asked that what is printed be correct, "extra careful". Three rules (ADRs 4337 to 4339)
say what correct is. Nothing yet proves that a route keeps them. A field missing from paper is
invisible to every test that looks only at the screen.

## Decision

Four checks, each with a named failure.

1. **Every field value reaches the printed page.** For each widget that Table 167 prints, and
   whose current value is not empty, the print-intent display list holds glyphs inside the
   widget's rectangle. Their Unicode, read in the order the construction set them, equals the value
   as §12.7.4.3 lays it out: password bullets for bit 14, one cell per character for comb, the
   selected option's text for a choice field, and the appearance state `/V` names for a button.
   Otherwise the job names that field as a loss (ADR 4338). This check runs in the library before
   spooling, on every job, so it is a guard on every print and not only a test. It reads the
   display list and draws nothing.
2. **The fixtures.** Hand-written PDFs whose expected output follows from the clauses alone. Each
   test's comment names the clause.
   - A text field with `/V` and no `/AP`.
   - `NeedAppearances` true over a stale appearance.
   - A stored `/V` whose normal appearance is an empty `/Tx` sequence (ADR 4338 point 3).
   - A value edited and not saved.
   - Comb, multiline, password and rich text fields.
   - A list box and a combo box with a selection.
   - Check box and radio states.
   - The Table 167 truth table: Print set or clear, Hidden, NoView, and no appearance.
   - **A one-page form whose filled fields are widgets, printed through each route: pdfium issue
     932's shape, as the owner asked.**

   Each fixture asserts check 1 and asserts the losses that are reported, by name.
3. **The bytes a route sends are decoded and compared with the oracle.** Each route's output is read
   back by this tree's own decoder: PWG Raster and the PCLm-shaped and spool PDFs here, and on
   Windows the job written to the built-in "Microsoft Print to PDF" queue. It is compared with
   `render-cpu`'s raster of the same print-intent display list at the same resolution. A lossless
   route must be byte-equal. A route with a lossy step, such as a JPEG band handed to a printer
   that takes one, is held to `raster-compare`'s tolerance for that encoder, which is stated beside
   the test.
4. **A corpus walk.** Every corpus document with an AcroForm is interpreted under the print intent,
   and check 1 is run on every page. The walk's figure is the number of fields that would print
   without their value, unnamed, and it must be zero. Named losses are counted separately, and
   that count is evidence for the robustness question and not a band.

## Consequences

- Check 1 needs two things from the display list: which annotation a mark came from, and the
  Unicode of a glyph. The second is what selection already reads. The first is owed if the list
  does not carry it, and RFC 0017's first phase measures whether it does.
- Checks 1 and 2 run on Linux in every round that touches printing. Check 3's Windows half runs
  where a Windows runner exists (`doc/questions/Q1762` question 2). A real printer's output is
  never a test's expected value. It is evidence only.
