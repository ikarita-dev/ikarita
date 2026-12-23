---
type: Part
title: "Symfony commands src/Command"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `library`](../../@root.md) › [folder `src`](../src.md) › Symfony commands `src/Command`

# Symfony commands `src/Command`

- Kind: Symfony commands
- Code: [`src/Command/CountCommand.php`](../../../../../src/Command/CountCommand.php)

## What it does

No description yet.

## Entry points and pages

- CLI `app:count` · [PHP file `src/Command/CountCommand.php`](+c+ommand/+c+ount+c+ommand~2ephp.md) · [`src/Command/CountCommand.php:7`](../../../../../src/Command/CountCommand.php#L7)
- CLI `app:remind` · [PHP file `src/Command/RemindCommand.php`](+c+ommand/+r+emind+c+ommand~2ephp.md) · [`src/Command/RemindCommand.php:10`](../../../../../src/Command/RemindCommand.php#L10)
- CLI `loan:close` · [PHP file `src/Command/LoanCommands.php`](+c+ommand/+l+oan+c+ommands~2ephp.md) · [`src/Command/LoanCommands.php:10`](../../../../../src/Command/LoanCommands.php#L10)

## Uses

- [folder `src/Mail`](+m+ail.md) · exact · 1 relation of a part inside · [`src/Command/RemindCommand.php:5`](../../../../../src/Command/RemindCommand.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pc_Pommand["Symfony commands Command"]:::this
  php_app___Aroot__src___Pm_Pail["folder Mail"]
  php_app___Aroot__src___Pc_Pommand --> php_app___Aroot__src___Pm_Pail
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__src___Pm_Pail["folder Mail"]:::outside
  subgraph php_app___Aroot__src___Pc_Pommand ["Symfony commands Command"]
    php_app___Aroot__src___Pc_Pommand___Pc_Pount_Pc_Pommand_T2ephp["PHP file CountCommand.php"]
    php_app___Aroot__src___Pc_Pommand___Pl_Poan_Pc_Pommands_T2ephp["PHP file LoanCommands.php"]
    php_app___Aroot__src___Pc_Pommand___Pr_Pemind_Pc_Pommand_T2ephp["PHP file RemindCommand.php"]
  end
  php_app___Aroot__src___Pc_Pommand___Pr_Pemind_Pc_Pommand_T2ephp --> php_app___Aroot__src___Pm_Pail
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Command/CountCommand.php`](+c+ommand/+c+ount+c+ommand~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `src/Command/LoanCommands.php`](+c+ommand/+l+oan+c+ommands~2ephp.md) · No description yet. · uses 0, used by 0
- [PHP file `src/Command/RemindCommand.php`](+c+ommand/+r+emind+c+ommand~2ephp.md) · No description yet. · uses 1, used by 0
