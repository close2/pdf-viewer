# 4149 — A dropped file opens through open_chosen, and a dropped address is refused by name

Session 2428. Status: **accepted**. Context: review 2392 finding Q12; ADR 1275 (every path a person
names becomes bytes in `viewer_host::open_chosen`); `CLAUDE.md` principle 3 (TLS only for a
transmission a person allowed).

No window accepted a dropped file.

**Decision.** `viewer_host::dropped` is the one rule. A toolkit hands a drop over as a URI. A
`file:` URI whose authority is empty or `localhost` (RFC 8089) is decoded (RFC 3986 section 2.1) to its
absolute path. A bare absolute path is taken as it is. The path then waits in `Arrivals` and is read
by `open_chosen`, the same as a chosen or typed path. Anything else is refused with a sentence that
names it: an address with any other scheme, a `file:` URI naming another machine, a relative path,
or a path that does not decode as UTF-8. **This reader does not fetch a dropped URL.** A link
dragged out of a browser is a drop like any other, but fetching it would be a transmission nobody
allowed. A person who wants the document can save it and drop the file.

The Qt window overrides `dragEnterEvent` and `dropEvent` and hands each URL to the Rust side as
`QUrl::FullyEncoded` text. The GTK window has a `gtk4::DropTarget` for `gdk::FileList` and hands
over each file's URI from the main loop, not from inside the drop signal. `quorra` takes winit's
`DroppedFile` through `viewer_host::dropped_path`, which applies the same absolute-path rule.

**Evidence.** `dropping::tests` covers the rule. Qt: `window_checks` sends a real `QDragEnterEvent`
and `QDropEvent` offscreen. A web address is refused with "fetches nothing" and opens nothing, and
a file opens a second tab. With `dragEnterEvent` planted not to accept, the check failed with "a
dragged web address was not offered the drop". Rust-side: `reaches_every_edit::a_dropped_file_opens_and_a_dropped_address_is_refused`.
GTK: `chrome_tests::a_dropped_file_opens_and_a_dropped_address_is_refused`.
