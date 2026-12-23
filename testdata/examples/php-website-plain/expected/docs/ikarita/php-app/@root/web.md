---
type: Part
title: "static folder web"
description: "Static folder: files `1 .css`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [PHP website `.`](../@root.md) › static folder `web`

# static folder `web`

- Kind: static folder
- Code: [`web/`](../../../../web/)

## What it does

- Files: `1 .css`
- Served at: `/`

## Entry points and pages

None.

## Uses

- [folder `lib`](lib.md) · exact · 2 relations of parts inside · [`web/index.php:7`](../../../../web/index.php#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__lib["folder lib"]
  php_app___Aroot__web["static folder web"]:::this
  php_app___Aroot__web --> php_app___Aroot__lib
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__lib["folder lib"]:::outside
  subgraph php_app___Aroot__web ["static folder web"]
    php_app___Aroot__web__index_T2ephp["PHP file index.php"]
  end
  php_app___Aroot__web__index_T2ephp --> php_app___Aroot__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `web/index.php`](web/index~2ephp.md) · The first page of the price list: it shows the prices of today. · uses 1, used by 0
