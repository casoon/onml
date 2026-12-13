<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="site/public/onml-dark.svg">
    <img src="site/public/onml.svg" width="236" alt="ONML">
  </picture>
</p>

# Open Narration Markup Language

**One manuscript can serve a reader, a voice actor and a speech engine.** ONML keeps the words,
the speaker and the performance directions together in a UTF-8 XML document. It works for
a novel with a single narrator, a play with a cast, or a voice-over timed to a sequence of shots.

[Deutsche Dokumentation](docs-de/index.md) · **1.0 draft** · [Apache-2.0](LICENSE) · [Format](docs/reference/format.md) · [AI authoring](docs/guides/authoring.md) · [Validation](docs/reference/validation.md)

## A line has more than one audience

```xml
<direction id="d1">Sie senkt die Stimme.</direction>
<say id="s2" role="mira" emotion="fear.worry.dread"
     blend="affection" intensity="0.35">Hörst du das?</say>
<pause ms="450"/>
```

A reader sees Mira’s name and the stage direction. An actor sees what she feels.
A speech engine receives “Hörst du das?” in the voice assigned to Mira, followed by
450 milliseconds of silence. The recording can change without rewriting the book.

The manuscript expresses intent. An adapter declares what its model can perform.
If it only supports fear, the planner reports the loss of nuance and affection.
Strict mode rejects that production plan. Neither mode edits the manuscript.

## Describe the scene, then let an assistant write it

> Write a short German scene at a quay. Mira is worried about Jan. Have her ask
> whether he hears something. Wait 450 ms before he reassures her. Keep stage
> directions visible on the page and out of the spoken dialogue.

Give the [authoring guide](docs/guides/authoring.md) and [input schema](site/public/schema/1.0/author.schema.json)
to an assistant. It returns structured JSON. The Rust CLI turns that JSON into checked XML.
The CLI runs offline. It has no built-in language model and needs no API key.

| Production | Assistant output | Generated manuscript |
| --- | --- | --- |
| Dialogue with two characters and a narrator | [Brief](site/public/schema/1.0/dialog.json) | [Das letzte Boot](site/public/schema/1.0/dialog.onml) |
| Video with silent shot directions | [Brief](site/public/schema/1.0/video.json) | [Die Gezeiten](site/public/schema/1.0/video.onml) |
| Audiobook with a change of mood | [Brief](site/public/schema/1.0/audiobook.json) | [Der Brief](site/public/schema/1.0/audiobook.onml) |

## Run the reference tools

From the repository root with Rust 1.94 or later, build the local CLI and try the example.
The output paths below are for new files in a scratch directory.

```sh
cargo install --locked --path .
sample=site/public/schema/1.0
out=$(mktemp -d)
onml create "$sample/dialog.json" > "$out/scene.onml"
onml validate --json "$out/scene.onml"
onml plan "$sample/model.json" "$out/scene.onml"
onml xhtml "$out/scene.onml" > "$out/scene.xhtml"
onml ssml "$out/scene.onml" > "$out/scene.ssml"
```

The XHTML view is a starting point for an EPUB chapter. SSML carries a subset of the
performance information. Keep ONML as the source for casting and future editions.
The tools do not synthesize audio or package a complete EPUB.

## Order a multipart work

Keep ONML as the single source of truth for EPUB and audio. A [list](docs/reference/lists.md)
can mix embedded books, relative file paths and nested lists. Each item points only to
its next sibling. Compare the [linked work](site/public/schema/1.0/collection.onml)
with the [self-contained edition](site/public/schema/1.0/standalone.onml).

```sh
onml validate --recursive "$sample/collection.onml"
onml order "$sample/collection.onml"
onml bundle "$sample/collection.onml" > "$out/complete.onml"
```

## Illustrated chapters

Place a [figure](docs/reference/format.md#chapter-illustrations) in a chapter or scene.
The XHTML view preserves its layout, caption and alternative text. SSML skips the block.
Use `onml validate --recursive` to check local image references before packaging.

## Implement ONML

- [RELAX NG](site/public/schema/1.0/onml.rng) and [XSD](site/public/schema/1.0/onml.xsd) describe the XML grammar.
- [Machine-readable reference](site/public/schema/1.0/onml.json) lists elements, attributes, limits, styles, emotions and diagnostic codes.
- [Emotion rules](docs/reference/emotions.md) define legal pairs and a deterministic fallback order.
- [Rust](src/lib.rs) supplies the parser, typed document, validator, writer and output views. The [fixtures](tests/fixtures) include valid, malformed and legacy inputs.

ONML has no dependency on Nifelheim. The original Core still uses its bundled implementation.
Until it adopts this draft, use separate books and omit `figure`, `emotion` and `blend` when targeting that version.

## Develop and verify

```sh
cargo test --locked
python3 scripts/schema.py --check
sh scripts/check-grammars.sh
(cd site && pnpm install --frozen-lockfile && pnpm build)
```

To regenerate the versioned files run `python3 scripts/schema.py`. The grammar checks use
`xmllint`. The Pages build serves the files under `/onml/schema/1.0/` independently of the docs routes.

## License

The specification, schemas, examples and reference implementation use the
[Apache License 2.0](LICENSE). Commercial implementations are welcome. Writing a book in ONML
does not impose a license on the book. Voices, models, source material and recordings have
their own terms. See [NOTICE](NOTICE) for the origin of the Rust implementation.
