# 4488 — Saved graphics states are a line of the resident account

Session 2528. Status: **accepted**. Context: review 2491's Q09, ADR 4485.

**The decision.** `GraphicsState::saved_bytes` is a saved copy's size plus what it owns:

- its dash array;
- its colour spaces' tables, from `ColourSpace::resident_bytes` and `Tints::resident_bytes`, which
  `pdf-colour` reports;
- its font label.

`q` charges that figure to the state-stacks line, and `Q` gives it back. A stream's run charges its
initial copy and any stack it begins with, and gives all of it back however the run ends. The line
is asked against the total at the loop's next check, within `CHECK_EVERY` operators.

**What it does not do.** It does not share the dash array or an `Indexed` table through an `Arc`,
which was Q09's proposed change. A `q` still copies them. The copy is now counted and refused by
name past the total. Sharing them changes `pdf_render::Stroke` and `pdf_colour::ColourSpace`, and
stays open.

**Costs.** One size sum per `q` and `Q`. A piece of a divided read that begins inside saved states
charges them as its own while it runs.
