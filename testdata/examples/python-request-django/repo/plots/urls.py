"""The addresses of the plots."""
from django.urls import path

from . import views

urlpatterns = [
    path("", views.PlotList.as_view()),
    path("new/", views.PlotAdd.as_view()),
    path("sunny/", views.sunny),
    path("<int:pk>/", views.PlotPage.as_view()),
    path("<int:pk>/edit/", views.PlotEdit.as_view()),
    path("<int:pk>/remove/", views.PlotRemove.as_view()),
    path("<int:pk>/close/", views.close),
    path("<int:pk>/keeper/", views.keeper),
    path("<int:pk>/help/", views.help_with),
    path("<int:pk>/try/", views.try_note),
    path("<int:pk>/note/", views.add_note),
]
