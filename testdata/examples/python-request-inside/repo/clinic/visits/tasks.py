from celery import shared_task
from django.utils import timezone

from clinic.visits.models import Visit


@shared_task
def remind_of_visits():
    return Visit.objects.filter(is_open=True).count()


@shared_task
def close_old_visits():
    Visit.objects.filter(starts_at__lt=timezone.now()).update(is_open=False)


@shared_task
def count_free_hours():
    return Visit.objects.filter(is_open=False).count()


@shared_task
def delete_visits_of_nobody():
    Visit.objects.filter(doctor=None).delete()
