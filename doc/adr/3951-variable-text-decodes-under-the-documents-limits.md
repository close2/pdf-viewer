# 3951 — Variable text decodes a font program under the document's limits

Session 2330. Status: **accepted**. Context: ADRs 2838, 3949; review 2307 finding S15;
ISO 32000-2 §9.9.2, §12.7.4.3.

## The decision

When `SubsetNames::name` moves a subset to the next tag, it restates each embedded program. Each
program is decoded under the document's own `Limits`, with the chain under one budget (ADR
3949), instead of under `Limits::default()`. A subset with no document behind it is a machine
font this module wrote, and only that one is decoded under the default limits. A program past the
bound is kept as it stands, as a program that does not decode always was. A damaged prefix is
kept as it stands too, as `decode_with_parms` kept it.

## The bound and where its number comes from

The bound is the host's own number, whatever `Document::open_with_limits` was given. This was the
one production use of `Limits::default()` in the crates that read a document, so a host's
tighter bound did not hold on this route.

## The cost

None. The test is `variable_text::tests::a_retagged_program_is_decoded_under_the_documents_limits`.
