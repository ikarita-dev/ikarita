"""The settings of the garden."""
INSTALLED_APPS = ["django.contrib.auth", "rest_framework", "people", "plots", "seeds"]
AUTH_USER_MODEL = "people.Member"
ROOT_URLCONF = "garden.urls"
DATABASES = {"default": {"ENGINE": "django.db.backends.sqlite3", "NAME": "garden.db"}}
REST_FRAMEWORK = {
    "DEFAULT_AUTHENTICATION_CLASSES": ["people.badges.BadgeAuthentication"],
}
