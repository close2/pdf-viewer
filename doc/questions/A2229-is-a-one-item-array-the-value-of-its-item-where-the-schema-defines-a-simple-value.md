Status: complete
Given: 2026-12-10, in conversation — transcribed by the round
Owes: restate an XMP array containing exactly one simple item into that simple value (beside ADR 6029's bag/seq restatement) where the known schema defines a simple value, while continuing to refuse empty or multi-item arrays and the inverse scalar-to-array shape

> yes

Reading: Yes — unwrap an array of exactly one simple item into that simple value where the known schema defines a simple value (e.g. old Acrobat `<xapMM:VersionID><rdf:Seq><rdf:li>1</rdf:li></rdf:Seq></xapMM:VersionID>` -> `<xapMM:VersionID>1</xapMM:VersionID>`). There is no practical semantic downside, and it preserves the text value instead of forcing `--authorise metadata-property` to delete the property across 231 sources. Empty arrays, arrays of two or more items, and the inverse scalar-where-array/lang-alt-is-expected shape remain refused.
