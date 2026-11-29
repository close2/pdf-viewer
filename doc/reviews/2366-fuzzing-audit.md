# Review 2366 — fuzzing audited against what reads untrusted bytes

A read-only audit of main at `e686f9c17`, worked in the worktree `pdf-viewer-audit6`. Nothing was
built and nothing was run except `git` and `gh`. The question was principle 3's "fuzzing from the
first parser commit": does a target reach every reader of document, network or worker-wire bytes?
Does a harness fuzz the configuration the product runs? Do the seeds reach the rarer branches? Did
every crash become a test? Has any target rotted? The findings are in
`doc/reviews/2366-fuzzing-audit/findings.json`, in 2038's schema with severity, the failing test a
fix round writes first, and a fix group: 8 findings, 5 medium and 3 low.

## Not filed again

Reviews 2307 to 2346 were read for their fuzz findings, and those findings still stand where this
audit looked:

- **2307-S12**: the sandbox's reply parsers, the media worker's wire decoders, the transport, the
  sound wire, the font provider's request and the script wire.
- **2307-S13**: IPP, submit headers, WKT, TTC, `iso_8601`, the filters, ICC and `Type1::parse`.
  These are reached only through the whole-document targets. The ICC parse is reached at interpret
  time, through `ColourSpace::parse`, which this audit confirmed.
- **2318-X09**: XFA's array form, picture clauses, config and locale.
- **2346-Q12**: the fuzz wrapper's unlimited case.

The transport's frame decoding has gained `confined_stream` since S12 (ADR 3501).

## What reaches what

There are 53 targets. Each has its bin, its `doc/verify.md` invocation and a `fuzz/seeds.sh` arm,
which `tools/conformance/tests/fuzz_workspace.rs` holds.

| Area | Targets | Gap filed here |
|---|---|---|
| syntax, objects, structure, encryption, writer | `lexer`, `object`, `document`, `crypt`, `serialize`, `linearize`, `vfs_write` | limits not the product's (**Z05**) |
| a page's content, images, fonts in use | `page`, `jpeg_bands`, `ccitt`, `jbig2`, `jpx`, `sfnt`, `cmap`, `embed`, `shaping`, `find`, `cff_write`, `type1_write`, `jpx_write`, `meet` | ToUnicode (**Z01**) |
| what a reader opens beyond page one | none | page labels, outline, name trees (**Z04**) |
| forms | `variable_text`, `aform`, `forms_data`, `xfdf`, `fetched_import`, `xfa_merge`, `formcalc`, `formcalc_cascade`, `xfa_barcode` | rich text (**Z02**) |
| scripts | `script`, `script_wire` | — |
| metadata, fragments, media | `xmp`, `fragment`, `media_container`, `media_mp4`, `media_aac`, `media_h264`, `media_sound` | — |
| DER, CMS, keys, trust | `cms`, `x509`, `revocation`, `saml`, `trusted_list`, `policy_document`, `qc_statement`, `enveloped`, `rsa_private_key`, `ec_private_key`, `key_unwrap` | a signed *document*'s readers (**Z03**) |
| confined wires | `confined_wire`, `display_list`, `confined_stream`, `script_wire`, `media_sound` | vfs and transform brokers (**Z06**) |
| PDF/A survey, assembly operations | none | **Z08** |

`pdf-fuse`, `pdf-vfs-ffi`, `viewer-display-link` and `inherited-descriptors` read no document
bytes of their own. FUSE requests come from the kernel, and the ABI's bytes reach `pdf-vfs`.

## Harnesses against the product's budgets

- `jbig2` and `jpx` call `decode_here`, which skips the worker's clock. The function's own comment
  argues this deliberately (ADR 1447), so it is not filed.
- `script` runs under `Budget::FIELD_EVENT`, which is one of the product's two budgets.
- `trusted_list` and `saml` pass the product's `MAX_ENTRIES`.
- The syntax targets are the exception (**Z05**). Each lowers every `Limits` field by a factor of
  8 to 256 below the `Limits::DEFAULT` that every window opens with.

## Seeds

The documents come from `corpus-cache`, `doc/corpora` and pdf.js's test files, keeping one seed
per shape. Two branches have no seed: `cmap`'s needle `/CMap` misses ToUnicode streams (**Z01**),
and no seeder states `/RV` for a laid-out field (**Z02**). CI fuzzes from nothing, because the
corpus its comment calls committed is gitignored (**Z07**).

## Crashers

A Sonnet census of the ADRs and histories checked the claim against the tests. Every recorded crash
has a regression test that regenerates its input: `serialize` crash-3a47ca5d, `x509` crash-60910642,
the `page` long-string timeout, the tiling cell, the self-masking mask, `display_list`'s NaN, the
revocation ordering and the zune-jpeg DC overflow. The reproducers are kept nowhere tracked. The slow
units and the `jbig2` timeouts are triaged by hash in ADRs 1559, 1571, 1694 and 1746, which
deliberately take no test. This audit found nothing to file here.

## Rot

The fuzz workspace has its own tier 1 lines (`cargo fmt` and `cargo clippy` with
`--manifest-path fuzz/Cargo.toml`). CI builds every target on each push, and the last five
completed CI runs report the job green. The CI job is advisory, though, so a rotted build would
not turn a run red (**Z07**).

## Fix groups, in order

1. **G1-fuzz-document-readers**: Z05, Z01, Z04, Z02. These are the parser's own limits, then the
   document readers the viewer runs on every open.
2. **G2-fuzz-signed-documents**: Z03.
3. **G5-fuzz-archive-and-assembly**: Z08.
4. **G3-fuzz-wire**: Z06, together with 2307-S12.
5. **G4-fuzz-ci**: Z07.

## Not read

- The bodies of the 53 targets beyond what each calls and its limits.
- The seeders other than `seed_streams.py`'s needles.
- `trust::names` and `trust::policies` reach from `x509`, which Z03 leaves open.
- Whether `vfs_write`'s in-process worker crosses `pdf_vfs::wire`.
