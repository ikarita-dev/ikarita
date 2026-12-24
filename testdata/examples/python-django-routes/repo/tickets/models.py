"""The tickets."""
from django.db import models


class Ticket(models.Model):
    day = models.DateField()
