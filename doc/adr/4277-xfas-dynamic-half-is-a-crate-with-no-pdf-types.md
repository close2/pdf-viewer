# 4277 — XFA's dynamic half is a crate with no PDF types, `xfa-form`

Session 2460. Status: **accepted**. Context: `doc/questions/A1607` (the owner's decision, 2026-12-02),
A840 and A1122 (the dynamic half started), ADR 3917 (the merge's first slice), ADR 4107 (the template's
tree dropped after its read), ADR 3621 (a reader holding no document notes, its caller records),
`doc/todo/78`. It cites XFA 3.3, not a clause of ISO 32000-2, and moves no ledger row.

## The decision

The owner decided how the dynamic half is built (A1607): XFA 3.3's data binding and layout processor in
a crate of its own that names no PDF type, the packets' XML in and a neutral layout tree out, text
measured and fonts supplied by the host through an interface, the tree's conversion to this program's
display list kept in our crates, scripts changing data only through an explicit interface that
relayouts, the API marked unstable, a C ABI once it is stable. It replaces `doc/todo/78` section 4's
"a new crate, `xfa-layout`, over `pdf-model`", which put the layout above the PDF model and so made
every PDF type reachable from it.

**The crate is `xfa-form`**, not `xfa-layout`, because the layout is the last of what it holds: a
layout runs over the Form DOM, the Form DOM is the merge of the template and the data, and both are
read from the packets' XML. The name says the subject — XFA 3.3's form, from its packets to its pages —
the way `xfa-barcode` says its symbologies. One crate and not two (a reader and a layout) because
the merge and the layout share the template's containers and the Form DOM's nodes, which would
otherwise be a public API between two crates of an unstable design.

## What moved, and what stayed

`pdf_model::xfa`'s `xml`, `template`, `datasets`, `config`, `locale`, `canonical`, `picture` and
`merge` moved into `xfa-form` unchanged in behaviour, their 64 tests with them; `pdf-model` depends on
`xfa-form` and re-exports every type its callers named, so no caller outside `pdf-model` changed.
Three couplings to PDF were cut where they crossed:

- **Repair classes.** The template's reading noted `pdf_syntax::RepairClass`es; it now notes
  `template::Noted`, and `pdf_model::xfa` records each as its class at the packet's stream by an
  exhaustive match, so a reading added there is a class added here. The XML reader's
  `kept_reference` and the locale set's `unnamed` were already booleans.
- **The submit.** The template's `submit` and `execute` are read in `template::event`; turning a
  `submit` into §12.7.6.2's submit-form action (`FormBody`, Table 240's flags) stays in
  `pdf_model::xfa::submit::action`.
- **The packet errors.** `ResourceError` is `xfa_form::PacketError`, its "would not decode" stated as
  the host's failure to have the bytes out of their container, and `MAX_PACKET_BYTES` is the bound a
  host holds while it decodes.

XML 1.0's reference expansion (`unescape_noting`) is written once, in `xfa_form::xml`, and the XMP,
XFDF and rich-text readers of `pdf-model` call it there: two copies of the five entities would drift,
and the crate below is the one both can reach.

**What stayed in `pdf-model`, and why.** `calculate` and `validate` run the template's scripts and
validations against `Resource` (which names the `datasets` stream's `ObjectId`) and the view's commit
keys, and `validate` uses `calculate`'s levels; they are the scripts slice's, where A1607's "scripts
through data" interface is built and decides their boundary. `package` writes a submission from a
saved `Document`, `redaction` splices a document's packets, and `xfa.rs` finds the packets in the
catalog — each a PDF question.

## What "unstable" means

A reader learns it in two places: the crate's documentation opens with a *Stability* section saying
every public item may change between two commits, and its version stays below 1.0. It ends when the
layout covers XFA 3.3 chapter 8 and the conversion is measured on the launch path: an ADR then says
so, sets the version to 1.0, and starts the C ABI the owner asked for, as a crate of its own beside
`xfa-form` the way `pdf-vfs-ffi` stands beside `pdf-vfs`.

## The gate

`tools/conformance/tests/xfa_form_boundary.rs` reads `cargo tree`: no `pdf-*` package in
`xfa-form`'s normal graph, and `xfa-form` in `pdf-model`'s. Planted with `pdf-syntax` as a
dependency, it failed naming `pdf-syntax` and `pdf-pki`; unplanted, it passes.

## What this costs

The moved modules' items that `pdf-model` uses became `pub` where they were `pub(crate)`: the
template's containers and their fields, the datasets' binding and canonical forms, the XML tree. That
is a wider public surface than a stable crate would choose, and it is why the API is marked unstable:
the scripts slice, which is the largest user, decides what the stable surface is.
