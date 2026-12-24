---
type: Part
title: "Python file dags/daily_sales.py"
description: "Adds up the sales of the day."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Airflow project `.`](../../@root.md) › [folder `dags`](../dags.md) › Python file `dags/daily_sales.py`

# Python file `dags/daily_sales.py`

- Kind: Python file
- Code: [`dags/daily_sales.py`](../../../../../dags/daily_sales.py)

## What it does

> Adds up the sales of the day.

## Entry points and pages

None.

## Uses

- [folder `dags/sales`](sales.md) · exact · 1 relation of a part inside · [`dags/daily_sales.py:7`](../../../../../dags/daily_sales.py#L7)

## Used by

- [Airflow DAG `daily_sales`](../../../job/airflow-dag-daily_sales.md) · exact · runs `daily_sales` · [`dags/daily_sales.py:9`](../../../../../dags/daily_sales.py#L9)

## Neighbours

```mermaid
flowchart TB
  job__airflow_dag_daily_Usales>"Airflow DAG daily_sales"]:::outside
  python_app___Aroot__dags__daily_Usales_T2epy["Python file daily_sales.py"]:::this
  python_app___Aroot__dags__sales["folder sales"]
  job__airflow_dag_daily_Usales --> python_app___Aroot__dags__daily_Usales_T2epy
  python_app___Aroot__dags__daily_Usales_T2epy --> python_app___Aroot__dags__sales
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
