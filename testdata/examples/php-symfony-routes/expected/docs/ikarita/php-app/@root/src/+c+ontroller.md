---
type: Part
title: "Symfony controllers src/Controller"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `library`](../../@root.md) › [folder `src`](../src.md) › Symfony controllers `src/Controller`

# Symfony controllers `src/Controller`

- Kind: Symfony controllers
- Code: [`src/Controller/BookController.php`](../../../../../src/Controller/BookController.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/HomeController.php`](+c+ontroller/+h+ome+c+ontroller~2ephp.md) · [`src/Controller/HomeController.php:12`](../../../../../src/Controller/HomeController.php#L12)
- REST `ANY /legacy` · [PHP file `src/Controller/LegacyController.php`](+c+ontroller/+l+egacy+c+ontroller~2ephp.md) · [`src/Controller/LegacyController.php:14`](../../../../../src/Controller/LegacyController.php#L14)
- REST `DELETE /books/{id}/loan` · [PHP file `src/Controller/BookController.php`](+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:32`](../../../../../src/Controller/BookController.php#L32)
- REST `GET /books` · [PHP file `src/Controller/BookController.php`](+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:20`](../../../../../src/Controller/BookController.php#L20)
- REST `GET /books/page/{page}` · [PHP file `src/Controller/BookController.php`](+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:20`](../../../../../src/Controller/BookController.php#L20)
- REST `GET /books/{slug}` · [PHP file `src/Controller/BookController.php`](+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:26`](../../../../../src/Controller/BookController.php#L26)
- REST `POST /books/{id}/loan` · [PHP file `src/Controller/BookController.php`](+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:32`](../../../../../src/Controller/BookController.php#L32)
- Page `book/list.html.twig` · [PHP file `src/Controller/BookController.php`](+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`templates/book/list.html.twig`](../../../../../templates/book/list.html.twig)
- Page `book/show.html.twig` · [PHP file `src/Controller/BookController.php`](+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`templates/book/show.html.twig`](../../../../../templates/book/show.html.twig)
- Page `home.html.twig` · [PHP file `src/Controller/HomeController.php`](+c+ontroller/+h+ome+c+ontroller~2ephp.md) · [`templates/home.html.twig`](../../../../../templates/home.html.twig)

## Uses

None.

## Used by

- [browser code `assets`](../assets.md) · approximate · 1 relation of a part inside · [`assets/loans/index.js:3`](../../../../../assets/loans/index.js#L3)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__assets["browser code assets"]:::outside
  php_app___Aroot__src___Pc_Pontroller["Symfony controllers Controller"]:::this
  php_app___Aroot__assets -.-> php_app___Aroot__src___Pc_Pontroller
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__assets["browser code assets"]:::outside
  subgraph php_app___Aroot__src___Pc_Pontroller ["Symfony controllers Controller"]
    php_app___Aroot__src___Pc_Pontroller___Pb_Pook_Pc_Pontroller_T2ephp["PHP file BookController.php"]
    php_app___Aroot__src___Pc_Pontroller___Ph_Pome_Pc_Pontroller_T2ephp["PHP file HomeController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pl_Pegacy_Pc_Pontroller_T2ephp["PHP file LegacyController.php"]
  end
  php_app___Aroot__assets -.-> php_app___Aroot__src___Pc_Pontroller___Pb_Pook_Pc_Pontroller_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/BookController.php`](+c+ontroller/+b+ook+c+ontroller~2ephp.md) · Shows the books of the library and lends them. · uses 0, used by 1
- [PHP file `src/Controller/HomeController.php`](+c+ontroller/+h+ome+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `src/Controller/LegacyController.php`](+c+ontroller/+l+egacy+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 0
