---
type: Part
title: "module ikarita::serve::read"
description: "Gives the page the text of one file at the click of a person, so they can read a document or the code of a part in the map."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::serve`](../serve.md) › module `ikarita::serve::read`

# module `ikarita::serve::read`

- Kind: module
- Code: [`src/serve/read.rs`](../../../../../src/serve/read.rs)

## What it does

The description file:

> Gives the page the text of one file at the click of a person, so they can read a document or the code of a part in the map. It opens only a file of the list of the map, follows no symbolic link out of it, and refuses a file that usually holds a secret, a very large file and a file that is not text.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 7de8d4c.

The doc comment:

> The text of one file for the page of the local server (34a): the
> request names a file, the server looks for that exact name in the list
> of files of the map, then opens it with no symbolic link followed. Each
> file can be hostile: it is text for the page, never HTML.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/serve/read.rs:21`](../../../../../src/serve/read.rs#L21)
- [module `ikarita::serve::http`](http.md) · approximate · `use` line, path in the code · [`src/serve/read.rs:25`](../../../../../src/serve/read.rs#L25)
- [module `ikarita::serve::routes`](routes.md) · approximate · `use` line · [`src/serve/read.rs:26`](../../../../../src/serve/read.rs#L26)

Indirect: 18 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 1 relation of a part inside · [`src/commands/open/served.rs:23`](../../../../../src/commands/open/served.rs#L23)
- [module `ikarita::serve::routes`](routes.md) · approximate · `use` line · [`src/serve/routes.rs:11`](../../../../../src/serve/routes.rs#L11)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__serve__http["module http"]
  crate__ikarita__serve__read["module read"]:::this
  crate__ikarita__serve__routes["module routes"]
  crate__ikarita__commands -.-> crate__ikarita__serve__read
  crate__ikarita__serve__read -.-> crate__ikarita_model
  crate__ikarita__serve__read -.-> crate__ikarita__serve__http
  crate__ikarita__serve__read -.-> crate__ikarita__serve__routes
  crate__ikarita__serve__routes -.-> crate__ikarita__serve__read
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 0 related parts outside and 2 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita__serve__read ["module read"]
    crate__ikarita__serve__read__html["module html"]
    crate__ikarita__serve__read__links["module links"]
    crate__ikarita__serve__read__markdown["module markdown"]
    crate__ikarita__serve__read__secret["module secret"]
  end
  crate__ikarita__serve__read__markdown -.-> crate__ikarita__serve__read__html
  crate__ikarita__serve__read__markdown -.-> crate__ikarita__serve__read__links
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::serve::read::markdown`](read/markdown.md) · Turns a Markdown file into a small tree that the page draws as a formatted document: headings, lists, tables, code and links. · uses 2, used by 0
- [module `ikarita::serve::read::secret`](read/secret.md) · Knows by its name a file that usually holds a password or a key, so the page never shows it. · uses 0, used by 0

### Row 2

- [module `ikarita::serve::read::html`](read/html.md) · Finds the plain text in a block of HTML of a Markdown file, so a README that starts with a logo and badges is easy to read. · uses 0, used by 1
- [module `ikarita::serve::read::links`](read/links.md) · Decides where a link of a document goes: an outside address, another file of the repository, a heading, or nowhere. · uses 0, used by 1
