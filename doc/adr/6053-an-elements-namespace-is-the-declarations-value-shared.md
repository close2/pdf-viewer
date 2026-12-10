# 6053 — An element's namespace is its declaration's value, shared, never copied

Session 2731. Status: **accepted** and **built**. Context: XML Namespaces 1.0 section 6.2;
CLAUDE.md principle 3; review 2499 finding G06. Code: `crates/pdf-signature/src/xml.rs`
(`Element::namespace`, `Declarations`, `resolve`), `trusted_list/qualifications.rs`
(`Assertion::Unrecognised`), `policy_rules/ts_119_172_3.rs` (`ExtensionName`). Test:
`pdf-signature` `tests/hostile_xml.rs`.

## Context

`resolve` copied the namespace URI into every element twice, as `namespace` and as the formatted
`expanded`. A declaration is charged once to the entry budget and its URI's length is bounded
only by the input, so the bytes held were elements × 2 × URI length: a TS 119 172-2 policy a
signature stores (230 000-octet URI, 4 093 elements, under `MAX_POLICY_OCTETS`) held about
1.8 GiB, and a trusted list (1 MiB URI, 2^17 elements) about 256 GiB. Plant on the old reader:
both tests aborted at their counted ceilings (2 MiB and 64 MiB).

## Decision

1. **The binding holds the URI as an `Arc<str>` and each element shares it.** Section 6.2 makes
   an element's namespace the binding in scope: one value referred to, which is what the type now
   says. The empty namespace is one shared value per read.
2. **No expanded name is stored.** Comparisons are (namespace, local) (`Element::is`); the public
   `ExtensionName::Element` carries `namespace` and `local` borrowed from the tree, with `Text`
   for character data alone, and `Assertion::Unrecognised` the shared namespace and the local name,
   so a list of unrecognised criteria does not copy the URI per criterion either.
3. **No byte allowance is added.** With nothing copied per element, every string held is a
   substring of the input or shorter (an entity reference never expands past its own spelling),
   and each element's fixed cost is charged to the entry budget, so the bytes held are linear in
   the input. The review's allowance would bound a cost that no longer exists.

## Consequences

- New figures: the policy peaks at 0.93 MiB, the trusted list at 38 MiB (2^17 element records).
- `ExtensionName` and `Assertion` changed shape; `sentence()` still says `{namespace}local`.
- G07 (prefix lookup a linear scan) and G08 are separate findings and not taken here.
