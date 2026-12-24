---
type: Part
title: "folder app/Support"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `recipes`](../../@root.md) › [folder `app`](../app.md) › folder `app/Support`

# folder `app/Support`

- Kind: folder
- Code: [`app/Support/RecipeBook.php`](../../../../../app/Support/RecipeBook.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [content folder `content`](../../../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`app/Support/RecipeBook.php:14`](../../../../../app/Support/RecipeBook.php#L14)
- [content folder `resources/data`](../../../data-store/content-folder-resources~2fdata.md) · approximate · reads `resources/data`, 1 relation of a part inside · [`app/Support/RecipeBook.php:24`](../../../../../app/Support/RecipeBook.php#L24)

## Used by

- [folder `app/Http`](+h+ttp.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/RecipeController.php:5`](../../../../../app/Http/Controllers/RecipeController.php#L5)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  data_store__content_folder_resources_T2fdata[("content folder resources/data")]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]
  php_app___Aroot__app___Ps_Pupport["folder Support"]:::this
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Ps_Pupport
  php_app___Aroot__app___Ps_Pupport -.-> data_store__content_folder_content
  php_app___Aroot__app___Ps_Pupport -.-> data_store__content_folder_resources_T2fdata
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  data_store__content_folder_resources_T2fdata[("content folder resources/data")]:::outside
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::outside
  subgraph php_app___Aroot__app___Ps_Pupport ["folder Support"]
    php_app___Aroot__app___Ps_Pupport___Pr_Pecipe_Pb_Pook_T2ephp["PHP file RecipeBook.php"]
  end
  php_app___Aroot__app___Ps_Pupport___Pr_Pecipe_Pb_Pook_T2ephp -.-> data_store__content_folder_content
  php_app___Aroot__app___Ps_Pupport___Pr_Pecipe_Pb_Pook_T2ephp -.-> data_store__content_folder_resources_T2fdata
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Ps_Pupport___Pr_Pecipe_Pb_Pook_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Support/RecipeBook.php`](+s+upport/+r+ecipe+b+ook~2ephp.md) · Reads the recipes from their files. · uses 2, used by 1
