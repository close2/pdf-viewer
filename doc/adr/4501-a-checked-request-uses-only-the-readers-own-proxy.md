# 4501 — A checked request uses only the reader's own proxy, and asks before it does

Session 2530. Status: **accepted**, built. Context: `doc/questions/A1845` (option 3 of
`doc/questions/Q1845`); `doc/questions/A1755` and ADR 4436 (the address check); `CLAUDE.md`
principle 3.

## Context

ADR 4436 checks a document-chosen URL at the address it reaches, and pins the HTTP client to the
addresses it checked, with no proxy. A proxy resolves the host on its own side, so through one this
program would check an address nothing connects to. A reader whose network reaches the internet
only through a proxy could not submit a form, fetch an Annex O import or fetch a signature policy.
The owner chose option 3: a proxy only where this program's own settings name one, never from
`HTTP_PROXY`, `HTTPS_PROXY` or `ALL_PROXY`, with the question naming the proxy as the address
reached.

## Decision

1. **The setting is a reader's word, `--proxy http://host:port`** (`submit::reach::PROXY`), read by
   `ReaderWords::take` with the other words and stated by a host as `ReaderWord::Proxy`. Only
   `http` and `https` proxies are taken, since both name the target to the proxy and let it
   resolve the host. A SOCKS4 proxy takes an address, and would put a local lookup back under an
   unchecked request. `ureq::Proxy::new` parses it, and the question names its `host:port`, never
   its credentials. It is not written to a file or read from one at launch (`CLAUDE.md` section 2,
   as ADR 4191 argued for the other preferences).
2. **The window's `Submitter` holds it** (`Submitter::through`, `WindowState::proxied`). With none,
   every request is ADR 4436's: resolved here, checked, and pinned, with `proxy(None)` replacing the
   environment's proxy that `ureq`'s default configuration reads.
3. **With one, a submission, an import and a policy fetch are asked about every time**, before
   anything is sent (`TransmitError::Proxied`, `Reply::Ask`), at every level but `refuse`, as
   ADR 4436's question is. The question names the proxy as the address reached and says that the
   proxy's network decides where the name leads. An agreed request is sent again with
   `Reach::Proxied`, through that proxy and nothing else. A no ends a submission unanswered, as a no
   to a reserved address does.
4. **A revocation location never goes through the proxy.** A1845 names the three document-chosen
   requests, and A1755 refuses a revocation location at a reserved address without asking, because
   nobody reading a document can judge a certification authority's address. Through a proxy that
   refusal could not be made, so the fetch stays on the checked path.
5. **A trusted list's fetch is unchanged** (`submit::fetch_list`). Its URL is not a document's, and
   it still goes through whatever proxy the environment names.

## Consequences

A reader behind a proxy can submit, import and fetch a policy, at the price of one question each.
The environment can no longer route a document's request anywhere. `quorra-confined` takes the
word and sends nothing, as before. The preferences dialogue does not offer the proxy yet: it is a
launch word, as `--archive` is.

The tests are `crates/viewer-host/tests/submit_proxy.rs`. One starts the test binary again with
every proxy variable naming a listener, and finds the request at the server and nothing at that
listener. One finds a configured proxy named in the question, with nothing sent before the
answer, and the agreed request carried through the proxy's `CONNECT` by the host's name. One
finds that with no proxy configured the checked path names none. One sends a revocation fetch past
a configured proxy.
