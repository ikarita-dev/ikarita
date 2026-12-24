"""Gives each part of the site its address."""
from django.conf import settings
from django.conf.urls.i18n import i18n_patterns
from django.contrib import admin
from django.urls import include, path, re_path
from django.views.generic import RedirectView, TemplateView

from boats import urls as boats_urls
from boats.api import router
from tickets import views

urlpatterns = [
    path("", views.home, name="home"),
    path("admin/", admin.site.urls),
    path("accounts/", include("allauth.urls")),
    path("boats/", include(boats_urls)),
    path("api/", include(router.urls)),
    path("about/", TemplateView.as_view(template_name="about.html")),
    path("old/", RedirectView.as_view(url="/")),
    path(settings.REPORTS_PATH, views.report),
    re_path(r"^tickets/(?P<code>[A-Z0-9]{6})/$", views.ticket),
]

urlpatterns += i18n_patterns(
    path("tickets/", include(("tickets.urls", "tickets"), namespace="tickets")),
)
