---
type: Part
title: "browser code api/assets"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Symfony app `api`](../api.md) › browser code `api/assets`

# browser code `api/assets`

- Kind: browser code
- Code: [`api/assets/app.js`](../../../../api/assets/app.js)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph php_app__api__assets ["browser code assets"]
    php_app__api__assets__app_T2ejs["JavaScript file app.js"]
    php_app__api__assets__controllers["folder controllers"]
  end
  php_app__api__assets__app_T2ejs --> php_app__api__assets__controllers
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `api/assets/app.js`](assets/app~2ejs.md) · No description yet. · uses 1, used by 0

### Row 2

- [folder `api/assets/controllers`](assets/controllers.md) · No description yet. · uses 0, used by 1
