from django.contrib.auth.models import AbstractUser
from django.db import models


class Customer(models.Model):
    """A person who buys."""


class Seller(AbstractUser):
    """A person who sells."""
