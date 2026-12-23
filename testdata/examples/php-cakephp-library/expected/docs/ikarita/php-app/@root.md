---
type: Part
title: "CakePHP app ."
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › CakePHP app `.`

# CakePHP app `.`

- Kind: CakePHP app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `cakephp/cakephp`

## What it does

No description yet.

Not on the map: 1 script, 3 configuration files.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 3 parts inside, 0 related parts outside and 2 relations.

```mermaid
flowchart TB
  subgraph php_app___Aroot ["CakePHP app . · website"]
    php_app___Aroot__plugins["CakePHP plugins plugins"]
    php_app___Aroot__src["folder src"]
    php_app___Aroot__webroot["static folder webroot"]
  end
  php_app___Aroot__plugins -.-> php_app___Aroot__src
  php_app___Aroot__src -.-> php_app___Aroot__plugins
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [CakePHP plugins `plugins`](@root/plugins.md) · No description yet. · uses 1, used by 1
- [static folder `webroot`](@root/webroot.md) · Static folder: files `1 .css`. · uses 0, used by 0

### Row 2

- [folder `src`](@root/src.md) · No description yet. · uses 1, used by 1
