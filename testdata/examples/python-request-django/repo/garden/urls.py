"""Gives each part of the garden its address."""
from django.urls import include, path

urlpatterns = [
    path("api/", include("seeds.urls")),
    path("plots/", include("plots.urls")),
]
