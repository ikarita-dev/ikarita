"""The packets of seeds. `Note` is another table than the one of the plots."""
from django.conf import settings
from django.db import models


class Kind(models.Model):
    name = models.CharField(max_length=40)


class Packet(models.Model):
    owner = models.ForeignKey(settings.AUTH_USER_MODEL, on_delete=models.CASCADE)
    kinds = models.ManyToManyField(Kind)
    grams = models.IntegerField(default=0)


class Note(models.Model):
    packet = models.ForeignKey(Packet, on_delete=models.CASCADE)
    text = models.TextField()


class Stock(models.Model):
    packet = models.OneToOneField(Packet, on_delete=models.CASCADE)
    grams = models.IntegerField(default=0)


class Change(models.Model):
    text = models.TextField()
