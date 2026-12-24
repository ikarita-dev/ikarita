---
type: Part
title: "folder orders/management"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Django project `shop`](../../@root.md) › [Django app `orders`](../orders.md) › folder `orders/management`

# folder `orders/management`

- Kind: folder
- Code: [`orders/management/commands/close_orders.py`](../../../../../orders/management/commands/close_orders.py)

## What it does

No description yet.

## Entry points and pages

- CLI `manage.py close_orders` · [Python file `orders/management/commands/close_orders.py`](management/commands/close_orders~2epy.md) · [`orders/management/commands/close_orders.py:6`](../../../../../orders/management/commands/close_orders.py#L6)

## Uses

- [Django models `orders/models.py`](models~2epy.md) · exact · 1 relation of a part inside · [`orders/management/commands/close_orders.py:3`](../../../../../orders/management/commands/close_orders.py#L3)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__orders__models_T2epy["Django models models.py"]
  python_app___Aroot__orders__management["folder management"]:::this
  python_app___Aroot__orders__management --> python_app___Aroot__orders__models_T2epy
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  python_app___Aroot__orders__models_T2epy["Django models models.py"]:::outside
  subgraph python_app___Aroot__orders__management ["folder management"]
    python_app___Aroot__orders__management__commands["Django commands commands"]
  end
  python_app___Aroot__orders__management__commands --> python_app___Aroot__orders__models_T2epy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Django commands `orders/management/commands`](management/commands.md) · No description yet. · uses 1, used by 0
