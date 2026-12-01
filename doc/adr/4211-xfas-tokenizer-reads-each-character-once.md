# 4211 — XFA's tokenizer reads each character once

Session 2444. Status: **accepted**. Continues ADR 4107, whose section 3 left two costs no change to the `xfa`
module had reached: `xmlparser`'s tokenizer, 43 % of `xfa_dhl_shipment`'s read, and the Flate decode, 24 %.
Context: `CLAUDE.md` principle 2 and its rule on the tension between 2 and 4; ADRs 4055, 4099, 4107. Cites
XML 1.0 (fifth edition) and Namespaces in XML 1.0 for what is accepted; nothing the read keeps or returns changed.

## 1. Where the tokenizer's time went

`xfa::merged` through `--only merge` of `crates/pdf-model/examples/xfa_merge_cost.rs`, release build of
`42794466a`, callgrind with `RAYON_NUM_THREADS=1`, millions of instructions, on `xfa_dhl_shipment`:
`xmlparser::Tokenizer::parse_next_impl` 113.1 inclusive, 77.8 of it its own — the character data and attribute
values, each character decoded from UTF-8, tested against XML 1.0 section 2.2's `Char`, then against a closure's
stop condition, and a text holding a `>` read again for `]]>`; `consume_qname` 17.7, a name a character at a
time; the reference expansion 12.3, a second pass over every text and value for a `&` most of them do not
hold; the names' table 15.9, of which SipHash 10.6. The template is 4.3 MB, 2.4 of it scripts and images as
character data, so the per-character cost is the whole of it. DHAT: the tokenizer allocates nothing; the
read's 92 764 allocations are the tree's, and are unchanged by everything below.

## 2. The cuts

Each is the instruction count of the same `--only merge` process on the four forms of ADR 4099 (dhl, imm1344e,
issue13679, bug1718740), from 262.4, 146.7, 140.7 and 88.0.

1. **The root element is read by a tokenizer of this module's**, `xfa/xml/tokens.rs`: each byte one lookup
   in a 256-entry table made for the construct being read (character data, an attribute value, a comment, a
   CDATA section, a processing instruction), and only the bytes it marks — the construct's delimiters, the C0
   controls, `0xEF` — take a branch. A token says whether it held a `&`, and a text without one is copied
   without the reference pass. The prolog stays `xmlparser`'s: a few hundred bytes, and its document type
   declaration grammar is most of that crate. → 222.5, 125.2, 123.1, 79.3 (−10 to −15 %).
2. **The scan as a slice iterator's `position`, and a name read once.** A loop over `get` paid a bound check
   a byte; a name was found, then split at its colon, then searched for a second colon. The table walk is now
   `position`, and one pass over a name notes its colons through a second table. → 201.4, 110.7, 111.0, 71.7.
3. **Names are looked for first among the 64 last handed out**, at a slot from the length and the first and
   last bytes, before the SipHash table: a packet spells a few names over and over. The table keeps its
   resistance to names built to collide, which swapping the hasher would have given up. → 199.5, 106.1,
   108.7, 68.6.
4. **An ASCII name start is decided without decoding it.** → 197.4, 104.4, 107.1, 67.4.

Tried and taken out: reading eight bytes at a time and falling to the table only in a word holding a marked
byte. The test cannot tell a tab, a line feed or a carriage return from the controls without costing what it
saves, and the scripts are indented lines: 201.4 → 204.6 on dhl, worse on all four.

**What is accepted is unchanged**, and two tests hold it: `the_tokens_are_xmlparsers` compares this tokenizer's
tokens with `xmlparser`'s on 42 packets — one of each construct, each malformation a section of XML 1.0 names —
and 300 more that put `Char`'s exclusions at every offset of a long run, and `every_damaged_packet_reads_as_xmlparser_reads_it`
on every packet with one byte taken out or replaced by one of fifteen delimiters, controls and letters, more
than five thousand. The leniencies are kept with the rest: a reference is not checked, a duplicate attribute
is not refused. Only the words of a refusal changed (`XmlError::Malformed`'s text).

## 3. Flate

The decode is the shared filter's, not this module's use of it: `decoded_packet` decodes each packet's stream
once (two calls on dhl, the template's and the datasets'), `inflate_buffer` starts at four times the encoded
length and grows once by `reserve_exact`, and of the 64.0 million instructions 46.5 are `zlib-rs`'s AVX2 inner
loop and 12.0 its Huffman table built 1 344 times — once a deflate block, the producer's choice of block size.
Nothing was cut there, and `pdf-syntax` is unchanged.

## 4. After

Nine processes each, release builds of `42794466a` and of the final source, interleaved, the file's pages
dropped before each (`dd iflag=nocache`), at a load of 2; the read, open and merge on the example's clock,
median ms, and the merge alone:

| document | instructions, millions | read + open + merge, ms | merge, ms |
|---|---|---|---|
| `xfa_dhl_shipment` | 262.4 → 197.4, −25 % | 60.1 → 50.6 | 54.4 → 46.5 |
| `xfa_filled_imm1344e` | 146.7 → 104.4, −29 % | 38.9 → 30.1 | 31.9 → 24.6 |
| `xfa_issue13679` | 140.7 → 107.1, −24 % | 38.4 → 31.1 | 35.4 → 28.9 |
| `xfa_bug1718740` | 88.0 → 67.4, −23 % | 29.3 → 24.3 | 23.1 → 18.7 |

The anonymous high-water is unchanged: DHAT's peak on dhl is 18 361 078 bytes before and after, and the
example's medians moved inside the 1.3 MiB bimodal spread ADR 4107 section 2 measured. On dhl the Flate decode
is now 32 % of the read and the tree's allocation and drop most of the rest of what this module owns.

## 5. The decision

XFA's packets are tokenized from the root element on by the module's own reader, held by test to `xmlparser`'s
acceptance; XMP and XFDF keep `xmlparser`, whose packets are small. The read stays off the launch path until a
page one reads it (ADR 4120), so no launch-gate band moves here.
