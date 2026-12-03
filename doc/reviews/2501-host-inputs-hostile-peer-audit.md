# Review 2501 — the host's own inputs, audited for what a hostile peer can make the viewer do

2026-12-03. A read-only audit of what the viewer process takes from outside the document:

- a dropped file and its name, and a path typed or named on the command line;
- a URL fragment (Annex O) and its parameters;
- the preferences the reader sets;
- network replies (revocation fetches, and the trusted-list refresh beside them);
- opens forwarded from another process;
- the C ABI's inputs (`viewer-ffi`, `quorra.h`);
- the names all of these carry, as the terminal and the window's widgets show them.

It audits main at `98f9b4f7e`, and was worked in the worktree `pdf-viewer-audit`. Nothing was
built or run. Each finding is evidence from reading the code, and each names the failing test a fix
round writes first.

Findings:
[`2501-host-inputs-hostile-peer-audit/findings.json`](2501-host-inputs-hostile-peer-audit/findings.json),
`2501-I01` to `I11`: 3 medium, 8 low. No finding is high: nothing found lets a peer make the
viewer act without the person, reach a shell, or turn on a port.

## The question

CLAUDE.md principle 3 treats a server, a file name and a C caller as untrusted as a document, and
says every port is off by default and turned on by a host, never by a document. Read as a hostile
peer would: a file name, a URL, a preferences file another program wrote, a network reply, a C
caller and a compromised worker. Is every length and count bounded before use? Is every name
escaped before it is shown and cleaned before it becomes a path? Are network replies bounded in
size, time and redirects? Does the ABI refuse nulls, bad UTF-8 and out-of-range values without
undefined behaviour or a panic? Can a forwarded open make a running window act? Can a document
turn on a port?

## What holds

- **No forwarded open exists.** No input path forwards an open to a running window. The GTK
  binary's `Application` is `NON_UNIQUE` (`quorra-gtk.rs:155`), and its action groups are inserted on
  widgets (`window.rs:493`, `restrictions.rs:22`), which GIO does not export on the session bus.
  A peer's `org.gtk.Application.Activate` finds `opening` already taken (`quorra-gtk.rs:161-165`)
  and does nothing. Qt and winit register nothing.
- **The preferences come from no file.** `preferences.rs` reads none and writes none (its module
  comment, ADR 4191). `document_memo` refuses an overflowing value (`policy.rs:2147-2159`). The
  author's line feed is 2470-V10.
- **Network replies are bounded.** `submit::agent` sets `max_redirects(0)` and one minute in all
  (`submit.rs:211-215`), `answered` reads at most 64 MiB (`:191-198`), and a `Location` is
  reported, not followed. The trusted-list refresh fetches sequentially within `MAX_FETCHES` = 256
  (`refresh.rs:56`). It stores only authenticated lists, under `stored_name`'s percent-encoded
  names, and writes them only after `is_one_component` (`trusted_list_fetch.rs:252-290`).
- **Dropped URLs are refused.** A dropped URL is refused by name, and so is a `file:` URI with a
  remote authority (`dropping.rs:27-96`). Only the Windows path spelling slips through (I06).
- **Embedded file names are cleaned.** `saving::file_name` (`saving.rs:72-112`) refuses or cleans
  separators, network shares, drives, devices and leading dots. Only Bidi_Control survives (I04).
- **No fragment parameter widens anything.** No parameter turns on a port, a script or a
  permission. `fdf=` goes through the `Submissions` or `ImportedData` level and the import
  directory fence. `nameddest=` lookups are depth-bounded. Parsing has no unwrap or index the
  text controls.
- **The C ABI is safe on the usual hostile inputs.** Every pointer is null-checked before use
  (408 functions, by census), every enumeration goes through `from_code`, and no entry point takes
  a callback. The release profile's `panic = "abort"` makes a panic an abort, not undefined
  behaviour. The WinUI host marshals every `bool` as `U1`.
- **A URI handed to `xdg-open` is one argument.** It goes after the scheme allow-list, with no
  shell (`policy.rs:1578-1619`).

## The findings

| id | severity | what |
|---|---|---|
| I01 | medium | A revocation fetch starts one thread per location, with no cap and no deduplication across certificates. A document of 1 024 signatures makes thousands of requests, each holding up to 64 MiB for a minute. |
| I02 | low | Document-chosen URLs (revocation, `fdf=`, submission) can name loopback, link-local or private hosts. Asked as Q1755. |
| I03 | medium | viewer-gtk's `say` and quorra's note printing do not use the shared escape that viewer-qt uses. A /URI, /F, /T, /Name or certificate URL, or a file name, reaches the terminal raw. |
| I04 | low | Bidi_Control characters survive into window titles (from /Title) and into a saved attachment's file name (`pattern::sanitise`). |
| I05 | low | A signed revision's tab path is built from the signature's /Name with only `/` replaced. On Windows `\` climbs directories, and NUL and length are unchecked. |
| I06 | low | On Windows a UNC path, or `file:////server/...`, is accepted as a drop, although `file://server/...` is refused. |
| I07 | low | Fragment parameters have no count cap. Highlights cost device quads on every frame, and search words cost one page scan each per step. |
| I08 | low | A negative fragment zoom is dropped silently, and huge `viewrect` or `zoom` coordinates overflow to infinity. |
| I09 | medium | The ABI reserves `Vec::with_capacity(count)` before refusing, so `SIZE_MAX` aborts. `from_raw_parts` lengths are not checked against `isize::MAX`. Text has no length cap. |
| I10 | low | The session ABI's scroll, zoom, scale, pointer and colour floats are not checked for finiteness, though the window ABI's are. |
| I11 | low | Eight more ABI text parameters are read with `to_string_lossy`. Two error paths contradict the header's ownership rule. |

The most serious kind, what a peer can do without the person acting, is narrow. At open, I04's
title shows a /Title's bidi override, and a fragment a launching program wrote applies (I07,
I08). Everything else follows a key press or a click. I01's fan-out follows one key press at
`warn` or `send`, and I03's terminal write follows one click on a link at the default level.

## The brief's list, item by item

- **Dropped files** (`dropping.rs`, read whole; GTK `annotating.rs:195-238`; Qt
  `window.cpp:3224-3243`; quorra `arrivals.rs`, read whole). I06, plus I03 for the refusal
  sentence. Qt's busy drop is 2473-W09, and the confined window's drop is 2473-W05.
- **Fragments** (`fragment.rs:120-190`; `fragments.rs:136-186`, read; the rest by census). I07
  and I08. The fragment's text in notes is part of I03's class.
- **Command line** (`arguments.rs:173-312`; `documents.rs:487-500`, read). No finding. Every
  number is parsed or refused, and `--page` is refused at zero. `--proxy-pages` takes any
  `usize`, which is the person's own number.
- **Preferences** (`preferences.rs`, read). No file, so no finding.
- **Revocation fetches and their replies** (`revocation_fetch.rs`, read whole; `requests.rs:445-526`;
  `submit.rs:30-237`, `:850-890`; `wanted.rs:86-123`, `:249-310`; `notes.rs:965-1040`). I01 and
  I02. Parsing the material is 2499's subject and its budget is 2313-S03.
- **Forwarded opens.** None exist (see "What holds").
- **The C ABI** (by a Sonnet census of all 408 extern functions; `commands.rs:65-79`, `:202-213`,
  `:339-357` and `host.rs:495-535` re-read here). I09, I10 and I11. 2313-S10, S11, S12 and
  2470-V09 are not re-filed.
- **Toolkit callbacks.** The Qt bridge's numeric callbacks were listed (`bridge.rs:800-1300`).
  They come from this program's own C++, so they are not a hostile peer, and they were not swept.
- **The worker's answers as the host reads them.** 2385 and 2466 cover them, and they were not
  re-read.
- **Ports a document can turn on.** None found. Every level (`Submissions`, `ImportedData`,
  `LaunchedDocuments`, scripts, media, machine fonts) is set by the window, the command line or
  an environment variable the person sets, never by a fragment or a document.

## Read and not read

Read here, at the ranges named above: `dropping.rs`, `arrivals.rs`, `revocation_fetch.rs`,
`preferences.rs`, `quorra-gtk.rs:140-175`, `commands.rs` (GTK, 35-100), `restrictions.rs` (GTK),
`submit.rs` (bounds, fetch, agent), `trusted_list_fetch.rs:140-295`, `refresh.rs:380-460`,
`authentication.rs:184-208`, `documents.rs:487-550`, `saving.rs:72-112`, `pattern.rs:314-328`,
`policy.rs:1560-1625` and `:1719-1724`, `launched.rs:255-270`, `signed_revision.rs:34-90`,
`native_window.rs:686-717`, `untrusted.rs:1-40`, and the ABI ranges above.

Three Sonnet censuses were run: the ABI's 408 entry points, the fragment's flow, and every print
or title site against the escape. Each lead filed here was re-read at its lines, except where a
finding's `source` says "from the census". Not read: the WinUI host beyond its `bool` marshalling,
the Qt C++ callbacks' values, the about 200 one-line ABI accessors (census by script only), the
document-side launch resolution (2497, 2307), and the worker protocols (2385, 2466).

## Fix groups, in order

1. **G1-host-escape** (I03, I04): one choke point, `untrusted::said`, for every window's `say`,
   for quorra's notes, for URI and launch sentences, and for titles. Also `saving::file_name`
   takes the Bidi_Control set. This is the cheapest group with the widest reach, and it
   completes ADR 4040.
2. **G2-network-fetches** (I01, then I02 after A1755): deduplicate the revocation locations, cap
   them, and fetch them on one thread, as the trusted-list refresh does. Then the host-class
   check, whichever way the owner answers.
3. **G5-abi-boundary** (I09, I10, I11): `caller_slice`, `try_reserve`, finiteness at the core,
   `owned_text` everywhere, and ownership as the header says.
4. **G3-names-and-paths** (I05, I06): `saving::file_name` for the signed revision's name, and
   refusing UNC paths on drop.
5. **G4-fragment-bounds** (I07, I08): per-kind caps with one note, and coordinates clamped to the
   page box.

## Questions

Q1755: should a document-chosen URL that names loopback, link-local or a private network be
refused, asked about separately, or treated like any other host?
