//! The views of Django and of its REST framework that are classes (33m): what
//! the framework does by itself for each method and for each action.

use std::collections::BTreeSet;

use super::{facts_in, short, starts, tables};

const MODELS: &str = "\
from django.db import models
class Shop(models.Model):
    name = models.CharField(max_length=9)
class Tag(models.Model):
    word = models.CharField(max_length=9)
class Item(models.Model):
    shop = models.ForeignKey(Shop, models.CASCADE)
    tags = models.ManyToManyField(Tag)
    @property
    def notes(self):
        return Note.objects.filter(item=self)
class Note(models.Model):
    item = models.ForeignKey(Item, on_delete=models.CASCADE)
";

/// The tables of each address of an app, through all its steps:
/// `GET /items/ reads a, b; writes c`.
pub(super) fn whole(files: &[(&str, &str)]) -> Vec<String> {
    let mut all = files.to_vec();
    all.extend([
        ("requirements.txt", "django\ndjangorestframework\n"),
        ("stock/__init__.py", ""),
    ]);
    let facts = facts_in(&all);
    let mut found = Vec::new();
    for start in &facts.starts {
        let mut seen = BTreeSet::new();
        let mut next: Vec<String> = start.to.iter().map(short).collect();
        while let Some(own) = next.pop() {
            let steps = facts.steps.iter().filter(|step| short(&step.from) == own);
            let steps: Vec<String> = steps.map(|step| short(&step.to)).collect();
            if seen.insert(own) {
                next.extend(steps);
            }
        }
        let lines = tables(&facts);
        let of = |sign: &str| {
            let own = lines.iter().filter_map(|line| {
                let (from, rest) = line.split_once(&format!(" {sign} "))?;
                let (table, _) = rest.split_once(" :")?;
                seen.contains(from)
                    .then(|| table.trim_start_matches("stock_"))
            });
            let own: BTreeSet<&str> = own.collect();
            own.into_iter().collect::<Vec<_>>().join(", ")
        };
        let label = start.label.replace("/stock", "");
        found.push(format!(
            "{label} reads {}; writes {}",
            of("reads"),
            of("writes")
        ));
    }
    found.sort();
    found
}

const SETTINGS: &str = "ROOT_URLCONF = 'site.urls'\n";

/// The view `Page` of Django with these lines.
fn page(code: &str) -> Vec<String> {
    let views = format!(
        "from django.views import generic\nfrom django import forms\nfrom .models import Item, Note, Shop, Tag\n{code}"
    );
    whole(&[
        ("site/settings.py", SETTINGS),
        (
            "site/urls.py",
            "from django.urls import path\nfrom stock.views import Page\nurlpatterns = [path('page', Page.as_view())]\n",
        ),
        ("stock/models.py", MODELS),
        ("stock/views.py", &views),
    ])
}

/// The set of views `Page` of the REST framework with these lines.
fn set(code: &str) -> Vec<String> {
    let views = format!(
        "from rest_framework import serializers, viewsets\nfrom rest_framework.decorators import action\nfrom .models import Item, Note, Shop, Tag\n{code}"
    );
    whole(&[
        ("site/settings.py", SETTINGS),
        (
            "site/urls.py",
            "from django.urls import include, path\nfrom rest_framework.routers import SimpleRouter\nfrom stock.views import Page\nrouter = SimpleRouter()\nrouter.register('items', Page)\nurlpatterns = [path('', include(router.urls))]\n",
        ),
        ("stock/models.py", MODELS),
        ("stock/views.py", &views),
    ])
}

#[test]
fn what_each_view_of_django_does() {
    for (code, expected) in [
        (
            "class Page(generic.ListView):\n    model = Item\n",
            &["GET /page reads item; writes "][..],
        ),
        (
            "class Page(generic.DetailView):\n    queryset = Item.objects.select_related('shop')\n",
            &["GET /page reads item, shop; writes "],
        ),
        // The form shows the shops and the tags that a person can choose.
        (
            "class Page(generic.CreateView):\n    model = Item\n    fields = ['shop', 'tags']\n",
            &[
                "GET /page reads shop, tag; writes ",
                "POST /page reads item_tags, shop, tag; writes item, item_tags",
            ],
        ),
        (
            "class Page(generic.DeleteView):\n    model = Note\n",
            &[
                "GET /page reads note; writes ",
                "POST /page reads note; writes note",
            ],
        ),
    ] {
        assert_eq!(page(code), expected, "{code}");
    }
}

#[test]
fn a_method_of_the_app_takes_the_place_of_the_one_of_django() {
    let base = "class Base(generic.ListView):\n    model = Item\n    def get_queryset(self):\n        return self.rows()\n    def rows(self):\n        return Tag.objects.all()\n";
    let own = "class Page(Base):\n    def rows(self):\n        return Note.objects.all()\n";
    let other = "class Other(Base):\n    def rows(self):\n        return Shop.objects.all()\n";
    assert_eq!(
        page(&format!("{base}{own}{other}")),
        ["GET /page reads note; writes "]
    );
    // `form_valid` with no `super()` saves nothing.
    let code = "class Page(generic.CreateView):\n    model = Note\n    fields = []\n    def form_valid(self, form):\n        return Tag.objects.count()\n";
    assert_eq!(
        page(code),
        ["GET /page reads ; writes ", "POST /page reads tag; writes "]
    );
}

#[test]
fn each_action_of_the_rest_framework() {
    let code = "\
class ItemSerializer(serializers.ModelSerializer):
    class Meta:
        model = Item
        fields = ['shop']
class Page(viewsets.ModelViewSet):
    queryset = Item.objects.all()
    serializer_class = ItemSerializer
    @action(detail=True)
    def tags(self, request, pk):
        return self.get_object().tags.all()
";
    assert_eq!(
        set(code),
        [
            "DELETE /items/{pk}/ reads item, note; writes item, item_tags, note",
            "GET /items/ reads item; writes ",
            "GET /items/{pk}/ reads item; writes ",
            "GET /items/{pk}/tags/ reads item, item_tags, tag; writes ",
            "PATCH /items/{pk}/ reads item, shop; writes item",
            "POST /items/ reads shop; writes item",
            "PUT /items/{pk}/ reads item, shop; writes item",
        ]
    );
}

#[test]
fn what_a_serializer_shows() {
    let view = "class Page(viewsets.ReadOnlyModelViewSet):\n    queryset = Item.objects.all()\n    serializer_class = Own\n";
    let list = |own: &str| {
        let found = set(&format!("{own}{view}"));
        assert_eq!(found.len(), 2);
        found[0].clone()
    };
    for (fields, expected) in [
        // The key of the shop is in the row of the item.
        ("        fields = ['id', 'shop']\n", "item"),
        ("        fields = ['id', 'tags']\n", "item, item_tags, tag"),
        ("        fields = ['id', 'notes']\n", "item, note"),
        ("        fields = '__all__'\n", "item, item_tags, tag"),
        ("        exclude = ['tags']\n", "item"),
    ] {
        let own = format!(
            "class Own(serializers.ModelSerializer):\n    class Meta:\n        model = Item\n{fields}"
        );
        assert_eq!(
            list(&own),
            format!("GET /items/ reads {expected}; writes "),
            "{fields}"
        );
    }
    for (field, expected) in [
        ("shop = Inner()", "item, shop"),
        ("shop = Inner(write_only=True)", "item"),
        (
            "shop = serializers.CharField(source='shop.name')",
            "item, shop",
        ),
        (
            "tags = serializers.PrimaryKeyRelatedField(many=True)",
            "item, item_tags, tag",
        ),
        ("shop = serializers.SerializerMethodField()", "item, note"),
    ] {
        let own = format!(
            "class Inner(serializers.ModelSerializer):\n    class Meta:\n        model = Shop\n        fields = ['name']\nclass Own(serializers.ModelSerializer):\n    {field}\n    class Meta:\n        model = Item\n        fields = ['id', 'shop']\n    def get_shop(self, item):\n        return Note.objects.count()\n"
        );
        assert_eq!(
            list(&own),
            format!("GET /items/ reads {expected}; writes "),
            "{field}"
        );
    }
}

/// A serializer has a field of its base only when `fields` names it.
#[test]
fn a_field_of_a_base_that_the_serializer_does_not_name() {
    let own = |fields: &str| {
        let code = format!(
            "class Base(serializers.ModelSerializer):\n    tags = serializers.StringRelatedField(many=True)\n    class Meta:\n        model = Item\n        fields = ['tags']\nclass Own(Base):\n    class Meta:\n        model = Item\n        fields = [{fields}]\nclass Page(viewsets.ReadOnlyModelViewSet):\n    queryset = Item.objects.all()\n    serializer_class = Own\n"
        );
        set(&code)[0].clone()
    };
    assert_eq!(own("'id'"), "GET /items/ reads item; writes ");
    assert_eq!(
        own("'tags'"),
        "GET /items/ reads item, item_tags, tag; writes "
    );
}

const TWO: &str = "\
class Short(serializers.ModelSerializer):
    class Meta:
        model = Item
        fields = ['id']
class Long(serializers.ModelSerializer):
    class Meta:
        model = Item
        fields = ['id', 'tags']
class Page(viewsets.ReadOnlyModelViewSet):
    queryset = Item.objects.all()
    def get_serializer_class(self):
";

#[test]
fn the_action_chooses_the_serializer() {
    let code = format!(
        "{TWO}        if self.action == 'retrieve':\n            return Long\n        return Short\n"
    );
    assert_eq!(
        set(&code),
        [
            "GET /items/ reads item; writes ",
            "GET /items/{pk}/ reads item, item_tags, tag; writes ",
        ]
    );
}

/// The request can have the one value and the other one.
#[test]
fn a_value_of_the_request_chooses_the_serializer() {
    let code = format!(
        "{TWO}        if self.request.query_params.get('full'):\n            return Long\n        return Short\n"
    );
    assert_eq!(
        set(&code),
        [
            "GET /items/ reads item, item_tags, tag; writes ",
            "GET /items/{pk}/ reads item, item_tags, tag; writes ",
        ]
    );
}

#[test]
fn the_token_class_that_the_settings_name() {
    let views = "from rest_framework.views import APIView\nfrom .models import Tag\nclass Page(APIView):\n    def get(self, request):\n        return Tag.objects.count()\n";
    let sign = "from rest_framework.authentication import TokenAuthentication\nfrom .models import Shop\nclass Sign(TokenAuthentication):\n    def authenticate(self, request):\n        return Shop.objects.get(name=request)\nclass Other(TokenAuthentication):\n    def authenticate(self, request):\n        return Item.objects.first()\n";
    let settings = "ROOT_URLCONF = 'site.urls'\nREST_FRAMEWORK = {'DEFAULT_AUTHENTICATION_CLASSES': ['stock.sign.Sign']}\n";
    let urls = "from django.urls import path\nfrom stock.views import Page\nurlpatterns = [path('page', Page.as_view())]\n";
    assert_eq!(
        whole(&[
            ("site/settings.py", settings),
            ("site/urls.py", urls),
            ("stock/models.py", MODELS),
            ("stock/views.py", views),
            ("stock/sign.py", sign),
        ]),
        ["GET /page reads shop, tag; writes "]
    );
}

#[test]
fn an_action_has_its_own_start() {
    let urls = "from django.urls import path\nfrom stock.views import Page\nurlpatterns = [path('page', Page.as_view({'get': 'list'}))]\n";
    let facts = facts_in(&[
        ("requirements.txt", "django\n"),
        ("site/settings.py", SETTINGS),
        ("site/urls.py", urls),
        ("stock/__init__.py", ""),
        ("stock/models.py", MODELS),
        (
            "stock/views.py",
            "from rest_framework import viewsets\nfrom .models import Tag\nclass Page(viewsets.ModelViewSet):\n    queryset = Tag.objects.all()\n",
        ),
    ]);
    assert_eq!(
        starts(&facts),
        ["GET /page in site/urls.py to stock/views.py:Page on list"]
    );
}

/// A field of the body with many rows: `save()` writes the table between.
#[test]
fn the_rows_that_a_request_joins() {
    for (field, expected) in [
        (
            "tags = serializers.PrimaryKeyRelatedField(many=True)",
            "item, item_tags",
        ),
        (
            "tags = serializers.PrimaryKeyRelatedField(many=True, read_only=True)",
            "item",
        ),
        (
            "words = serializers.PrimaryKeyRelatedField(many=True, source='tags')",
            "item, item_tags",
        ),
    ] {
        let code = format!(
            "class Own(serializers.ModelSerializer):\n    {field}\n    class Meta:\n        model = Item\n        fields = ['id', 'tags', 'words']\nclass Page(viewsets.ModelViewSet):\n    queryset = Item.objects.all()\n    serializer_class = Own\n"
        );
        let found = set(&code);
        let post = found.iter().find(|own| own.starts_with("POST"));
        let writes = post.and_then(|own| own.split_once("writes "));
        assert_eq!(writes.map(|own| own.1), Some(expected), "{field}");
    }
}
