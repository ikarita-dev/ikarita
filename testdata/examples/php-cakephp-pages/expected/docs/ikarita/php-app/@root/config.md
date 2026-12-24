---
type: Part
title: "settings config"
description: "Settings: files `1 .php`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [CakePHP app `reading-room`](../@root.md) › settings `config`

# settings `config`

- Kind: settings
- Code: [`config/`](../../../../config/)

## What it does

- Files: `1 .php`

## Entry points and pages

None.

## Uses

- [folder `src`](src.md) · exact · 4 relations of parts inside · [`config/routes.php:17`](../../../../config/routes.php#L17)

Indirect: 3 more parts, through the parts above.

## Used by

- [folder `src`](src.md) · approximate · 1 relation of a part inside · [`src/Controller/BooksController.php:34`](../../../../src/Controller/BooksController.php#L34)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::this
  php_app___Aroot__src["folder src"]
  php_app___Aroot__config --> php_app___Aroot__src
  php_app___Aroot__src -.-> php_app___Aroot__config
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  subgraph php_app___Aroot__config ["settings config"]
    php_app___Aroot__config__routes_T2ephp["routes routes.php"]
  end
  php_app___Aroot__config__routes_T2ephp --> php_app___Aroot__src
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [routes `config/routes.php`](config/routes~2ephp.md) · Routes. · uses 1, used by 0
