---
type: Part
title: "Python file orders/management/commands/close_orders.py"
description: "Closes the orders that nobody paid."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Django project `shop`](../../../../@root.md) › [Django app `orders`](../../../orders.md) › [folder `orders/management`](../../management.md) › [Django commands `orders/management/commands`](../commands.md) › Python file `orders/management/commands/close_orders.py`

# Python file `orders/management/commands/close_orders.py`

- Kind: Python file
- Code: [`orders/management/commands/close_orders.py`](../../../../../../../orders/management/commands/close_orders.py)

## What it does

> Closes the orders that nobody paid.

## Entry points and pages

- CLI `manage.py close_orders` · [`orders/management/commands/close_orders.py:6`](../../../../../../../orders/management/commands/close_orders.py#L6)

## Uses

- [Django models `orders/models.py`](../../models~2epy.md) · exact · import · [`orders/management/commands/close_orders.py:3`](../../../../../../../orders/management/commands/close_orders.py#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  python_app___Aroot__orders__management__commands__close_Uorders_T2epy["Python file close_orders.py"]:::this
  python_app___Aroot__orders__models_T2epy["Django models models.py"]:::outside
  python_app___Aroot__orders__management__commands__close_Uorders_T2epy --> python_app___Aroot__orders__models_T2epy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
