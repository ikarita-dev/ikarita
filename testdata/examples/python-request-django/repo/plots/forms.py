"""The forms of a plot and of its notes."""
from django import forms

from .models import Note, Plot


class PlotForm(forms.ModelForm):
    class Meta:
        model = Plot
        fields = ["name", "keeper"]


class NoteForm(forms.ModelForm):
    class Meta:
        model = Note
        fields = ["text"]
