---
type: Part
title: "Airflow DAG weekly_report"
description: "Airflow DAG."
x-ikarita-format: "1"
---

[Map](../README.md) › Airflow DAG `weekly_report`

# Airflow DAG `weekly_report`

- Kind: Airflow DAG
- Role: job
- Code: [`dags/weekly_report.py:5`](../../../dags/weekly_report.py#L5)

## What it does

- Schedule: `0 6 * * 1`
- Schedule file: [`dags/weekly_report.py`](../../../dags/weekly_report.py)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Airflow project `.`](../python-app/@root.md) · exact · 1 relation of a part inside · [`dags/weekly_report.py:5`](../../../dags/weekly_report.py#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__airflow_dag_weekly_Ureport>"Airflow DAG weekly_report"]:::this
  python_app___Aroot("Airflow project . · binary")
  job__airflow_dag_weekly_Ureport --> python_app___Aroot
  classDef this stroke-width:3px
```
