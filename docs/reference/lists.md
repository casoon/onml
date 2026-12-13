---
title: Lists and reading order
description: Order embedded books and linked ONML files with a single next chain.
order: 4
---

A work has one root, `book` or `list`. A list has a title, version and at least one
`item`. A nested root inherits the default namespace and declares its own version.
Each item has an ID and exactly one target. Use `href` for a local file or embed
one complete `book` or `list`. Each book declares its own roles, styles and IDs.

```xml
<list xmlns="urn:opennarration:onml:1" version="1.0" title="At the harbour">
  <item id="end" href="parts/end.onml"/>
  <item id="start" next="end" href="intro.onml"/>
</list>
```

## Order within a list

Item IDs follow the book ID syntax and are unique among siblings. Only `next`
records order. It points to a sibling ID. Derive the predecessor by looking up
the item that names this ID in `next`. Exactly one item has no predecessor.
Follow the chain from there, visiting every item exactly once. The last item
omits `next`. A singleton has neither predecessor nor successor.
Reject unknown targets, multiple predecessors, disconnected chains and cycles.

Expand a sublist fully before continuing with its parent's next item.
To reverse the example, remove `next` from `start` and set `next="start"` on `end`.
Moving XML lines alone has no effect. In Rust, reorder `List.entries` and call
`Work::to_xml` to rebuild the links.

## Local files and limits

Resolve paths relative to the containing file. Separate components with `/` and
end in `.onml`. Spaces are literal. Absolute paths, URLs, empty components,
backslashes, colons, control characters, `%`, `?` and `#` are invalid.
After resolving symbolic links, every target must remain in the entry file's
directory tree. A sublist may use `../dialog.onml` within that boundary.
Reject a file already on the active path. Separate branches may reuse a file.

```sh
onml validate --json collection.onml
onml validate --recursive collection.onml
onml order collection.onml
onml sort collection.onml > sorted.onml
onml bundle collection.onml > complete.onml
```

The first check and `sort` stay in one file. Keep sorted files beside the original
so relative links still work. Recursive validation follows files and reports
the failing item path. `order` lists book titles and ID paths. `bundle` embeds
all targets and checks the resulting file against the single-file limits.
Expansion allows 16 list levels, 4096 items and 128 MiB of input including
repeated references. Each XML file is limited to 32 MiB and depth 32.

Compare the [entry file](../../../schema/1.0/collection.onml), its
[sublist](../../../schema/1.0/parts/quay.onml) and the [complete work](../../../schema/1.0/standalone.onml).
Use [book exports](../format/) on each book in reading order.

[Deutsch](/onml/de/docs/reference/lists/)
