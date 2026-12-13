---
title: Structure of an ONML book
description: The XML vocabulary, identity rules and separate reading and recording views.
order: 1
---

An ONML file is UTF-8 XML with the default namespace `urn:opennarration:onml:1`.
The namespace identifies the major format family. The root states the precise version.
Use a language such as `de`, `de-AT` or `en-GB`.

```xml
<book xmlns="urn:opennarration:onml:1" version="1.0" lang="en">
  <meta><title>The crossing</title></meta>
  <roles><role id="narrator" name="Narrator"/></roles>
  <body>
    <chapter id="c1" title="Morning">
      <say id="s1" role="narrator">The last boat had gone.</say>
    </chapter>
  </body>
</book>
```

## Document order

1. **meta** requires a title. Author and source are optional. Each may occur once.
2. **roles** declares speakers by ID and display name. Include the reserved narrator role.
   A role can have a description and a default style. Voice files are assigned by the production.
3. **styles** optionally declares styles with an ID, description and parent in `extends`.
   Standard names are reserved. Cycles are errors.
4. **body** contains chapters. Each chapter needs an ID and title. A chapter can group blocks
   in scenes. A scene cannot contain another scene.

A [list](../lists/) can contain multiple books. IDs are unique within each book. Start with an ASCII letter, then use letters, digits,
underscores and hyphens, up to 64 characters. Retain IDs when editing a line so that recordings
and annotations can be matched again. The optional `src` token identifies a source block.

## What appears in each edition

| Element | XHTML reading view | Recording |
| --- | --- | --- |
| say | Display name and text, with no label for narration | Text in the assigned voice |
| heading | Heading | Spoken by default, silent with `speak="false"` |
| figure | Image with alternative text and optional caption | Silent, included in the loss report |
| direction | Italic stage note | Silent, no automatic interpretation of free text |
| skip | Source text retained for review | Silent, with required type and reason |
| pause | No printed words | Silence in milliseconds from 0 to 30000 |
| pronounce | Original spelling | Pronunciation alias in `as` and/or phonetic transcription in `ph` (`alphabet`: `ipa`, `x-sampa`) |
| em | Emphasis for moderate and strong | Emphasis level |
| span | Inline language tag (`xml:lang`) | Inline spoken language switch (`<lang xml:lang="...">`) |
| verse | Preserved line breaks | Verse content, explicit pauses when marked |

The reading view is a reference layout. Review skipped source text before publication.
ONML keeps chapter and segment IDs in the XHTML view. SSML loses roles and emotion metadata.
Use `onml ssml --json` (or `to_ssml` in Rust) to inspect the loss report alongside the SSML output.

## From one manuscript to EPUB and audio

```sh
onml xhtml dialog.onml > dialog.xhtml
onml ssml dialog.onml > dialog.ssml
```

Edit the [source](../../../schema/1.0/dialog.onml) once and regenerate both views.
A publishing tool adds navigation and metadata to the [XHTML chapter](../../../schema/1.0/dialog.xhtml)
and packages the EPUB. Compare the [SSML](../../../schema/1.0/dialog.ssml) with the chapter.
Keep ONML as the source for casting and performance.

## Chapter illustrations

A `figure` is a block inside a chapter or scene. Place it before, between or after paragraphs.

```xml
<say id="s1" role="narrator">Die Tür stand offen.</say>
<figure id="f1" href="bilder/kai.png"
        alt="Vom Steg führt eine nasse Fußspur zur offenen Tür."
        caption="Am Kai" align="right" width="60"/>
<say id="s2" role="narrator">Drinnen brannte Licht.</say>
```

- Supply a unique `id`, a relative `href` and meaningful nonempty `alt` text.
  `caption` adds a visible caption. Keep essential information in the spoken text too.
- `width` is an integer percentage from 1 to 100, default 100. `align` accepts
  `left`, `center` (default) or `right`. The image retains its aspect ratio.
  The next paragraph follows below the block.
- Paths start in the containing file’s directory and use `/`. Supported extensions
  are `.png`, `.jpg`, `.jpeg`, `.webp` and `.svg`. Use ASCII letters, digits,
  German umlauts, ß, hyphens, underscores, spaces and dots. No component starts
  with a dot or space. Remote URLs are disallowed.
- `validate --recursive` checks file existence and project boundaries without decoding
  images. `bundle` rebases paths relative to the entry directory. Images stay external.
  Place the XHTML beside the source or adjust the URLs. An EPUB packager must include
  each image and list it in the manifest.

## Performance

A segment can specify `lang`, `style`, `intensity` (0–1), `rate` (0.5–2), `pitch` (−6 to 6 semitones)
and `gain` (−12 to 6 dB). Spoken language inherits from `book` → `role` → `say`/`heading`, and can
switch inline within a sentence using `<span lang="...">`. Standard styles describe delivery and register (`narrative`, `whispered`,
`ironic`, …) independently of emotions. For style, later settings take priority in this order:
document default, role default, chapter, scene, segment. The optional [emotions](../emotions/)
apply only to the current segment. A direction alone never changes these parameters.

See the [complete element and attribute reference](../../../schema/1.0/onml.json)
and [worked dialogue](../../../schema/1.0/dialog.onml).

[Deutsch](/onml/de/docs/reference/format/)
