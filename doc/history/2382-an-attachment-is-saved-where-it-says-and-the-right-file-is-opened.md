# 2382 — An attachment is saved where it says, beside nothing it overwrites, and the right file is opened

Round 2382, in the worktree `pdf-viewer-lane4`, on main at `795f3ddc6`. It fixed review 2378's
G1 and G2 (A01 to A06, A12), each by a test seen to fail first. ADRs 4031 to 4034.

- **A01, A03, A04, A12** (ADR 4031): `viewer_host::saving` is the one writer for a saved
  attachment and a saved update in every window — the `NativeWindow` default (gtk, qt, the FFI
  window and WinUI), `quorra` and `quorra-confined`. It writes with `create_new`, takes
  `name (n).ext` on a collision, never takes the open document, and checks the path's parent is
  the directory as canonicalised. `saving::file_name` is the one sanitiser, built on
  `pdf_transform::pattern::sanitise`, and `Named::embedded` uses it too. Windows gets a Mark of the
  Web, which was compiled for both Windows targets with `rustc --emit metadata`; macOS and Linux
  get no mark, and the module says so.
- **A02** (ADR 4032): a click's files cross as `Extraction::Activated`, which no host writes. The
  page's annotation files are rows of `Query::Attachments`. A person's `Command::Extract` asks
  `Operation::Extract`, in 2316-R07's shape. The two owner audit tests that pin a click's
  extraction pass unchanged, because the bytes still cross.
- **A05** (ADR 4034): a GoToE `/T` step with no `/R`, an unknown `/R`, or a chain past 32 steps is
  refused by name. The `/R /C` arm's `refused(b"GoToE")` returned `None`, so that action vanished.
  It now has its own sentence too.
- **A06** (ADR 4033): `/N` and a collection's `/D` are looked up by `attachment::named`, by tree
  key. The panel's keys are made distinct (`name (2)`).
- Q1342 (where a save lands) stays open. The location behaviour is today's.
- Left: G3 (A07 to A10) and G4 (A11). The Extract level's test
  (`a_persons_save_asks_the_level_for_extracting`) was written after its code, not seen to fail.

**Gates.** Over `-p pdf-model -p viewer-core -p viewer-host -p viewer-ui -p viewer-ffi -p
viewer-confined -p conformance`: fmt exit 0; clippy `-D warnings --all-targets` (with `viewer-gtk`
and `viewer-qt`) exit 0; nextest `--lib --bins --tests` under `xvfb-run -a` 5328 of 5329, the one
failure (`repair_census`, a lookup in `attachment::named`) then fixed and passing; the
manifest's difference is none; rustdoc `-D warnings --document-private-items` of the six exit 0;
`fuzz` `cargo check --bins` exit 0; `cargo test -p conformance` exit 0.
