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

None.

## Neighbours

None.

## Inside

This part has 3 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph php_app___Aroot__src___Pc_Pontroller ["Symfony controllers Controller"]
    php_app___Aroot__src___Pc_Pontroller___Pb_Pook_Pc_Pontroller_T2ephp["PHP file BookController.php"]
    php_app___Aroot__src___Pc_Pontroller___Ph_Pome_Pc_Pontroller_T2ephp["PHP file HomeController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pl_Pegacy_Pc_Pontroller_T2ephp["PHP file LegacyController.php"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/BookController.php`](+c+ontroller/+b+ook+c+ontroller~2ephp.md) · Shows the books of the library and lends them. · uses 0, used by 0
- [PHP file `src/Controller/HomeController.php`](+c+ontroller/+h+ome+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `src/Controller/LegacyController.php`](+c+ontroller/+l+egacy+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 0
