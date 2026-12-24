import os

DATABASES = {"default": {"ENGINE": "django.db.backends.sqlite3"}}
if os.environ.get("DB") == "postgres":
    DATABASES = {"default": {"ENGINE": "django.db.backends.postgresql"}}
