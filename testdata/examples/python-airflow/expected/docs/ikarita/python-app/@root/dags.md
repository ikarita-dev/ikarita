---
type: Part
title: "folder dags"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Airflow project `.`](../@root.md) › folder `dags`

# folder `dags`

- Kind: folder
- Code: [`dags/by_hand.py`](../../../../dags/by_hand.py)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Airflow DAG `daily_sales`](../../job/airflow-dag-daily_sales.md) · exact · 1 relation of a part inside · [`dags/daily_sales.py:9`](../../../../dags/daily_sales.py#L9)
- [Airflow DAG `weekly_report`](../../job/airflow-dag-weekly_report.md) · exact · 1 relation of a part inside · [`dags/weekly_report.py:5`](../../../../dags/weekly_report.py#L5)

## Neighbours

```mermaid
flowchart TB
  job__airflow_dag_daily_Usales>"Airflow DAG daily_sales"]:::outside
  job__airflow_dag_weekly_Ureport>"Airflow DAG weekly_report"]:::outside
  python_app___Aroot__dags["folder dags"]:::this
  job__airflow_dag_daily_Usales --> python_app___Aroot__dags
  job__airflow_dag_weekly_Ureport --> python_app___Aroot__dags
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  job__airflow_dag_daily_Usales>"Airflow DAG daily_sales"]:::outside
  job__airflow_dag_weekly_Ureport>"Airflow DAG weekly_report"]:::outside
  subgraph python_app___Aroot__dags ["folder dags"]
    python_app___Aroot__dags__by_Uhand_T2epy["Python file by_hand.py"]
    python_app___Aroot__dags__daily_Usales_T2epy["Python file daily_sales.py"]
    python_app___Aroot__dags__weekly_Ureport_T2epy["Python file weekly_report.py"]
    python_app___Aroot__dags__sales["folder sales"]
  end
  job__airflow_dag_daily_Usales --> python_app___Aroot__dags__daily_Usales_T2epy
  job__airflow_dag_weekly_Ureport --> python_app___Aroot__dags__weekly_Ureport_T2epy
  python_app___Aroot__dags__daily_Usales_T2epy --> python_app___Aroot__dags__sales
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Python file `dags/by_hand.py`](dags/by_hand~2epy.md) · Repairs one day. · uses 0, used by 0
- [Python file `dags/daily_sales.py`](dags/daily_sales~2epy.md) · Adds up the sales of the day. · uses 1, used by 1
- [Python file `dags/weekly_report.py`](dags/weekly_report~2epy.md) · Writes the report of the week. · uses 0, used by 1

### Row 2

- [folder `dags/sales`](dags/sales.md) · No description yet. · uses 0, used by 1
