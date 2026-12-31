import os

from celery.schedules import crontab

ROOT_URLCONF = "clinic.urls"
INSTALLED_APPS = [
    "django.contrib.auth",
    "django.contrib.contenttypes",
    "rest_framework",
    "clinic.visits",
    "clinic.bills",
]
DATABASES = {
    "default": {
        "ENGINE": "django.db.backends.postgresql",
        "NAME": "clinic",
        "PASSWORD": os.environ.get("CLINIC_DATABASE_PASSWORD"),
    }
}
CELERY_BEAT_SCHEDULE = {
    "remind-of-visits": {
        "task": "clinic.visits.tasks.remind_of_visits",
        "schedule": crontab(hour=8, minute=0),
    },
    "close-old-visits": {
        "task": "clinic.visits.tasks.close_old_visits",
        "schedule": crontab(hour=1, minute=0),
    },
    "send-open-bills": {
        "task": "clinic.bills.tasks.send_open_bills",
        "schedule": crontab(hour=9, minute=0),
    },
    "check-payments": {
        "task": "clinic.bills.tasks.check_payments",
        "schedule": crontab(minute=30),
    },
    "drop-draft-bills": {
        "task": "clinic.bills.tasks.drop_draft_bills",
        "schedule": crontab(hour=2, minute=0),
    },
    "delete-visits-of-nobody": {
        "task": "clinic.visits.tasks.delete_visits_of_nobody",
        "schedule": crontab(hour=3, minute=0),
    },
    "count-free-hours": {
        "task": "clinic.visits.tasks.count_free_hours",
        "schedule": crontab(minute=0),
    },
}
