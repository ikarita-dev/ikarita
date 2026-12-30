"""Starts the seeds with their signals."""
from django.apps import AppConfig


class SeedsConfig(AppConfig):
    name = "seeds"

    def ready(self):
        from . import signals
