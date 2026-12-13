---
title: Validate a manuscript
description: Editor schemas, local checks and diagnostics for ONML 1.0.
order: 3
---

## Stable paths for editors

Associate `*.onml` with the grammar in your editor. The site reserves these paths for 1.0.
Use a pinned local copy in offline builds.

- [RELAX NG](../../../schema/1.0/onml.rng) at `https://casoon.github.io/onml/schema/1.0/onml.rng`
- [XML Schema](../../../schema/1.0/onml.xsd) at `https://casoon.github.io/onml/schema/1.0/onml.xsd`
- [Machine-readable vocabulary](../../../schema/1.0/onml.json) at `https://casoon.github.io/onml/schema/1.0/onml.json`

The namespace identifies the format. A schema URL locates a file. Keep the association
outside the manuscript. ONML rejects processing instructions and additional namespace
attributes such as `xsi:schemaLocation`. The CLI never downloads a schema.

## Check three layers

1. XML checks matching tags, quotes and entity syntax.
2. Either grammar checks the shape of the document. XSD also checks ID uniqueness and role references.
3. Run the Rust validator for the full ONML rules, including required narration, cyclic styles,
   empty speech, emotion combinations, encoding and parser limits. For [lists](../lists/),
   RELAX NG checks exclusive targets. Rust checks the entire chain. Use `onml validate --recursive collection.onml` to follow files.

```sh
onml validate --json dialog.onml
xmllint --nonet --noout --relaxng onml.rng dialog.onml
xmllint --nonet --noout --schema onml.xsd dialog.onml
```

Validate untrusted input with the bounded Rust reader first. DTDs, custom entities, XInclude
and processing instructions are prohibited. The input limit is 32 MiB, depth 32,
one million nodes and 32 attributes per element.
Only the Rust result determines whether a document is accepted. A grammar alone cannot
check the entire contract. The two older namespaces NFML and OAML can be read with a warning.
The writer always emits ONML.

## Diagnostics

Exit 0 means success. Exit 1 indicates an invalid manuscript or a rejected strict plan.
Exit 2 indicates a command, file or JSON input error. A validation report contains
`valid`, `diagnostics` and `warnings`. Diagnostics carry stable codes, line and column,
element, element ID and attribute where available. Positions are one-based.

The 1.0 draft may change until publication. Published editions keep their versioned paths.
A new incompatible major revision gets a new namespace. The Rust package version is independent.

[Deutsch](/onml/de/docs/reference/validation/)
