from django.db import models

from clinic.visits.models import Visit


class Bill(models.Model):
    visit = models.ForeignKey(Visit, on_delete=models.CASCADE)
    amount = models.IntegerField()
    is_paid = models.BooleanField(default=False)
