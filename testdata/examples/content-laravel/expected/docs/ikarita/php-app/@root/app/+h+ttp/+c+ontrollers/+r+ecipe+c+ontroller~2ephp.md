---
type: Part
title: "PHP file app/Http/Controllers/RecipeController.php"
description: "Shows the list of the recipes and each recipe."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Laravel app `recipes`](../../../../@root.md) › [folder `app`](../../../app.md) › [folder `app/Http`](../../+h+ttp.md) › [Laravel controllers `app/Http/Controllers`](../+c+ontrollers.md) › PHP file `app/Http/Controllers/RecipeController.php`

# PHP file `app/Http/Controllers/RecipeController.php`

- Kind: PHP file
- Code: [`app/Http/Controllers/RecipeController.php`](../../../../../../../app/Http/Controllers/RecipeController.php)

## What it does

> Shows the list of the recipes and each recipe.

## Entry points and pages

- REST `GET /recipes` · [`app/Http/Controllers/RecipeController.php:16`](../../../../../../../app/Http/Controllers/RecipeController.php#L16)
- REST `GET /recipes/{name}` · [`app/Http/Controllers/RecipeController.php:21`](../../../../../../../app/Http/Controllers/RecipeController.php#L21)
- Page `recipes/index.blade.php` · [`resources/views/recipes/index.blade.php`](../../../../../../../resources/views/recipes/index.blade.php)
- Page `recipes/show.blade.php` · [`resources/views/recipes/show.blade.php`](../../../../../../../resources/views/recipes/show.blade.php)

## Uses

- [folder `app/Support`](../../+s+upport.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/RecipeController.php:5`](../../../../../../../app/Http/Controllers/RecipeController.php#L5)
- [templates `resources/views`](../../../resources-views.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/RecipeController.php:18`](../../../../../../../app/Http/Controllers/RecipeController.php#L18)

## Used by

- [routes `routes`](../../../routes.md) · exact · runs `GET /recipes` · [`routes/web.php:6`](../../../../../../../routes/web.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pr_Pecipe_Pc_Pontroller_T2ephp["PHP file RecipeController.php"]:::this
  php_app___Aroot__app___Ps_Pupport["folder Support"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pr_Pecipe_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Ps_Pupport
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pr_Pecipe_Pc_Pontroller_T2ephp --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pr_Pecipe_Pc_Pontroller_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
