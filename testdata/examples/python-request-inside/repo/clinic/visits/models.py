from django.db import models


class Doctor(models.Model):
    name = models.CharField(max_length=80)


class Visit(models.Model):
    doctor = models.ForeignKey(Doctor, on_delete=models.CASCADE)
    starts_at = models.DateTimeField()
    is_open = models.BooleanField(default=True)
