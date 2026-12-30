//! The tags of a row with the package `taggit` and a model of the app between
//! the two (33m): who writes this table, and who makes a new tag.

use super::django_views::whole;

const MODELS: &str = "\
from django.db import models
from taggit.managers import TaggableManager
from taggit.models import GenericTaggedItemBase, TagBase
class Tag(TagBase):
    color = models.CharField(max_length=9)
class Tagged(GenericTaggedItemBase):
    tag = models.ForeignKey(Tag, on_delete=models.CASCADE)
class Item(models.Model):
    name = models.CharField(max_length=9)
    tags = TaggableManager(blank=True, through=Tagged)
";

/// The addresses of an app whose form has this field of the tags.
fn with(field: &str) -> Vec<String> {
    let views = format!(
        "from django import forms\nfrom django.http import HttpResponse\nfrom taggit.forms import TagField\nfrom .models import Item, Tag\nclass Own(forms.ModelForm):\n    {field}\n    class Meta:\n        model = Item\n        fields = ['name', 'tags']\n    def save(self, commit=True):\n        row = super().save(commit=False)\n        if commit:\n            row.save()\n            self.save_m2m()\n        return row\ndef add(request):\n    form = Own(request.POST)\n    form.save()\n    return HttpResponse()\ndef edit(request, pk):\n    form = Own(instance=Item.objects.get(pk=pk))\n    return HttpResponse(form)\ndef pick(pk=None):\n    if not pk:\n        return Item()\n    return Item.objects.get(pk=pk)\ndef both(request, pk=None):\n    form = Own(instance=pick(pk))\n    return HttpResponse(form)\ndef drop(request, pk):\n    Item.objects.get(pk=pk).delete()\n    return HttpResponse()\n"
    );
    whole(&[
        ("site/settings.py", "ROOT_URLCONF = 'site.urls'\n"),
        (
            "site/urls.py",
            "from django.urls import path\nfrom stock import views\nurlpatterns = [path('both/', views.both), path('add/', views.add), path('drop/<int:pk>/', views.drop), path('edit/<int:pk>/', views.edit)]\n",
        ),
        ("stock/models.py", MODELS),
        ("stock/views.py", &views),
    ])
}

/// The row can be a new one, and a new row has no tags: no line says that the
/// form reads them. A choice of the tags reads the list of them.
fn both(others: &str) -> String {
    format!("ANY /both/ reads item{others}; writes ")
}
const DROP: &str = "ANY /drop/<int:pk>/ reads item; writes item";
/// The form shows the tags that the row has.
const EDIT: &str = "ANY /edit/<int:pk>/ reads item, tag, tagged; writes ";

#[test]
fn a_form_that_joins_the_tags_by_itself_writes_them() {
    let expected = [
        "ANY /add/ reads tag, tagged; writes item, tag, tagged".to_owned(),
        both(""),
        DROP.to_owned(),
        EDIT.to_owned(),
    ];
    assert_eq!(with("tags = TagField(required=False)"), expected);
    // A form of Django makes the same field when the code has none.
    assert_eq!(with("pass"), expected);
}

/// A person can only choose a tag that is there.
#[test]
fn a_choice_of_the_tags_makes_no_new_tag() {
    assert_eq!(
        with("tags = forms.ModelMultipleChoiceField(queryset=Tag.objects.all())"),
        [
            "ANY /add/ reads tag, tagged; writes item, tagged",
            both(", tag").as_str(),
            DROP,
            EDIT
        ]
    );
}
