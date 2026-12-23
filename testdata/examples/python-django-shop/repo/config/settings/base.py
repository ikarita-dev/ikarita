"""The settings that each environment shares."""

import os
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parent.parent.parent

SECRET_KEY = os.environ["SHOP_SECRET_KEY"]
INSTALLED_APPS = [
    "django.contrib.admin",
    "django.contrib.staticfiles",
    "rest_framework",
    "orders.apps.OrdersConfig",
    "customers",
    "docs",
]
MIDDLEWARE = [
    "django.middleware.security.SecurityMiddleware",
    "config.middleware.SellerMiddleware",
]
AUTH_USER_MODEL = "customers.Seller"
ROOT_URLCONF = "config.urls"
DATABASES = {
    "default": {
        "ENGINE": "django.db.backends.postgresql",
        "NAME": os.environ.get("DATABASE_NAME", "shop"),
        "PASSWORD": os.environ.get("DATABASE_PASSWORD"),
    }
}
STATIC_URL = "static/"
STATICFILES_DIRS = [BASE_DIR / "static"]
STRIPE_SECRET_KEY = os.environ["STRIPE_SECRET_KEY"]
