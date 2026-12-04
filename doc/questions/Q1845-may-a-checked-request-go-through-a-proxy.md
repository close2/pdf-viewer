# Q1845 — May a request whose address was checked go through this machine's proxy?

Source: round 2521, building `doc/questions/A1755`; ADR 4436; CLAUDE.md principle 3.
Status: **open**. It is answered when `A1845-may-a-checked-request-go-through-a-proxy.md` exists
beside this file.

## Why it needs the owner

A1755 asks that a document-chosen URL be checked at the address the connection is made to. A
proxy (the `HTTP_PROXY`, `HTTPS_PROXY` and `ALL_PROXY` variables `ureq` reads) resolves the name on
its own side, so with one in effect this program connects to the proxy and never learns which
address the request reaches. Round 2521 therefore sends a form, an import and a signature-policy
fetch with no proxy. A reader whose network reaches the internet only through a proxy can no
longer send them. Trusted-list fetches are not document-chosen and still use a proxy.

## Options

1. **No proxy on the checked path** (built). The check holds whatever the environment says; a
   proxy-only network cannot submit.
2. **Use the proxy, and check only a literal address in the URL.** A name is then judged by the
   proxy's network rather than this machine's, and a name that resolves to a private address on
   the proxy's side is not caught.
3. **Use the proxy when the reader names one in this program's own settings** (not the
   environment), with the question naming the proxy as the address reached. *Recommended*: a
   reader who needs a proxy says so once, and a document still cannot choose where a request goes
   unasked.
