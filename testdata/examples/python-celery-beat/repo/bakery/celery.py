"""Starts Celery and says when each task runs."""
from datetime import timedelta

from celery import Celery
from celery.schedules import crontab

from bakery.settings import SLOW
from bakery.tasks import count_flour

app = Celery("bakery")

app.conf.beat_schedule = {
    "close-the-day": {
        "task": "bakery.tasks.close_day",
        "schedule": crontab(hour=19, minute=30),
    },
    "look-for-orders": {"task": "orders", "schedule": 30.0},
    "bake-bread": {"task": "bakery.tasks.bake", "schedule": timedelta(hours=4)},
    "send-the-report": {"task": "bakery_reports.tasks.send", "schedule": crontab(minute=0)},
    "slow-work": {"task": "bakery.tasks.bake", "schedule": SLOW},
}


@app.on_after_finalize.connect
def add_more(sender, **kwargs):
    sender.add_periodic_task(crontab(minute="*/15"), count_flour.s())
