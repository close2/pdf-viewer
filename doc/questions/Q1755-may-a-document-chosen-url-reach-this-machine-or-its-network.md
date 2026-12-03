# Q1755 — May a URL a document chose reach this machine's own services or its local network?

Source: review 2501, finding `2501-I02` (and `2501-I01` beside it); CLAUDE.md principle 3; A130,
ADR 1327.
Status: **open**. It is answered when
`A1755-may-a-document-chosen-url-reach-this-machine-or-its-network.md` exists beside this file.

## Why it needs the owner

`viewer_host::submit::check_url` checks that a URL is well formed before the TLS stack sees it.
It does not check where the URL points. Three things a document chooses go through it:

- a form submission's `/F` (§12.7.6.2);
- an Annex O `fdf=` import;
- the revocation locations in its signers' certificates (RFC 5280 sections 4.2.1.13 and 4.2.2.1).

Any of them may name `localhost`, `127.0.0.1`, `169.254.169.254` (a cloud machine's metadata
service) or a private-range address. The request then goes to a service on this machine or this
network, which a web browser calls server-side request forgery. At the `ask` level the person
sees the URL. At `warn` and `send` no URL is put to them, and a revocation location in a
certificate is not something a reader can judge anyway. Which hosts a document may make this
program contact is a decision about the reader's levels, so the owner makes it.

## Options

1. **Refuse them by name at every level.** Loopback, link-local, private and unspecified
   addresses are refused, both as literals and after resolution. A reader who really submits a
   form to a local server cannot, and the refusal says why.
2. **Ask about them separately, at every level but `refuse`.** This program contacts them only
   after a question that names the address class, even at `send`. *Recommended*: it keeps the
   reader's power to do it and takes the silent case away.
3. **Leave them as any other host.** The level decides, as it does today.
