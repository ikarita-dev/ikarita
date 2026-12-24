---
type: Part
title: "Symfony commands src/Command"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `bikes`](../../@root.md) › [folder `src`](../src.md) › Symfony commands `src/Command`

# Symfony commands `src/Command`

- Kind: Symfony commands
- Code: [`src/Command/RepairCommand.php`](../../../../../src/Command/RepairCommand.php)

## What it does

No description yet.

## Entry points and pages

- CLI `bikes:repair` · [PHP file `src/Command/RepairCommand.php`](+c+ommand/+r+epair+c+ommand~2ephp.md) · [`src/Command/RepairCommand.php:11`](../../../../../src/Command/RepairCommand.php#L11)

## Uses

None.

## Used by

- [Symfony schedule `bikes:repair`](../../../job/symfony-schedule-bikes~3arepair.md) · exact · 1 relation of a part inside · [`src/Command/RepairCommand.php:10`](../../../../../src/Command/RepairCommand.php#L10)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pc_Pommand["Symfony commands Command"]:::this
  job__symfony_schedule_bikes_T3arepair>"Symfony schedule bikes:repair"]:::outside
  job__symfony_schedule_bikes_T3arepair --> php_app___Aroot__src___Pc_Pommand
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  job__symfony_schedule_bikes_T3arepair>"Symfony schedule bikes:repair"]:::outside
  subgraph php_app___Aroot__src___Pc_Pommand ["Symfony commands Command"]
    php_app___Aroot__src___Pc_Pommand___Pr_Pepair_Pc_Pommand_T2ephp["PHP file RepairCommand.php"]
  end
  job__symfony_schedule_bikes_T3arepair --> php_app___Aroot__src___Pc_Pommand___Pr_Pepair_Pc_Pommand_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Command/RepairCommand.php`](+c+ommand/+r+epair+c+ommand~2ephp.md) · No description yet. · uses 0, used by 1
