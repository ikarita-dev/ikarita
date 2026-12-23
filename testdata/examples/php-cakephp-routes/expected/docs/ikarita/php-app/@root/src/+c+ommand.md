---
type: Part
title: "CakePHP commands src/Command"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [CakePHP app `garden`](../../@root.md) › [folder `src`](../src.md) › CakePHP commands `src/Command`

# CakePHP commands `src/Command`

- Kind: CakePHP commands
- Code: [`src/Command/CountHarvestsCommand.php`](../../../../../src/Command/CountHarvestsCommand.php)

## What it does

No description yet.

## Entry points and pages

- CLI `count_harvests` · [PHP file `src/Command/CountHarvestsCommand.php`](+c+ommand/+c+ount+h+arvests+c+ommand~2ephp.md) · [`src/Command/CountHarvestsCommand.php:8`](../../../../../src/Command/CountHarvestsCommand.php#L8)
- CLI `garden water` · [PHP file `src/Command/WaterCommand.php`](+c+ommand/+w+ater+c+ommand~2ephp.md) · [`src/Command/WaterCommand.php:11`](../../../../../src/Command/WaterCommand.php#L11)
- CLI `season:open` · [PHP file `src/Command/SeasonCommand.php`](+c+ommand/+s+eason+c+ommand~2ephp.md) · [`src/Command/SeasonCommand.php:8`](../../../../../src/Command/SeasonCommand.php#L8)
- CLI `…` · [PHP file `src/Command/SecretCommand.php`](+c+ommand/+s+ecret+c+ommand~2ephp.md) · [`src/Command/SecretCommand.php:8`](../../../../../src/Command/SecretCommand.php#L8)

## Uses

None.

## Used by

- [PHP file `src/Application.php`](+a+pplication~2ephp.md) · exact · 1 relation of a part inside · [`src/Application.php:6`](../../../../../src/Application.php#L6)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pa_Ppplication_T2ephp["PHP file Application.php"]
  php_app___Aroot__src___Pc_Pommand["CakePHP commands Command"]:::this
  php_app___Aroot__src___Pa_Ppplication_T2ephp --> php_app___Aroot__src___Pc_Pommand
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__src___Pa_Ppplication_T2ephp["PHP file Application.php"]:::outside
  subgraph php_app___Aroot__src___Pc_Pommand ["CakePHP commands Command"]
    php_app___Aroot__src___Pc_Pommand___Pc_Pount_Ph_Parvests_Pc_Pommand_T2ephp["PHP file CountHarvestsCommand.php"]
    php_app___Aroot__src___Pc_Pommand___Ps_Peason_Pc_Pommand_T2ephp["PHP file SeasonCommand.php"]
    php_app___Aroot__src___Pc_Pommand___Ps_Pecret_Pc_Pommand_T2ephp["PHP file SecretCommand.php"]
    php_app___Aroot__src___Pc_Pommand___Pw_Pater_Pc_Pommand_T2ephp["PHP file WaterCommand.php"]
  end
  php_app___Aroot__src___Pa_Ppplication_T2ephp --> php_app___Aroot__src___Pc_Pommand___Pw_Pater_Pc_Pommand_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Command/CountHarvestsCommand.php`](+c+ommand/+c+ount+h+arvests+c+ommand~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `src/Command/SeasonCommand.php`](+c+ommand/+s+eason+c+ommand~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `src/Command/SecretCommand.php`](+c+ommand/+s+ecret+c+ommand~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `src/Command/WaterCommand.php`](+c+ommand/+w+ater+c+ommand~2ephp.md) · Says which beds need water today. · uses 0, used by 1
