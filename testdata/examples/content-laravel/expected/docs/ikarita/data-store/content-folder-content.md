---
type: Part
title: "content folder content"
description: "Content folder: files `3 .md`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `content`

# content folder `content`

- Kind: content folder
- Code: [`content/`](../../../content/)

## Used for

`recipes › app › Support ›`

- [PHP file `app/Support/RecipeBook.php`](../php-app/@root/app/+s+upport/+r+ecipe+b+ook~2ephp.md): Reads the recipes from their files. Reads `content`.

## What it does

- Files: `3 .md`
- Folders: `recipes`
- Shown at (approximate): `GET /recipes, GET /recipes/{name}`

## Uses

None.

## Used by

- [Laravel app `recipes`](../php-app/@root.md) · approximate · reads `content`, 1 relation of a part inside · [`app/Support/RecipeBook.php:14`](../../../app/Support/RecipeBook.php#L14)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::this
  php_app___Aroot("Laravel app recipes · website")
  php_app___Aroot -.-> data_store__content_folder_content
  classDef this stroke-width:3px
```
