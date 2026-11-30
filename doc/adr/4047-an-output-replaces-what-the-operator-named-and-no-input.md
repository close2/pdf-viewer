# 4047 — An output replaces what the operator named, and never an input or a file the document named

Session 2402. Status: **accepted**. Context: review 2397 findings C01 and C02; `doc/questions/A1413`;
RFC 0002 section 4.3; ADR 3812 (outputs staged and renamed at commit).

**C02.** No verb compared `-o` with an input, so `optimize in.pdf -o in.pdf`, `merge a.pdf b.pdf -o
a.pdf` and a second `merge *.pdf -o all.pdf` renamed the output over the input at exit 0. **C01.**
`attachments --save-all -o dir/` names each file by its `/UF`, so a document could name a file
like the input, a dotfile or another of its own attachments, and the rename replaced it.

**Decision** (the owner's option 1). `quorra-transform`'s file sinks hold a `Guard` read off the
command line once, in the broker, which the worker's own sinks pass through, so both routes
answer alike:

- An output whose file is an input — device and inode, so a hard link and a symbolic link count —
  is refused with `InvalidInput` unless `--replace-input` is given. It is asked when the output is
  opened and again just before it is put in place.
- Any other name the operator wrote replaces what stands there, as before. There is no `--force`:
  a flag typed on every run would be typed past the input guard as well.
- Where the `-o` pattern holds `%t` or `%l`, or is `dir/`, the document chooses the names
  (`Pattern::document_chooses`). A name a file already holds, or that an earlier output of the
  same pass took, is refused with `AlreadyExists`. At commit the staged file is put in place
  with `link(2)`, which fails with `EEXIST` rather than replace, so a file that appears during the
  pass is not lost either. A file system with no hard links gets a copy into a file created with
  `create_new`. This rule is checked before the input rule, because it is the stronger one: an
  attachment named like the input is that one file declined, not the operator's mistake.

**How a refusal becomes a status.** `Sinks::open` returns `std::io::Error`, so the kind carries
whose refusal it is, and `Refusal::exit` reads it in one place: `AlreadyExists` is 4 (refused by
name), `InvalidInput` is 1 (usage), and any other kind stays 2. `attachments` takes an
`AlreadyExists` from one file's sink as that file's refusal and goes on to the next, so a run with
some names taken exits 5 (ADR 4048). The kind survives the confined transport, which already
encodes it.

**Cost.** A second run of a `%t` or `%l` pattern into the same directory now refuses every name
the first run wrote. That is the rule as the owner stated it, and the refusal names each file.
`tests/verbs.rs`'s `restrictions_have_levels` saved twice into one directory, so its second save
now writes to a directory of its own.

**Evidence.** `tests/verbs.rs`: `a_name_the_document_chose_never_replaces_a_file` (before, no file
written: the confined broker's one-name-once rule ended the whole pass on the second `a.txt`,
which the in-process sinks had no rule for; after, exit 5, the input intact, both collisions
named) and `an_output_that_is_an_input_is_refused_unless_replace_input_is_given` (exit 0 with the
input replaced before; exit 1 after, and 0 under `--replace-input`).
