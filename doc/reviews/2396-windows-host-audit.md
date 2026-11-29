# 2396 — The Windows host and its C# interop audited

A read-only audit of main at `8f01d8ddd`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit4`.

The question is whether the WinUI 3 window (`hosts/windows/Quorra.App`) and its declarations
(`hosts/windows/Quorra.Interop`) use the C ABI in `crates/viewer-ffi/include/quorra.h` soundly, and
whether everything the core owes the window reaches the reader. The audit covered memory at the
interop boundary first, then records the window drops. After those it looked at threading, the
restriction levels, dialogues, scaling, accessibility and packaging. There is no Windows toolchain
here, so evidence comes from reading the code. Where a finding depends on what WinUI does, it says
so. Each finding names the failing test a fix round writes first.

The findings are in `doc/reviews/2396-windows-host-audit/findings.json`, ids `2396-I01` to
`2396-I07`: **7 findings: 1 high, 3 medium, 3 low.** Reviews 2342 (H01 to H09), 2364 (D07),
2325 (Y02), 2316 (R04, R05, R08), 2378 (A01, A03), 2388 (Y03) and 2393 were checked finding by
finding, and none is filed again here. I04 is the Windows instance of 2393-H10, which named GTK
only.

## The findings

| id | severity | one line |
|---|---|---|
| I01 | high | `CarriesText` omits LIST_OPENS, OPEN_FILE and OPEN_URI, so every allowed link, launched file and clip goes to `Launcher` as `""` and fails, and no combo box drop-down ever opens. The header comment the C# followed is wrong too. |
| I02 | medium | One throw while reading or acting on a record drops the rest of the batch. A lost PASSWORD, QUESTION or SCRIPT record leaves the library's single slot waiting, and a lost REPAINT can leave a stale page shown. |
| I03 | medium | `Guard` catches only `QuorraException` and the app has no `UnhandledException`. A COMException, an overflow from a `checked` cast, or a wrong-architecture DLL (`BadImageFormatException`) ends the process without a word. |
| I04 | medium | Read-only toggles, choices and password fields become disabled controls (unfocusable, unreadable), and REQUIRED never reaches UI Automation. This is 2393-H10 on Windows. |
| I05 | low | Enter on the password card and the response card presses Cancel (`DefaultButton = Close`). The library counts the null as an empty-password attempt. |
| I06 | low | The refresh rate sent is the primary display's (`GetDC(0)`), not that of the display the window is on, as `Refresh` and ADR 2510 state. |
| I07 | low | `Marks()` takes two quad handles before either is guarded, and a throw leaks one or both. The window's two handles are bare `nint` with no SafeHandle. |

**The pattern.** The library's half of the boundary is careful. Statuses are typed, every
pointer is checked, and a null handle is refused rather than dereferenced. The host's half is
where the records go missing. I01 and I02 are the same failure: what the core owes is read
selectively or all at once, so a mistake in one place silently costs a reader an action they
allowed or a question they must answer. Neither the agreement test nor CI's probe looks at which
records a host reads.

## What was checked and held

- **Declarations.** All 400 `LibraryImport`s carry `StringMarshalling.Utf8` and an explicit
  `CallConvCdecl`. Every `bool` argument is one byte (`U1`), and every `bool` in memory or behind a
  pointer is `byte`. Opaque handles are `nint`. A string the library returns (`quorra_status_message`,
  `quorra_owed_kind_name`, `quorra_act_name`) is read as `byte*` with `PtrToStringUTF8` and is never
  freed. `header_and_interop_agree.rs` holds names, parameters, constants and struct fields to the
  header, which 2342 found agreeing.
- **Lifetimes.** Every owning handle the window takes (`quorra_owed`, `_fields`, `_popups`,
  `_quads`, `_matches`, `_panel`, `_outline`, `_thumbnail`) is copied into managed memory and freed
  in one `finally`, except the case in I07. The two-call idiom sizes first and never truncates.
  Pixels are copied at the byte count the library states and checked against width × height × 4
  before they reach a `WriteableBitmap`. They are converted from straight RGBA to premultiplied BGRA
  on the copy the window owns. `QuorraWindow.Dispose` zeroes its handle, so a lambda queued before
  `Closed` that calls in afterwards meets QUORRA_NULL_ARGUMENT, not freed memory.
- **Threads.** Every call into the library is made on the UI thread: the event handlers, the
  `DispatcherQueueTimer`, `CompositionTarget.Rendered`, and the continuations of `Launch` and the
  dialogues after `await` on WinUI's dispatcher context. This keeps quorra.h's "no handle from two
  threads at once". No callback crosses the ABI.
- **The restriction levels.** The Permissions button builds its menu from
  `quorra_window_restriction_read` when it is opened (scope, operation, level), applies a choice
  through `_choose`, and stays visible under `/HideMenubar`. `Quorra.Chrome.Tests` holds that
  mapping.
- **Dialogues.** There is one card at a time and one slot per kind, matching the library's single
  slots. A withdrawn card answers nothing, and a card that fails to build is declined explicitly.
- **High DPI.** The manifest declares PerMonitorV2. The viewport is sent in device pixels from
  `XamlRoot.RasterizationScale` and sent again when the scale changes on a move between monitors.
  Pointer, wheel and placement cross at the same scale.
- **Packaging.** Unpackaged (`WindowsPackageType None`) with the Windows App SDK self-contained, so
  no bootstrapper call is owed. `viewer_ffi.dll` is copied beside the executable when it exists, and
  its absence is a build warning and a status-line sentence.
- **Keys.** Every QUORRA_KEY_* the header defines has an arm in `Keys.Of`, the keypad's among them.

## Not read

What the window would do at run time: nothing was run, and the WinUI behaviours that I03 and I05
rest on are the SDK's documented ones. Also not read: `Probe.cs` beyond its logging lines,
`Notes.cs` beyond its close button, `Controls.cs`'s comb and text-write arithmetic, and
`Native.*.cs` declaration by declaration (2342's census and the agreement test cover them). File
pickers, printing, UI Automation peers and packaging of the workers are RFC 0010's step N4 and are
not built, so they were not audited as defects. 2382's save writers are reached, if at all, through
`quorra_window_press` into the shared `NativeWindow`, which the Windows host does not see.

## Fix groups, in order

1. **G1-every-record-read-and-acted** (I01, I02): read every record's text through one call,
   read and act on each record independently, and add the agreement test that names which kinds
   carry text.
2. **G2-failures-said-not-fatal** (I03): widen `Guard`, catch `BadImageFormatException`, and add
   the application-level handler.
3. **G3-form-controls** (I04, I05): read-only controls stay focusable, REQUIRED reaches UI
   Automation, and Enter submits the password and response cards.
4. **G4-interop-hygiene** (I06, I07): the refresh rate of the window's own display, and the quad
   handles freed on every path.
