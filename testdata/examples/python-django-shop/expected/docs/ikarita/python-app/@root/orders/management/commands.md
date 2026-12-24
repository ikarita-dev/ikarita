---
type: Part
title: "Django commands orders/management/commands"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Django project `shop`](../../../@root.md) › [Django app `orders`](../../orders.md) › [folder `orders/management`](../management.md) › Django commands `orders/management/commands`

# Django commands `orders/management/commands`

- Kind: Django commands
- Code: [`orders/management/commands/close_orders.py`](../../../../../../orders/management/commands/close_orders.py)

## What it does

No description yet.

## Entry points and pages

- CLI `manage.py close_orders` · [Python file `orders/management/commands/close_orders.py`](commands/close_orders~2epy.md) · [`orders/management/commands/close_orders.py:6`](../../../../../../orders/management/commands/close_orders.py#L6)

## Uses

- [Django models `orders/models.py`](../models~2epy.md) · exact · 1 relation of a part inside · [`orders/management/commands/close_orders.py:3`](../../../../../../orders/management/commands/close_orders.py#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__orders__models_T2epy["Django models models.py"]:::outside
  python_app___Aroot__orders__management__commands["Django commands commands"]:::this
  python_app___Aroot__orders__management__commands --> python_app___Aroot__orders__models_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  python_app___Aroot__orders__models_T2epy["Django models models.py"]:::outside
  subgraph python_app___Aroot__orders__management__commands ["Django commands commands"]
    python_app___Aroot__orders__management__commands__close_Uorders_T2epy["Python file close_orders.py"]
  end
  python_app___Aroot__orders__management__commands__close_Uorders_T2epy --> python_app___Aroot__orders__models_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `orders/management/commands/close_orders.py`](commands/close_orders~2epy.md) · Closes the orders that nobody paid. · uses 1, used by 0
