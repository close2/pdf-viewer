# 4545 — Fallback regions are drawn at the printer's own resolution, held to 150–600

Session 2537. Status: **accepted**. Builds RFC 0017 §4.2's `--dpi` row, "otherwise the printer's,
clamped 150–600", which ADR 4527 left at 300.

## Decision

1. `--dpi` wins. Otherwise the resolution is the queue's `DEVMODE` — or, under `--choose`, the
   dialog's — where `dmFields` states `DM_PRINTQUALITY` and the quality is positive: that is the
   horizontal dots per inch, with `dmYResolution` beside it where stated. A negative quality is a
   `DMRES_*` level and names no dots, so then the finest pair `DeviceCapabilitiesW`'s
   `DC_ENUMRESOLUTIONS` lists under that `DEVMODE` is taken. Of a pair, the larger axis, so neither
   is drawn coarser than the device prints it. The result is held to 150–600.
2. Where the printer states neither, and under `--dry-run`, RFC 0017 §2.3's 300.
3. The report says the resolution and its source. `devmode::fallback_dpi` is pure and tested here.
4. The queue is therefore read before the print job starts, since the resolution is the print
   interpretation's scale.
