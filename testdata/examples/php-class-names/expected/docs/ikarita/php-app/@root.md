---
type: Part
title: "Composer package acme/names"
description: "Shows each way in which PHP code names a class of another file."
x-ikarita-format: "1"
---

[Map](../README.md) › Composer package `acme/names`

# Composer package `acme/names`

- Kind: Composer package
- Output: library
- Code: [`composer.json`](../../../composer.json)

## What it does

The `description` in `composer.json`: Shows each way in which PHP code names a class of another file.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 5 parts inside, 0 related parts outside and 5 relations.

```mermaid
flowchart TB
  subgraph php_app___Aroot ["Composer package acme/names · library"]
    php_app___Aroot__admin["folder admin"]
    php_app___Aroot__legacy["folder legacy"]
    php_app___Aroot__mapped["folder mapped"]
    php_app___Aroot__more["folder more"]
    php_app___Aroot__src["folder src"]
  end
  php_app___Aroot__mapped --> php_app___Aroot__src
  php_app___Aroot__src --> php_app___Aroot__admin
  php_app___Aroot__src --> php_app___Aroot__legacy
  php_app___Aroot__src --> php_app___Aroot__mapped
  php_app___Aroot__src --> php_app___Aroot__more
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `mapped`](@root/mapped.md) · No description yet. · uses 1, used by 1

### Row 2

- [folder `admin`](@root/admin.md) · No description yet. · uses 0, used by 1
- [folder `legacy`](@root/legacy.md) · No description yet. · uses 0, used by 1
- [folder `more`](@root/more.md) · No description yet. · uses 0, used by 1
- [folder `src`](@root/src.md) · No description yet. · uses 4, used by 1
