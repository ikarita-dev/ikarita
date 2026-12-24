---
type: Part
title: "folder plugins/Seeds"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `garden`](../../@root.md) › [CakePHP plugins `plugins`](../plugins.md) › folder `plugins/Seeds`

# folder `plugins/Seeds`

- Kind: folder
- Code: [`plugins/Seeds/src/Command/SortCommand.php`](../../../../../plugins/Seeds/src/Command/SortCommand.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /seeds/packets` · [PHP file `plugins/Seeds/src/Controller/PacketsController.php`](+s+eeds/src/+c+ontroller/+p+ackets+c+ontroller~2ephp.md) · [`plugins/Seeds/src/Controller/PacketsController.php:10`](../../../../../plugins/Seeds/src/Controller/PacketsController.php#L10)
- CLI `sort` · [PHP file `plugins/Seeds/src/Command/SortCommand.php`](+s+eeds/src/+c+ommand/+s+ort+c+ommand~2ephp.md) · [`plugins/Seeds/src/Command/SortCommand.php:8`](../../../../../plugins/Seeds/src/Command/SortCommand.php#L8)
- Page `Packets/index.php` · [PHP file `plugins/Seeds/src/Controller/PacketsController.php`](+s+eeds/src/+c+ontroller/+p+ackets+c+ontroller~2ephp.md) · [`plugins/Seeds/templates/Packets/index.php`](../../../../../plugins/Seeds/templates/Packets/index.php)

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
  subgraph php_app___Aroot__plugins___Ps_Peeds ["folder Seeds"]
    php_app___Aroot__plugins___Ps_Peeds__src["folder src"]
    php_app___Aroot__plugins___Ps_Peeds__templates["templates templates"]
  end
  php_app___Aroot__plugins___Ps_Peeds__src --> php_app___Aroot__plugins___Ps_Peeds__templates
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `plugins/Seeds/src`](+s+eeds/src.md) · No description yet. · uses 1, used by 0

### Row 2

- [templates `plugins/Seeds/templates`](+s+eeds/templates.md) · Templates: files `0`. · uses 0, used by 1
