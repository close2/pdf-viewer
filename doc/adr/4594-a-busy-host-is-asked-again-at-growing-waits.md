# 4594 — A busy host is asked again for a page row at growing waits, and a gone one is not

Session 2545. Status: **accepted**. Context: `viewer-gtk`'s `pages::bind`, ADR 1303; ISO 32000-2
§12.3.4; `CLAUDE.md` principle 2.

**The decision.** The host's answer for a page row is one of three: the row, `Busy` (the host is
held by a command) or `Gone` (the window's host has been dropped). `pages::bind` asks a busy host
again on the idle queue once, as ADR 1303 built it, and after that on a timeout that starts at one
frame (16 ms) and doubles to a ceiling of one second (`pages::wait_before`). A gone host is not
asked again.

**Why.** ADR 1303's retry re-queued itself on the idle queue for as long as the row had no answer.
The host is held only inside a command, and the idle queue runs after a command unwinds, so the
first retry is answered — but two cases never end: a host that is gone answered `None` forever,
and a command that runs a main loop of its own dispatches the idle queue while it still holds the
host. Either kept a processor at work for every row on the screen, for as long as the window lived
or the inner loop ran. Doubling to a ceiling costs a row about six wakeups to reach one a second,
and one a second after that; `pages.rs`'s test counts an hour of a host that never answers at about
3 600 wakeups.

**The ceiling is a choice.** A row whose host comes free is drawn within a second of it, and a
dozen rows on a screen wake the loop a dozen times a second while the host stays busy — nothing a
processor notices, and nothing a reader waits on in the case that matters, where the first retry
answers.
