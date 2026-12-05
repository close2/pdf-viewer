# 4556 — A checked request's lookup is under the request's ceiling

Session 2539. Status: **accepted**, built. Context: ADR 4436 (whose consequence "the resolution
runs on the request's thread ... outside `TIMEOUT`" this replaces); `viewer_host::submit::TIMEOUT`.

## Context

`reach::resolve` called the resolver on the request's thread, and `ureq`'s `timeout_global`
started only at the call that followed. A resolver that never answers held the reader's
submission, import or policy fetch past the minute `TIMEOUT` promises, bounded only by the system
resolver's own retries, which this program does not set.

## Decision

1. **A lookup thread with a deadline**, not a resolver with one. `std`'s `ToSocketAddrs` and the
   system's `getaddrinfo` take no deadline; a resolver of our own (a DNS client) would bypass
   `/etc/hosts`, `nsswitch` and the machine's resolver configuration, which is the reader's, and
   would be a new dependency on the network path. So `reach::resolve` runs the lookup on a thread
   and waits on a channel for at most the time given.
2. **One deadline for both halves.** `checked_agent` gives the lookup `TIMEOUT` and the agent what
   the lookup left of it (`TIMEOUT.saturating_sub(elapsed)`), so the request's whole life is the
   one minute `TIMEOUT` names. Its documentation now says "from the lookup".
3. **An expired lookup** is `Unresolved::Expired`, reported as `TransmitError::Unresolved` with the
   sentence "the resolver gave no answer in 60 s, the whole of this request's ceiling, so nothing
   was sent". Nothing is sent and nothing is asked: there is no address to ask about.
4. A literal address asks no resolver and starts no thread.
5. The seam a test resolves through is now `Arc<reach::Lookup>` (`reach::system()` for the
   system's), because a lookup that may outlive the request cannot borrow from it.

## Consequences

- An expired lookup's thread is left to end when the resolver gives up, with nobody reading its
  answer: one parked thread per expired request, for the resolver's own retry time. That is the
  price of not owning the resolver, and it is bounded by the machine's configuration.
- Tested: `reach::tests::a_resolver_that_never_answers_expires_at_the_deadline` (a lookup that
  sleeps ten minutes, a ceiling of 200 ms) and `a_literal_address_asks_no_resolver`.
