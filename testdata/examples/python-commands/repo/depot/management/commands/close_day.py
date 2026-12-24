"""Closes the day in the books."""
from django.core.management.base import BaseCommand

from ._shared import Quiet


class Command(Quiet, BaseCommand):
    help = "Closes the day."

    def handle(self, *args, **options):
        pass
