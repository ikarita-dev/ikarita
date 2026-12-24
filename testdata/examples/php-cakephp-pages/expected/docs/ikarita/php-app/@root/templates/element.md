---
type: Part
title: "templates templates/element"
description: "Templates: files `2 .php`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `reading-room`](../../@root.md) › [templates `templates`](../templates.md) › templates `templates/element`

# templates `templates/element`

- Kind: templates
- Code: [`templates/element/`](../../../../../templates/element/)

## What it does

- Files: `2 .php`

## Entry points and pages

None.

## Uses

None.

## Used by

- [templates `templates/Books`](+b+ooks.md) · exact · includes `element/book_row.php` · [`templates/Books/index.php:1`](../../../../../templates/Books/index.php#L1)
- [templates `templates/Members`](+m+embers.md) · exact · includes `element/loans.php` · [`templates/Members/view.php:1`](../../../../../templates/Members/view.php#L1)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `book_row.php`: `/`, `/books`, `/books/{id}`, `/books/{id}/lend`
- `loans.php`: `/books/{id}`, `/books/{id}/lend`, `/members/{id}`

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__templates___Pb_Pooks["templates Books"]
  php_app___Aroot__templates___Pm_Pembers["templates Members"]
  php_app___Aroot__templates__element["templates element"]:::this
  php_app___Aroot__templates___Pb_Pooks --> php_app___Aroot__templates__element
  php_app___Aroot__templates___Pm_Pembers --> php_app___Aroot__templates__element
  classDef this stroke-width:3px
```
