# 4051 — An embedded file is addressed by its place, not its name

Session 2403. Status: **accepted**. Context: review 2395 findings F01, F05 and F11; the owner's
answer A1404; RFC 0003 section 4.

`attachments/` lists every home of an embedded file — the name tree, `/AF`, and §12.5.6.15
annotations — and a file's document name is its tree key or its `/UF`, which two files may share.
The listing made the names unique (`photo.jpg`, `photo.jpg~2`) and then asked the worker by the
*shared* name, whose lookup took the first file whose key or `/UF` matched: `photo.jpg~2` read the
other file's bytes, and deleting it removed a different tree entry and reported success.

**The question is now the file's place in the worker's own inventory** (`Query::ExtractAttachment
{ ordinal }`, `Query::Detach { ordinal }`; `pdf_transform::attachments::Action::SaveAt` and
`RemoveAt`). The place is an identity for one generation's bytes, which is the only lifetime a
query has, and the listing that produced the name holds it. A removal takes out the tree entry
whose key is the file's name and whose specification reaches the same stream (`Arc::ptr_eq`, the
identity `every_home` already rests on); a file whose only home is an annotation or `/AF` is
refused by name (`Refusal::NotInTheTree`), never answered by removing something else. Tree keys are
compared as text, so a key written in UTF-16BE matches its name spelled in PDFDocEncoding.

A document's own name is listed in printable UTF-8 (A1404): `path::components` refuses a
separator, `.`, `..`, and every character `untrusted::escaped` names, and `safe_name` replaces a
bidirectional control with `_` so that no listing reads in an order its bytes do not have. The
unique names are kept in a set with a next suffix per name, so four thousand files named `x` cost
four thousand lookups rather than the cube of it.

Cost: `Action::Save` and `Action::Remove` by name stay for the command line, whose user typed a
name; the face that showed a listing is the one that has a place to give.
