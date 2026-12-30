"""Shows the plots and changes them."""
from django.http import HttpResponse, JsonResponse
from django.shortcuts import get_object_or_404, redirect, render
from django.views.decorators.http import require_GET, require_http_methods, require_POST
from django.views.generic import CreateView, DeleteView, DetailView, ListView, UpdateView

from .forms import NoteForm, PlotForm
from .models import Note, Plot, SunnyPlot


class PlotList(ListView):
    def get_queryset(self):
        return Plot.objects.is_free()


class PlotAdd(CreateView):
    form_class = PlotForm
    success_url = "/plots/"


class PlotPage(DetailView):
    model = Plot

    def get_context_data(self, **kwargs):
        found = super().get_context_data(**kwargs)
        found["notes"] = self.object.notes.all()
        return found


class PlotEdit(UpdateView):
    model = Plot
    fields = ["name"]
    success_url = "/plots/"


class PlotRemove(DeleteView):
    model = Plot
    success_url = "/plots/"


@require_GET
def sunny(request):
    names = [plot.name for plot in SunnyPlot.objects.all()]
    return JsonResponse({"names": names})


@require_POST
def close(request, pk):
    get_object_or_404(Plot, pk=pk).close()
    return redirect("/plots/")


@require_GET
def keeper(request, pk):
    """The key of the keeper is in the row of the plot."""
    plot = get_object_or_404(Plot, pk=pk)
    return JsonResponse({"keeper": plot.keeper_id})


@require_POST
def help_with(request, pk):
    plot = get_object_or_404(Plot, pk=pk)
    seen = set()
    seen.add(pk)
    plot.helpers.add(request.user)
    return HttpResponse(len(seen))


@require_GET
def try_note(request, pk):
    """Nothing keeps this note."""
    note = Note(plot_id=pk, text="How it looks")
    return HttpResponse(note.text)


@require_http_methods(["GET", "POST"])
def add_note(request, pk):
    plot = get_object_or_404(Plot, pk=pk)
    if request.method == "POST":
        form = NoteForm(request.POST)
        if form.is_valid():
            note = form.save(commit=False)
            note.plot = plot
            note.save()
            return redirect("/plots/")
    else:
        form = NoteForm()
    return render(request, "note.html", {"form": form})
