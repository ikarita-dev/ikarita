from django.urls import path

from clinic.visits import views

urlpatterns = [
    path("", views.VisitList.as_view()),
    path("new/", views.NewVisit.as_view()),
    path("<int:pk>/", views.OneVisit.as_view()),
    path("doctors/", views.doctors),
]
