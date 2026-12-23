---
type: Part
title: "folder api/assets/controllers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `api`](../../api.md) › [browser code `api/assets`](../assets.md) › folder `api/assets/controllers`

# folder `api/assets/controllers`

- Kind: folder
- Code: [`api/assets/controllers/menu_controller.js`](../../../../../api/assets/controllers/menu_controller.js)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [JavaScript file `api/assets/app.js`](app~2ejs.md) · exact · 1 relation of a part inside · [`api/assets/app.js:1`](../../../../../api/assets/app.js#L1)

## Neighbours

```mermaid
flowchart TB
  php_app__api__assets__app_T2ejs["JavaScript file app.js"]
  php_app__api__assets__controllers["folder controllers"]:::this
  php_app__api__assets__app_T2ejs --> php_app__api__assets__controllers
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app__api__assets__app_T2ejs["JavaScript file app.js"]:::outside
  subgraph php_app__api__assets__controllers ["folder controllers"]
    php_app__api__assets__controllers__menu_Ucontroller_T2ejs["JavaScript file menu_controller.js"]
  end
  php_app__api__assets__app_T2ejs --> php_app__api__assets__controllers__menu_Ucontroller_T2ejs
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `api/assets/controllers/menu_controller.js`](controllers/menu_controller~2ejs.md) · No description yet. · uses 0, used by 1
