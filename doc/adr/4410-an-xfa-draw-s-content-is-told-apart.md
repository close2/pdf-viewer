# 4410 — An XFA draw's content is told apart, and what is not measured is declined

Session 2517. Status: **accepted**, built. Context: review 2489-Z03; XFA 3.3 pages 276, 708,
1513–1514.

## Context

`Fixed::Other` lumped every draw content but `text` with the geometric figures, so a typed value,
rich text or an image took its minimum and drew nothing, said nowhere.

## Decision

`Fixed` names each content the `value` grammar lists: `Text` (with a `text/plain` `exData`),
`Typed` (`integer`, `decimal`, `float`, `date`, `time`, `dateTime`, `boolean`), `Rich`, `Image`,
`Figure` and `Unknown`. A typed value grows like text (page 1514). Rich text is declined by name
until chapter 27's reading reaches the layout; an image that does not fix both sizes is declined
(page 1513 sizes it to the image, which is unread); figures keep page 276's minimum.
