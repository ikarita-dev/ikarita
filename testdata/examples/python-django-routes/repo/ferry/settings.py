"""The settings of the site."""
import os
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parent.parent
INSTALLED_APPS = ["django.contrib.admin", "rest_framework", "allauth", "tickets", "boats"]
ROOT_URLCONF = "ferry.urls"
REPORTS_PATH = os.environ["REPORTS_PATH"]
TEMPLATES = [
    {
        "BACKEND": "django.template.backends.django.DjangoTemplates",
        "DIRS": [BASE_DIR / "templates"],
        "APP_DIRS": True,
    },
]
