"""The members of the garden, and the badges of their programs."""
from django.contrib.auth.models import AbstractUser
from django.db import models


class Member(AbstractUser):
    phone = models.CharField(max_length=20)


class Badge(models.Model):
    member = models.ForeignKey(Member, on_delete=models.CASCADE)
    text = models.CharField(max_length=64)
