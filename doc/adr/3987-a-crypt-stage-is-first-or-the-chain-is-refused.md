# 3987 — A `/Crypt` stage is the first of its chain, or the chain is refused by name

Session 2354. Status: accepted. Context: review 2334, finding P04; ISO 32000-2 §7.4.10, §7.6.6;
ADR 3274 (the chain refusals), ADR 3283.

## Decision

§7.4.10: "The Crypt filter shall be the first filter in the Filter array entry." The reader found a
`/Crypt` stage anywhere in `/Filter` and decrypted the raw bytes as though it stood first, so
`[/FlateDecode /Crypt]` — which states "inflate, then decrypt" — had its compressed bytes decrypted
and the result handed to Flate, and a second `/Crypt` was ignored. A chain that breaks the sentence
has not said which bytes are ciphertext, so `chain_of` refuses it as
`MalformedChain::CryptNotFirst { index }`, the position of the first `/Crypt` past the start, beside
Table 5's other refusals; every decode of the stream answers `StreamRefusal::Chain` and the refusal
is recorded as `syntax/stream-data-undecodable`, as ADR 3274's are. `stream_filter` reads the
crypt filter's name from the first stage only. A repair — decrypting at the stated position — was
not taken: §7.6's decryption runs over the stream's bytes before any filter, and no clause says what
decrypting an intermediate stage's output under the object key would mean.
