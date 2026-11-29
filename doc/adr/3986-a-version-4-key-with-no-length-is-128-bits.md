# 3986 — A `/V` 4 key with no `/Length` anywhere is the row's 128 bits

Session 2354. Status: accepted. Context: review 2334, finding P02; ISO 32000-2 §7.6.2 Table 20,
§7.6.4.3.2 Algorithm 2 step (i), Table 25.

## Decision

Table 20's `/Length` is "(Optional; PDF 1.4; only if V is 2 or 3 …) … Default value: 40", and its
`/V` 4 row uses Algorithm 1 "with a file encryption key length of 128 bits". `crypt::key_length`
took the 40-bit default whatever `/V` said, so a `/V` 4 file whose crypt filter and dictionary both
omit `/Length` derived 5 bytes, failed Algorithm 6 under its own user password and asked for a
password it does not have (and under `AESV2` built a 10-byte key no AES accepts). The default is now
16 bytes at `/V` 4 and above and 5 below it. A stated length is read as before — the `/CF` entry's
first, then the dictionary's — because Table 25 makes a crypt filter's `/Length` required and the
file that omits it is malformed but not ambiguous: the row it is under states the length.

Not a repair: the row is the rule, and nothing the file states is replaced.
