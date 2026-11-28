# Q1176: May `as-if-printed`'s photograph answer every content-stream fault a page holds?

Asked by round 2320 (review 2320, findings 2320-L01, L02 and L03). This blocks nothing. Until it is
answered, each row below stays refused under every profile, as it is today.

## The situation

A694 item 1 let `as-if-printed` photograph a page at 2b and part 4 for the faults named then. Item 3
added: "we will just bake something into the pdf representing the state we currently show the pdf".
The photograph gate (`fenced::ROWS`) now covers nine content-stream rows. Four kinds of fault that sit
only on a page are outside it and refused by name under every profile:

- an inline image under `LZWDecode` or `Crypt` (ISO 19005-2 section 6.1.10);
- an `ri` operand ISO 32000-2 does not define (section 6.2.6), which §8.6.5.8 already draws as
  RelativeColorimetric;
- a composite font whose CMap is neither embedded nor predefined (section 6.2.11.3.3);
- an implementation limit exceeded inside a content stream (section 6.1.13), such as `q` nesting or
  a real past the limit.

The window draws every one of these pages.

## The options

1. **Widen the gate to these four**, under `page-as-image`, at 2b and part 4 only, as A694 item 1
   did for its faults. 2u and 2a keep the refusal.
2. Keep them refused, and say "the-fence" or "not-this-target" to the operator.

## Recommendation

Option 1. It is the stance's "if we can see it we archive it" and A694 item 3's sentence. The loss
is already named (`page-as-image`), is already stated on the font row's page, and needs no new
vocabulary. For `ri`, writing RelativeColorimetric under `content-as-drawn` is the more elegant
remedy and can come first.
