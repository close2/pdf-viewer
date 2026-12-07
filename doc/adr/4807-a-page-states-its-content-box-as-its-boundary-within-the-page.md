# 4807 — A page states its ContentBox as its boundary within the page

Session 2575. Status: **accepted**. Review 2572 finding 8.

## Context

Section 10.3.2: "The `ContentBox` attribute specifies the area of the page that contains imageable
content that must fit in the imageable area when printing or viewing. Specifying this attribute is
RECOMMENDED \[S3.1]", within the page (\[M3.11] to \[M3.14]); a box that breaks those "SHOULD be
ignored in favor of the default content box" (\[S3.3]), `0,0,Width,Height`.

The list knows what of the page can hold a mark: §14.11.2.1's boundary, the content clip the root
canvas already clips to. Nothing outside it is imageable.

## Decision

Every `FixedPage` states `ContentBox` (`write::content_box`): the content clip within the page, in
1/96 inch from the top left; and the default, written in the page's own `Width` and `Height`
numbers, where the clip covers the page or admits nothing of it. An extent is the far edge less
the origin in double precision, so the box meets \[M3.13] and \[M3.14] in that arithmetic.

## Consequences

For every page whose boundary is the page — every document stating no `/ViewClip` — the box is
the default, so nothing a consumer does changes. Where the boundary is smaller, a consumer that
fits content to its imageable area fits the content that can exist. A consumer computing in less
than double precision that found a box a unit in the last place too wide would take the default,
the page itself. Test: `package_parts.rs`
`a_page_states_its_content_box_as_its_boundary_within_the_page` (failed first: no box).
