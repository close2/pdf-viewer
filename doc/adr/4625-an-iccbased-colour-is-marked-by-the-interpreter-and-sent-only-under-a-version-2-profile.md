# 4625 — An `ICCBased` colour is marked by the interpreter, and sent only under a version 2 profile

Session 2549. Status: **accepted**. Builds ADR 4619 under ADR 4618; refines ADR 4618 point 3's
version rule. ISO 32000-2 §8.6.5.5, §8.6.5.9, §8.6.7, §10.5, §11.3; ECMA-388 (first edition)
sections 15.1.8 and 15.2.

## Context

ADR 4618 point 2 lists the conditions under which nothing but the profile's own transform stands
between an `ICCBased` colour's values and the page. The interpreter is the one place that knows all
of them at once: the selection's source (`content::colour::SolidSource::Icc`), the constant alpha,
the blend mode, the soft mask, the §10.5 transfer function and §8.6.7 overprint in force, the
rendering intent and black point setting, and the space the colour is composited into. ADR 4618
point 3 said a profile's version may be "2.x or 4.0", and quoted [M8.58] for it — but [M8.58] reads
"Producers MUST restrict associated ICC profiles to conform to the requirements of the older ICC
Color Profile specification, ICC.1:2001-04, when consumer support of the newer ISO version cannot be
ascertained", and ICC.1:2001-04 is version 2. A print job cannot ascertain the consumer's support.

## Decision

1. **The interpreter marks, under `Purpose::Print` alone.** Every solid fill and stroke, glyph fills
   and strokes included, goes through `Interpreter::draw_painted_mark`; under print it pushes a
   `pdf_render::ColourMark` (the path's `Arc`, the transform, fill or stroke, the colour painted, the
   components and the profile's bytes) where the source is `ICCBased` and: the colour's alpha is 1,
   the blend is `Normal`, no soft mask is in force or being drawn, no transfer function rides on the
   mark, the operation's overprint parameter is off, the rendering is Table 51's initial intent with
   §8.6.5.9's `Default` compensation (`Rendering::compensating`, the oracle's default), the page
   composites on the device's components with no §11.7.2 `ICCBased` CMYK group, and the profile's
   range is the unit interval. Each `ICCBased` colour that fails one is counted by its first failing
   reason in `pdf_render::ColoursInSrgb`. A page drawn for the screen pays one comparison a mark.
2. **The profile's bytes ride on the parsed profile** (`icc::Profile::with_source`), shared with
   the decoded stream rather than copied, so a mark costs a reference count and not a profile.
3. **The writer checks the profile before it is sent** (`print_job::xps::native::usable`): data
   space `GRAY`, `RGB ` or `CMYK` matching the component count, class input, output, colour space
   conversion or — for RGB only — display ([M8.13]); a named colour profile is refused because
   section 15.2.6 reads its floats as tints, not channels; **version 2 only** ([M8.58], as read
   above, amending ADR 4618 point 3); a grey profile with neither `A2B1` nor `kTRC` ([M8.32]); and a
   profile `pdf-colour` cannot parse. Each refusal is a `ColourAsSrgb` the job's report counts.
4. **Off by default**, `--native-colour`, `PrintJob::set_native_colour` and
   `quorra_print_job_set_native_colour`; a job that took it says so in one report line, counting the
   interpretation's reasons and the writer's.

## Consequences

The marks cross the confined protocol beside the glyph and image marks, each distinct profile once
per page. A version 4 profile — common in newer producers — prints as the screen showed it, said by
reason; ADR 4618's "2.x or 4.0" is retired by point 3. The screen's interpretation is unchanged: no
mark, no count, and the same display list.
