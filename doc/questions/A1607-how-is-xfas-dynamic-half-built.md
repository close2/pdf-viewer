Status: complete
Given: 2026-12-02, in conversation — transcribed by the round
Owes: build XFA 3.3's layout and data binding as a separate crate with no PDF types (template, datasets and config XML in; a neutral layout tree of pages, content areas, positioned fields, text runs and paint commands out), with host-supplied text measurement and fonts through an interface, script events changing data only through an explicit interface that triggers relayout, the API marked unstable, the tree's conversion to the display list kept in our crates and measured on the launch path, a C ABI once stable, and an ADR recording this

> Owner decision for XFA's dynamic half (doc/todo/78, A1122). Build the XFA 3.3 layout and data binding as a separate crate with no PDF types in it. It takes the template, datasets and config XML, and returns a neutral layout tree: pages, content areas, positioned fields, text runs and paint commands.
>
> Hosts supply text measurement and fonts through an interface. Converting the tree to our display list stays in our crates, so other viewers could reuse the layout crate later; give it a C ABI once it is stable. Script events (FormCalc and JavaScript) change data through an explicit interface that triggers relayout. They never reach into viewer state.
>
> Keep the crate's API marked unstable at first. Measure the conversion pass on the launch path, since a /NeedsRendering page one pays for it.
>
> Record this as an A file with an Owes line and an ADR. Put it in the brief of the first dynamic-half round.
>
> i am open to rethinking this decision in case we encounter difficulties, in which case, ask me.
>
> an additional note: high-quality, best practices, "good" code is more important than my last xfa decision!

Reading:
- **One crate, no PDF types.** XFA 3.3's merge (chapter 4, chapter 9) and layout processor (chapter 8) live in a crate of their own. It depends on no `pdf-*` crate and names no PDF object; its inputs are the XDP packets' XML (template, datasets, config), and its output is a neutral layout tree of pages, content areas, positioned fields, text runs and paint commands. This replaces `doc/todo/78` section 4's "a new crate, `xfa-layout`, over `pdf-model`". The XML-level pieces now under `pdf_model::xfa` that the layout needs (the template's reading, the datasets, the merge) move into it or below it, so that `pdf-model` depends on the layout crate and never the other way.
- **Text through the host.** Measuring text and supplying fonts is an interface the caller implements; the crate holds no font program and no system font lookup.
- **Conversion stays ours.** Turning the layout tree into this program's display list is code in our crates, not in the layout crate, so another viewer could take the layout crate alone. A C ABI follows once the API is stable.
- **Scripts through data.** FormCalc and JavaScript events change data only through an explicit interface that triggers relayout; they never reach viewer state.
- **Unstable at first.** The crate's API is marked unstable until stated otherwise.
- **Page one pays.** The conversion pass, together with the merge and layout before it, is measured on the launch path, because page one of a `/NeedsRendering` document pays for it.
- **Good code ranks above this shape.** Where following the decision would cost the code's quality — its clarity, its boundaries, best practice — quality wins, and the round says so in a `Q` file and its ADR rather than bending the code to fit.
- **Open to rethinking.** Where a difficulty makes this shape costly, the round asks in a new `Q` file rather than departing from it.
