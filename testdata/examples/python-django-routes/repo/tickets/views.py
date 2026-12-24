"""Shows, sells and cancels the tickets."""
from django.contrib.auth.decorators import login_required
from django.shortcuts import render
from django.template.loader import render_to_string
from django.views import View
from django.views.decorators.http import require_http_methods, require_POST
from django.views.generic import ListView, UpdateView

from .models import Ticket


def home(request):
    return render(request, "tickets/home.html")


def report(request):
    return render(request, "tickets/report.html")


def ticket(request, code):
    return render(request, f"tickets/{code}.html")


@login_required
@require_POST
def cancel(request, pk):
    text = render_to_string("tickets/cancelled.txt")
    return render(request, "tickets/cancelled.html", {"text": text})


class TicketList(ListView):
    model = Ticket


class TicketEdit(UpdateView):
    model = Ticket
    fields = ["day"]
    template_name = "tickets/edit.html"


class Buy(View):
    def get(self, request):
        return render(request, "tickets/buy.html")

    def post(self, request):
        return render(request, "tickets/bought.html")
