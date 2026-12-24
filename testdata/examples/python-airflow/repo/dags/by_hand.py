"""Repairs one day. A person starts it."""
from airflow import DAG

dag = DAG("repair_a_day", schedule=None)
