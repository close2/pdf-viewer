# 3949 — A filter chain spends one budget

Session 2330. Status: **accepted**. Context: ADRs 0306, 0437, 3929; review 2307 finding S05;
ISO 32000-2 §7.3.8.2 Table 5, §7.4.

## The decision

`Limits::max_stream_len` bounds the bytes every stage of one `/Filter` chain emits, summed, and
not each stage's output alone. `pdf_syntax::filter::ChainBudget` runs each stage under what the
stages before it left and charges what it emits. A stage past the remainder answers
`FilterRefusal::TooLarge` naming the chain's bound, the number the caller set. The three chains
in `pdf-syntax` run through it: `Document::chain_over` (every stream and the image route),
`xref::decode_direct` (cross-reference streams) and the writer's partial decode in
`serialize.rs`. So does variable text's font program decode (ADR 3951).

## The bound and where its number comes from

The number is unchanged: the document's `max_stream_len`, 1 GiB by default. What changed is the
quantity. Table 5 has a chain's filters "specified in the order in which they are to be
applied", each stage's output the next one's input, so a chain of `n` expanding stages is `n` decodes. Charged per
stage, a chain could decode `n` times the bound, with `n` capped only by the 2^20 entries
`max_array_len` admits in `/Filter`. The review asked whether the bound should be the sum or the
largest stage. It is the sum, because the sum is the work. A conforming chain's earlier stages
are smaller than its last one, except where a stored or ASCII encoding adds a constant factor
(ASCIIHex at most 2, ASCII85 5/4, stored Flate about 1.0002), so a file the old bound admitted
with room to spare is admitted still. The encoded bytes are not charged. They are the file's own
and are already held, and the parser bounds `/Length` by the same number.

## The cost

A chain whose stages together pass the bound is refused, even where its last stage alone would
fit. At the default bound that takes more than a gibibyte of intermediate output, and no corpus
file was seen to come near it. The windowed (pumped) content route is not changed. It holds no
whole stage and makes no `TooLarge`, and its bound is the reader's over the concatenated output
(ADR 1809). Whether an intermediate stage can spend unbounded work under an output-bounded last
stage was not read. `pdf-archive`'s and `pdf-transform`'s own per-stage loops are not changed
yet. Each is a one-line move to `ChainBudget`, and they are the first things left.

The test is `crates/pdf-syntax/tests/filter_budgets.rs`.
