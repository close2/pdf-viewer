Status: complete
Given: 2026-12-03, in conversation — transcribed by the round
Owes: revise RFC 0017 §3.8 so native vector/text XPS output via the XPS API is the primary printing route and the rasterized PNG-band pipeline (with the 512 MB `--max-spool` guard) is used only as a fallback or when explicitly requested by the user; proceed with Phase 1 and CI (`Microsoft Print to PDF`) while the owner arranges a Windows machine; keep no CUPS work for now (revisit after Phase 1); ship `quorra-print.exe` under Apache-2.0 beside `quorra.exe`; keep ADR 4338 #5 (print appearance, report mismatch); proceed without a real aborted sample for now (owner will share one later if found)

> Q1762: 1) I would prefer no rasterization but using the XPS API "correctly". the proposed pipeline would only be a fallback, or if the user explicitly asked for rasterizing.  2) I will try to get a windows machine (print-to-pdf should be a suitable printer)  3-5) agreed 6) proceed for now (I will tell you, when I find one)

Reading:
1. **Route and budget:** Prefer native non-rasterized XPS output (using the XPS API properly for vector paths, text/glyphs, and images) as the primary route. Use RFC 0017's rasterized PNG-band pipeline (with the 512 MB `--max-spool` guard) only as a fallback (e.g. for constructs XPS cannot represent faithfully or drivers that require it) or when the user explicitly asks for rasterization.
2. **Windows machine:** The owner will try to provide a Windows machine (`Microsoft Print to PDF` is suitable for testing).
3. **CUPS work:** No CUPS work now; revisit after Phase 1.
4. **Licence and distribution:** Apache-2.0, shipped as standalone `quorra-print.exe` beside `quorra.exe` in releases.
5. **Form field appearance vs `/V` mismatch:** Agreed — print the stored appearance (§12.5.5) and report the mismatch (ADR 4338 as written).
6. **Aborted sample PDF:** Proceed without one for now; the owner will provide one if found.
