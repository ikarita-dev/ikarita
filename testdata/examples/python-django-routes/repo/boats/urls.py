"""The addresses of the boats. The timetable is a function of another package."""
from django.urls import path

from . import views
from ferry_times import timetable

urlpatterns = [
    path("<slug:name>/", views.boat),
    path("times/", timetable),
]
