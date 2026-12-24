---
type: Part
title: "Airflow DAG daily_sales"
description: "Airflow DAG."
x-ikarita-format: "1"
---

[Map](../README.md) › Airflow DAG `daily_sales`

# Airflow DAG `daily_sales`

- Kind: Airflow DAG
- Role: job
- Code: [`dags/daily_sales.py:9`](../../../dags/daily_sales.py#L9)

## What it does

- Schedule: `@daily`
- Schedule file: [`dags/daily_sales.py`](../../../dags/daily_sales.py)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Airflow project `.`](../python-app/@root.md) · exact · 1 relation of a part inside · [`dags/daily_sales.py:9`](../../../dags/daily_sales.py#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__airflow_dag_daily_Usales>"Airflow DAG daily_sales"]:::this
  python_app___Aroot("Airflow project . · binary")
  job__airflow_dag_daily_Usales --> python_app___Aroot
  classDef this stroke-width:3px
```
