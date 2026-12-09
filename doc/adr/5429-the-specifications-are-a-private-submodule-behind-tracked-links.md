# ADR 5429 — The specifications are a private submodule, behind tracked links

Status: accepted, 2026-12-09. Session 2653, a host round. Supersedes ADR 0187's mechanism — the
encrypted `doc/specifications.zip` — and keeps its reason.
Context: ADR 0187 (the specifications leave the repository in the clear), ADR 1152 (ISO 32000-1
joined the archive), `doc/questions/A16` and `A51` (the bought standards), NOTICE section 3.

## Context

ADR 0187's reason stands unchanged: the specifications this project is written against are free
to obtain and not free to redistribute, so a clone of this repository may not carry them. Its
mechanism was an archive tracked in the tree, encrypted with a password the owner granted, which
made a clone hold the bytes and need a permission to read them. The owner asked on 2026-12-09
for them to move to a separate private repository added as a submodule, so that a clone holds no
bytes at all and the zip can be removed from the whole history; "leaving symlinks into the
sub-repository is fine". The orchestrator created `close2/quorra-pdf-specs` (private) holding the
archive's 32 files unchanged byte for byte — 16 PDFs at its root, their 16 Markdown conversions
under `md/` — and a read-only deploy key on it, whose private half is this repository's Actions
secret `SPECS_DEPLOY_KEY`.

## Decision

- **`doc/specs` is a submodule** at `https://github.com/close2/quorra-pdf-specs.git`, pinned like
  every other, not shallow: one commit, so nothing is saved and a pinned commit is never out of
  reach. **`update = none`** in `.gitmodules`: a plain `git submodule update --init`, a `git clone
  --recurse-submodules` and CI's `actions/checkout` with `submodules: true` all skip it rather than
  ask for it without a credential and fail the whole step — measured on git 2.47 with the command
  line `actions/checkout` runs (`--init --force --depth=1 --recursive`): skipped, and
  `--checkout doc/specs` then fetches it. A developer with access runs
  `git submodule update --init --checkout doc/specs` once.
- **Tracked symlinks, one per document**: `doc/<name>.pdf -> specs/<name>.pdf` and
  `doc/md/<name>.md -> ../specs/md/<name>.md`, relative, so every path the code, the tests and the
  citation checker read stays as it is, and no code changed. The owner allowed links; they are
  chosen over moving every reader to `doc/specs/` because the paths are named in hundreds of
  places and an edit to each would be churn with no reader gaining anything.
- **`doc/md` is a directory of links, not one link to `specs/md`.** The main checkout's `doc/md/`
  holds 37 more entries — conversions of bought or otherwise local-only texts (ETSI, ICC, ITU-T,
  RFCs, ISO/IEC 15444) — and a single link would have hidden every one of them. `.gitignore` says
  `/doc/md/*` and `/doc/*.pdf`: the entries are ignored, the directory is not, and a tracked link
  is never ignored, so the 32 links win over both patterns.
- **The other local-only documents stay off every tree**, the private one included. Whether a
  bought standard (A16, A51) or a text whose licence permits one reader may be copied into a
  repository other people can be given access to is a licence question, and the owner's.
- **CI** checks the submodule's pinned commit out with `actions/checkout` (`repository`, `ref` the
  gitlink's commit, `ssh-key`), which holds GitHub's host keys itself, and a step before it reads
  `SPECS_DEPLOY_KEY` through the environment and stops with one sentence when it is unset. **A pull
  request from a fork cannot run the test job**: a fork receives no secrets, as it received no
  `SPEC_ZIP_PASSWORD` before; the jobs that do not read the specifications are unaffected.
- **A lane worktree links `doc/specs` to the main checkout's**, as it links every submodule
  (`tools/worktree.sh`, `tools/batch.sh`, gitlink guarded), and links each local-only document and
  conversion from the main checkout one by one, leaving the tracked links as committed;
  `tests/batch.rs` holds that.

## Consequences

- A clone carries a URL, a commit and 32 links. The zip, and with it the password file and the
  `SPEC_ZIP_PASSWORD` secret, have no reader left; the zip's removal from history is the owner's.
- A fresh clone without access to the private repository builds and runs the program and has 32
  dangling links: the gates that read a specification fail loudly, as ADR 0187 decided they should.
- Changing a specification is a commit in the private repository and a gitlink bump here, never a
  rebuilt archive and a hash round trip.
