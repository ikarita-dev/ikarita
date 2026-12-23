---
type: Part
title: "folder lib"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [PHP website `.`](../@root.md) › folder `lib`

# folder `lib`

- Kind: folder
- Code: [`lib/config.php`](../../../../lib/config.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [static folder `web`](web.md) · exact · 2 relations of parts inside · [`web/index.php:7`](../../../../web/index.php#L7)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__lib["folder lib"]:::this
  php_app___Aroot__web["static folder web"]
  php_app___Aroot__web --> php_app___Aroot__lib
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  php_app___Aroot__web["static folder web"]:::outside
  subgraph php_app___Aroot__lib ["folder lib"]
    php_app___Aroot__lib__config_T2ephp["PHP file config.php"]
    php_app___Aroot__lib__db_T2ephp["PHP file db.php"]
    php_app___Aroot__lib__format_T2ephp["PHP file format.php"]
  end
  php_app___Aroot__lib__db_T2ephp -.-> php_app___Aroot__lib__config_T2ephp
  php_app___Aroot__web --> php_app___Aroot__lib__db_T2ephp
  php_app___Aroot__web --> php_app___Aroot__lib__format_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `lib/db.php`](lib/db~2ephp.md) · Reads the prices from the database of the shop. · uses 1, used by 1
- [PHP file `lib/format.php`](lib/format~2ephp.md) · No description yet. · uses 0, used by 1

### Row 2

- [PHP file `lib/config.php`](lib/config~2ephp.md) · No description yet. · uses 0, used by 1
