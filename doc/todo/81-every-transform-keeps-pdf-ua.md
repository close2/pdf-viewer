# 81 — Every operation of ours keeps a PDF/UA document PDF/UA, or says what it could not keep

Status: **section 4 steps 1 and 2 done** — the audit is `doc/reviews/2505-pdf-ua-through-our-operations-audit.md`, whose fix groups order the rest. Its G1 and G3 are built: every writer settles the claim in `pdf_model::pdfua` (ADR 4346), so none keeps a claim it did not show it kept, and the gate is `crates/pdf-transform/tests/pdf_ua_claim.rs` over hand-built part 1 and part 2 fixtures. G6 is built: `split`, `merge` and `pages` carry the packet and keep the claim where they meet the part, merge declares each source's language and settles different parts, mixed headings and a duplicated page as named losses (ADR 4357). G2 is built: an annotation the viewer's save or `attachments --to-page` adds is filed into the structure tree (ADR 4358). G5 is built: the archive keeps the claim where every rewrite is neutral to the part and the source meets it (ADR 4369), a photographed page takes the claim by name (ADR 4370), and an annotation it removes takes its structure with it (ADR 4371). G4 is built: a redaction writes a sequence it emptied as an artifact and prunes the structure that named it (ADR 4429), a `Figure` it takes in part keeps no description and takes the claim by name (ADR 4430, the owner's A1767), and the `/RO` overlay is a `Redaction` artifact (ADR 4431), so redaction keeps the claim where nothing is left unshown. Step 2's corpus gate is the same test file's `every_operation_over_the_pdf_ua_corpus_keeps_the_claim_or_names_the_loss`, over `tools/places.sh`'s `PDF_UA_SAMPLES`, each input and each kept output read by `pdfua::check` and by veraPDF (ADR 4581); what it found is ADRs 4577 to 4580 and 4582, and what it leaves is step 3's. Step 3 is under way: `update` carries the structure of the pages it inserts into the holder's tree and takes the structure of a page it removes out of it (ADRs 4601, 4602), a title or an attached file's description carries the language the person typed (ADR 4603), and the lossy image pass, attachment removal and ADR 4219's whole copy are operations of the walk (ADR 4604); ADR 4609 widens the check to the language, part 1's generic headings and attached files' names, and ADR 4610 lets the archive restate a one-item unordered array its schema defines as ordered rather than refuse, and ADR 4642 reads part 1's table, list and table of contents nesting as ISO 32000-1's Tables 333, 336 and 337 describe it; ADR 4650 reads the font rules a font's dictionaries decide, through the reading `pdf-archive` shares in `pdf_font::stated` (ADR 4649), leaving the rules a content walk decides and the `Supplement` (`doc/questions/A2010`: left unread until the PDF/UA working group says whether pdf-issues #77 reaches it); and ADR 4651 reads a table's grid, cells that intersect or span past the table in both parts and part 2's regular rows and row groups; ADR 4687 reads what the page shows — every mark tagged or an artifact and never both, and the font rules a content stream decides — through a survey the interpreter's ledger keeps (ADR 4685) and program readings `pdf-archive` shares (`pdf_font::shown`, ADR 4686), ADR 4688 asks a `Figure` for a description and a part 1 `Formula` for `/Alt`, and ADR 4689 has the viewer's save name an appearance font it did not embed; ADR 4765 has the viewer's save ask each added annotation what its part asks of it, ADR 4766 reads part 2's structure type rules (section 8.2.5) and part 1's notes (7.9), and ADR 4767 the optional content configurations (7.10, 8.7) and part 2's structure destinations (8.8). ADR 4821 has the viewer's attach state `/AFRelationship` on a page's file, as `attachments --to-page` does, through one writer; ADRs 4822, 4823 and 4824 read part 2's table headers (8.2.5.26), vertical metrics (8.4.5.6) and rich text against `/Contents` (8.9.2.3), the last asked by the viewer's save too. ADRs 4861 to 4865 read the identification's required prefix and part 2's revision (clause 5), XFA (7.15, 8.10.1) and one widget per `Form` (8.10.1), a form `XObject`'s incorporation and part 1's reference `XObject`s (7.20, §14.7.5.2), `/P`'s tenth bit (7.16) and a part 1 `Figure`'s empty `/Alt` (7.3); ADR 4866 says why each other input veraPDF alone fails stays. ADR 4885 holds Table 5 to Annex L's Table L.2 under pdf-issues #83 and #440 and tests every row from the data, ADR 4886 reads ISO 32000-1 14.8.4.2's grouping and root sentences for part 1 and says why no containment table binds it, and ADR 4887 reads the last two font readings, the `cmap` paragraphs and the glyph-name exemption, through `pdf_font::shown`; ADR 4888 keeps one child under the root where a part 1 merge or a filed annotation would have written two. A note or field value a person types states their language where the document claims the part: ADR 4941 files it, ADR 4957 carries the host's statement, and ADR 5125 asks the person once, at the first save that would state one, offering the platform's input locale (the owner's A2092), the tag held to BCP 47's grammar (ADR 5126). Asked by the owner on 2026-12-03: "verify that all our operations (file
merge, split,...) correctly handle pdf-ua".
Priority: the 30 band's capability work, taken by the next free building lane after the work owed
by owner answers; questions never block it.
Inputs: ISO 14289-1 (`doc/ISO-14289-1-2014-sponsored.pdf`) and ISO 14289-2
(`doc/ISO-14289-2-2024-sponsored.pdf`); ISO 32000-2 §14.7 (logical structure), §14.8 (tagged PDF),
§14.9 (accessibility support); `crates/pdf-transform/src/structure*` (the structure tree carried
into a derived document); RFC 0002 (the transform suite); veraPDF's PDF/UA profiles, under
`tools/places.sh`'s veraPDF root, as evidence about our reading, never as the definition.

## What is asked

A PDF/UA file carries a promise that a person relying on assistive technology can read it. Every
operation this program performs on a document either keeps that promise in its output or removes
the claim and states, by name, what it could not keep. It never writes a file that still claims
PDF/UA while no longer meeting it. That third outcome is the defect this item exists to rule out,
and it is the same rule PDF/A conversion follows: an elegant remedy first, else a stated loss.

## 1. The operations

Each one is read against both parts. "Operation" means every verb a host or `quorra-transform`
offers on an existing document, including at least:

- merge;
- split;
- page extraction, reordering, rotation and deletion;
- optimise, and the lossy image pass;
- redaction (A834: physical removal);
- the form subset;
- attachments added or removed;
- document information edits;
- the incremental update a reader's edit writes (annotations added, fields filled), and the fresh
  copy of ADR 4219 — a filled field whose `/DA` font is one of the fourteen named alone is given the
  shipped face as its program and keeps the claim (`doc/questions/A2096`, ADR 5118); any other
  unembedded `/DA` font the value is shown in removes it by name (ADR 4989);
- archival conversion (PDF/A) of a PDF/UA input;
- the Windows print tool's output where it writes a PDF (RFC 0017).

`crates/pdf-transform/src/tool.rs` is the list to start from. A verb missing from the list above is
added, not skipped.

## 2. What each is checked for

The requirement list comes from each part's own clauses, not from a checker's rule list. It
includes at least:

- **The identification:** XMP `pdfuaid:part` (and part 2's `pdfuaid:rev`) carried only while the
  output meets that part; otherwise removed, with the removal reported.
- **The tree:** `/MarkInfo /Marked`, `/StructTreeRoot` and the parent tree renumbered for the
  output (§14.7.5.4), `/StructParent(s)` on pages, annotations and XObjects; `/IDTree` entries kept
  unique across merged inputs; `/RoleMap` and, for part 2, the namespaces and their role maps.
- **Part 2's single root:** a merge yields one `Document` root, not two.
- **Headings:** heading order across the joined documents (part 1's numbered headings, part 2's
  rules).
- **Removal:** what a split or a redaction removes leaves no structure element pointing at
  content that is gone, and no orphaned content outside the tree that is not an artifact.
- **Alternate descriptions:** `/Alt`, `/ActualText` and `/E` survive the image pass and the
  optimiser.
- **Document-level entries:** `/Lang`, `dc:title` and `/ViewerPreferences /DisplayDocTitle`; when
  merge brings several titles and languages, which one the output takes is decided and argued.
- **Annotations and fields:** `/Tabs /S` on pages; annotations, links and widgets kept inside the
  tree with their `/Contents` or `/TU`.
- **Associated files:** `/AF`, which part 2 relies on.

## 3. How it is proven

- **A corpus of PDF/UA inputs.**
  - Sources: the PDF Association's PDF/UA reference suite and the Matterhorn Protocol's examples,
    where their licences allow. The owner is asked by a Q file for any that need buying.
  - Each input is first validated as PDF/UA by our own reading and by veraPDF.
- **A gate.** For every operation in section 1 and every input:
  - either the output keeps the identification and meets the part, read by our own check and
    confirmed by veraPDF;
  - or the output drops the identification and the operation reports the named loss.
  - A third outcome fails the gate.
- **Ledger rows.** Each clause this touches leaves its ledger row non-`unreviewed`.

## 4. Order

1. A read-only audit round: each operation against section 2, findings filed per operation, with
   the tests that would show each one.
2. The gate and its corpus.
3. Fix rounds per operation, merge and split first, because they move structure the most.
