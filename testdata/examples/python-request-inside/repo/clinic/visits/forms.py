from django import forms

from clinic.visits.models import Visit


class VisitForm(forms.ModelForm):
    class Meta:
        model = Visit
        fields = ["doctor", "starts_at"]
