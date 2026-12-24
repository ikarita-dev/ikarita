"""The boats and their trips."""
from django.db import models


class Boat(models.Model):
    slug = models.SlugField()


class Trip(models.Model):
    boat = models.ForeignKey(Boat, on_delete=models.CASCADE)
