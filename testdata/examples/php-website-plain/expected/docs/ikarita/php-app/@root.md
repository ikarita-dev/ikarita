---
type: Part
title: "PHP website ."
description: "The first page of the price list: it shows the prices of today."
x-ikarita-format: "1"
---

[Map](../README.md) › PHP website `.`

# PHP website `.`

- Kind: PHP website
- Code: [`web/index.php`](../../../web/index.php)

## What it does

> The first page of the price list: it shows the prices of today.

Not on the map: 1 script.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 3 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph php_app___Aroot ["PHP website ."]
    php_app___Aroot__lib["folder lib"]
    php_app___Aroot__tools["folder tools"]
    php_app___Aroot__web["static folder web"]
  end
  php_app___Aroot__web --> php_app___Aroot__lib
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `tools`](@root/tools.md) · No description yet. · uses 0, used by 0
- [static folder `web`](@root/web.md) · Static folder: files `1 .css`. · uses 1, used by 0

### Row 2

- [folder `lib`](@root/lib.md) · No description yet. · uses 0, used by 1
