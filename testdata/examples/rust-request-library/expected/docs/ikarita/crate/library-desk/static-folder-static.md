---
type: Part
title: "static folder static"
description: "Static folder: files `2 .js, 1 .css`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `library-desk`](../library-desk.md) › static folder `static`

# static folder `static`

- Kind: static folder
- Code: [`static/`](../../../../static/)

## What it does

- Files: `2 .js, 1 .css`
- Served at: `/static`

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `library-desk::routes`](routes.md) · exact · serves `static` · [`src/routes.rs:25`](../../../../src/routes.rs#L25)

## Addresses to check

- `app.js`: `/books`, `/books/{id}`, `/members`
- `members.js`: `/members`
- `site.css`: `/books`, `/books/{id}`, `/members`

## Neighbours

```mermaid
flowchart TB
  crate__library_desk__routes["module routes"]
  crate__library_desk__static_folder_static["static folder static"]:::this
  crate__library_desk__routes --> crate__library_desk__static_folder_static
  classDef this stroke-width:3px
```
