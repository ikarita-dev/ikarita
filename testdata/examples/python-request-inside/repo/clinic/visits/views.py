from django.http import JsonResponse
from django.views import View
from django.views.generic import DetailView, ListView

from clinic.visits.forms import VisitForm
from clinic.visits.models import Doctor, Visit


class VisitList(ListView):
    model = Visit


class OneVisit(DetailView):
    model = Visit


class NewVisit(View):
    def post(self, request):
        form = VisitForm(request.POST)
        if not form.is_valid():
            return JsonResponse(form.errors, status=400)
        visit = Visit.objects.create(**form.cleaned_data)
        return JsonResponse({"id": visit.id}, status=201)


def doctors(request):
    names = Doctor.objects.values_list("name", flat=True)
    return JsonResponse({"doctors": list(names)})
