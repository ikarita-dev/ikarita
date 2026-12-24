---
type: Part
title: "templates templates/Books"
description: "Templates: files `3 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `reading-room`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/Books`

# templates `templates/Books`

- Kind: templates
- Code: [`templates/Books/`](../../../../../templates/Books/)

## What it does

- Files: `3 .php`

## Entry points and pages

None.

## Uses

- [templates `templates/element`](element.md) · exact · includes `element/book_row.php` · [`templates/Books/index.php:1`](../../../../../templates/Books/index.php#L1)
- [templates `templates/layout`](layout.md) · exact · includes `layout/default.php` · [`templates/Books/index.php`](../../../../../templates/Books/index.php)

Indirect: 1 more part, through the parts above.

## Used by

- [folder `src`](../src.md) · exact · 1 relation of a part inside · [`src/Controller/BooksController.php:21`](../../../../../src/Controller/BooksController.php#L21)

## Addresses to check

- `index.php`: `/`, `/books`
- `label.php`: `/books/{id}/label`
- `view.php`: `/books/{id}`, `/books/{id}/lend`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::outside
  php_app___Aroot__templates___Pb_Pooks["templates Books"]:::this
  php_app___Aroot__templates__element["templates element"]
  php_app___Aroot__templates__layout["templates layout"]
  php_app___Aroot__src --> php_app___Aroot__templates___Pb_Pooks
  php_app___Aroot__templates___Pb_Pooks --> php_app___Aroot__templates__element
  php_app___Aroot__templates___Pb_Pooks --> php_app___Aroot__templates__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
