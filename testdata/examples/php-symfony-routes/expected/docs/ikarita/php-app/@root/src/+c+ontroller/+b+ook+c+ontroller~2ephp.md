---
type: Part
title: "PHP file src/Controller/BookController.php"
description: "Shows the books of the library and lends them."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Symfony app `library`](../../../@root.md) › [folder `src`](../../src.md) › [Symfony controllers `src/Controller`](../+c+ontroller.md) › PHP file `src/Controller/BookController.php`

# PHP file `src/Controller/BookController.php`

- Kind: PHP file
- Code: [`src/Controller/BookController.php`](../../../../../../src/Controller/BookController.php)

## What it does

> Shows the books of the library and lends them.

## Entry points and pages

- REST `DELETE /books/{id}/loan` · [`src/Controller/BookController.php:32`](../../../../../../src/Controller/BookController.php#L32)
- REST `GET /books` · [`src/Controller/BookController.php:20`](../../../../../../src/Controller/BookController.php#L20)
- REST `GET /books/page/{page}` · [`src/Controller/BookController.php:20`](../../../../../../src/Controller/BookController.php#L20)
- REST `GET /books/{slug}` · [`src/Controller/BookController.php:26`](../../../../../../src/Controller/BookController.php#L26)
- REST `POST /books/{id}/loan` · [`src/Controller/BookController.php:32`](../../../../../../src/Controller/BookController.php#L32)
- Page `book/list.html.twig` · [`templates/book/list.html.twig`](../../../../../../templates/book/list.html.twig)
- Page `book/show.html.twig` · [`templates/book/show.html.twig`](../../../../../../templates/book/show.html.twig)

## Uses

None.

## Used by

- [browser code `assets`](../../assets.md) · approximate · 1 relation of a part inside · [`assets/loans/index.js:3`](../../../../../../assets/loans/index.js#L3)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__assets["browser code assets"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pb_Pook_Pc_Pontroller_T2ephp["PHP file BookController.php"]:::this
  php_app___Aroot__assets -.-> php_app___Aroot__src___Pc_Pontroller___Pb_Pook_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
