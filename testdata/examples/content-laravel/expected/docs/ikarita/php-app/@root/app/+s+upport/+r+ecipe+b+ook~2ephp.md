---
type: Part
title: "PHP file app/Support/RecipeBook.php"
description: "Reads the recipes from their files."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `recipes`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/Support`](../+s+upport.md) › PHP file `app/Support/RecipeBook.php`

# PHP file `app/Support/RecipeBook.php`

- Kind: PHP file
- Code: [`app/Support/RecipeBook.php`](../../../../../../app/Support/RecipeBook.php)

## What it does

> Reads the recipes from their files.

## Entry points and pages

None.

## Uses

- [content folder `content`](../../../../data-store/content-folder-content.md) · approximate · reads `content` · [`app/Support/RecipeBook.php:14`](../../../../../../app/Support/RecipeBook.php#L14)
- [content folder `resources/data`](../../../../data-store/content-folder-resources~2fdata.md) · approximate · reads `resources/data` · [`app/Support/RecipeBook.php:24`](../../../../../../app/Support/RecipeBook.php#L24)

## Used by

- [folder `app/Http`](../+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/RecipeController.php:5`](../../../../../../app/Http/Controllers/RecipeController.php#L5)

## Addresses to check

- `/recipes`, `/recipes/{name}`

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  data_store__content_folder_resources_T2fdata[("content folder resources/data")]:::outside
  php_app___Aroot__app___Ps_Pupport___Pr_Pecipe_Pb_Pook_T2ephp["PHP file RecipeBook.php"]:::this
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  php_app___Aroot__app___Ps_Pupport___Pr_Pecipe_Pb_Pook_T2ephp -.-> data_store__content_folder_content
  php_app___Aroot__app___Ps_Pupport___Pr_Pecipe_Pb_Pook_T2ephp -.-> data_store__content_folder_resources_T2fdata
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Ps_Pupport___Pr_Pecipe_Pb_Pook_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
