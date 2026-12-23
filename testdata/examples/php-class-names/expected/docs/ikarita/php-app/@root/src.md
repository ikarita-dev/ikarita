---
type: Part
title: "folder src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Composer package `acme/names`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/Base.php`](../../../../src/Base.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [folder `admin`](admin.md) · exact · 1 relation of a part inside · [`src/Everything.php:5`](../../../../src/Everything.php#L5)
- [folder `legacy`](legacy.md) · exact · 1 relation of a part inside · [`src/Everything.php:20`](../../../../src/Everything.php#L20)
- [folder `mapped`](mapped.md) · exact · 1 relation of a part inside · [`src/Everything.php:7`](../../../../src/Everything.php#L7)
- [folder `more`](more.md) · exact · 1 relation of a part inside · [`src/Everything.php:18`](../../../../src/Everything.php#L18)

## Used by

- [folder `mapped`](mapped.md) · exact · 1 relation of a part inside · [`mapped/things.php:8`](../../../../mapped/things.php#L8)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__admin["folder admin"]
  php_app___Aroot__legacy["folder legacy"]
  php_app___Aroot__mapped["folder mapped"]
  php_app___Aroot__more["folder more"]
  php_app___Aroot__src["folder src"]:::this
  php_app___Aroot__mapped --> php_app___Aroot__src
  php_app___Aroot__src --> php_app___Aroot__admin
  php_app___Aroot__src --> php_app___Aroot__legacy
  php_app___Aroot__src --> php_app___Aroot__mapped
  php_app___Aroot__src --> php_app___Aroot__more
  classDef this stroke-width:3px
```

## Inside

This part has 7 parts inside, 4 related parts outside and 11 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Everything.php`](src/+e+verything~2ephp.md) · Names a class in each way that PHP has. · uses 10, used by 0

### Row 2

- [PHP file `src/Base.php`](src/+b+ase~2ephp.md) · The parent class of the example. · uses 0, used by 1
- [PHP file `src/Contract.php`](src/+c+ontract~2ephp.md) · The interface of the example. · uses 0, used by 1
- [PHP file `src/Helper.php`](src/+h+elper~2ephp.md) · The trait of the example. · uses 0, used by 1
- [PHP file `src/Level.php`](src/+l+evel~2ephp.md) · The enum of the example. · uses 0, used by 2
- [PHP file `src/Near.php`](src/+n+ear~2ephp.md) · A class that the code names with the word namespace. · uses 0, used by 1
- [folder `src/Model`](src/+m+odel.md) · No description yet. · uses 0, used by 1
