---
type: Part
title: "content folder resources/data"
description: "Content folder: files `1 .json`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `resources/data`

# content folder `resources/data`

- Kind: content folder
- Code: [`resources/data/`](../../../resources/data/)

## Used for

`recipes › app › Support ›`

- [PHP file `app/Support/RecipeBook.php`](../php-app/@root/app/+s+upport/+r+ecipe+b+ook~2ephp.md): Reads the recipes from their files. Reads `resources/data`.

## What it does

- Files: `1 .json`
- Shown at (approximate): `GET /recipes, GET /recipes/{name}`

## Uses

None.

## Used by

- [Laravel app `recipes`](../php-app/@root.md) · approximate · reads `resources/data`, 1 relation of a part inside · [`app/Support/RecipeBook.php:24`](../../../app/Support/RecipeBook.php#L24)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_resources_T2fdata[("content folder resources/data")]:::this
  php_app___Aroot("Laravel app recipes · website")
  php_app___Aroot -.-> data_store__content_folder_resources_T2fdata
  classDef this stroke-width:3px
```
