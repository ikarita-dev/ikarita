use super::tests::items;

const SETTINGS: (&str, &str) = ("site/settings/base.py", "ROOT_URLCONF = 'site.urls'\n");

#[test]
fn each_form_of_a_list_of_django() {
    let found = items(&[
        SETTINGS,
        ("site/settings/__init__.py", ""),
        ("site/__init__.py", ""),
        (
            "site/urls.py",
            "from django.contrib import admin\nfrom django.urls import include, path, re_path\nfrom shop import urls as shop_urls\nimport about\nprefix = ''\nif X:\n    prefix = 'x/'\nmore = [path('more/', about.info)]\nurlpatterns = [\n    path('admin/', admin.site.urls),\n    path('shop/', include(shop_urls)),\n    path('api/', include(('shop.api', 'shop'), namespace='v1')),\n    path('a/', include([path('b/', about.info), *more])),\n    path(prefix + 'accounts/', include('allauth.urls')),\n    path('', include('health.urls')),\n    path('gone/', gone.view),\n    path('ping', lambda r: r),\n    path(X.P, about.info),\n] + more\nif D:\n    urlpatterns += [path('debug/', about.info)]\nurlpatterns += static('/media/')\n",
        ),
        ("about.py", "def info(request): pass\n"),
        (
            "shop/urls.py",
            "from django.conf.urls.i18n import i18n_patterns\nfrom . import views as v\nurlpatterns = i18n_patterns(path('all/', v.all_orders), re_path(r'^(?P<id>\\d+)/$', v.Show.as_view()))\n",
        ),
        (
            "shop/api.py",
            "from .views import *\nurlpatterns = format_suffix_patterns([path('', add), path('set', Items.as_view({'get': 'list', 'put': 'no'}))])\n",
        ),
        (
            "shop/views.py",
            "class Base(View):\n    def get(self): pass\nclass Show(Base):\n    def post(self): pass\nclass Items(ViewSet):\n    def list(self): pass\n@login_required\n@require_http_methods(['POST', 'HEAD'])\ndef add(r): pass\nall_orders = cache_page(60)(login_required(ListOrders.as_view()))\nclass ListOrders(ListView):\n    pass\n",
        ),
    ]);
    assert_eq!(
        found,
        [
            "ANY /a/b/ about.py:1",
            "ANY /a/more/ about.py:1",
            "ANY /debug/ about.py:1",
            "ANY /more/ about.py:1",
            "ANY /… about.py:1",
            "GET /api/set shop/views.py:6",
            "GET /shop/<language>/<id>/ shop/views.py:2",
            "GET /shop/<language>/all/ shop/views.py:11",
            "POST /api/ shop/views.py:9",
            "POST /shop/<language>/<id>/ shop/views.py:4",
            "PUT /api/set shop/views.py:5",
            "ANY /accounts/* site/urls.py:14",
            "ANY /admin/* site/urls.py:10",
            "ANY /ping site/urls.py:17",
            "? routes that a package adds site/urls.py:15",
            "? routes whose controller is not on the map site/urls.py:16",
            "? routes whose path is not a fixed text site/urls.py:18",
        ]
    );
}

#[test]
fn a_list_that_nothing_includes_and_a_circle() {
    let found = items(&[
        (
            "a/urls.py",
            "from . import views\nurlpatterns = [path('a/', views.a), path('b/', include('a.b.urls'))]\n",
        ),
        ("a/views.py", "def a(r): pass\n"),
        (
            "a/b/urls.py",
            "from a import views\nurlpatterns = [path('c/', views.a), path('d/', include('a.b.urls')), path('e/', views.R.as_view())]\nviews2 = RedirectView.as_view()\n",
        ),
    ]);
    assert_eq!(
        found,
        [
            "ANY /…/a/ a/views.py:1",
            "ANY /…/b/c/ a/views.py:1",
            "? routes whose controller is not on the map a/b/urls.py:2",
            "? routes whose path is not a fixed text a/urls.py:0",
        ]
    );
}

#[test]
fn the_routers_of_the_rest_framework() {
    let found = items(&[
        SETTINGS,
        ("site/settings/__init__.py", ""),
        ("site/__init__.py", ""),
        (
            "site/urls.py",
            "from rest_framework.routers import DefaultRouter, SimpleRouter\nfrom shop import views\nclass Own(DefaultRouter): pass\nrouter = Own()\nrouter.register(r'orders', views.Orders)\nrouter.register('', views.Root, basename='root')\nother = SimpleRouter()\nother.register('tags', views.Tags)\nother.register('gone', gone.X)\nrouter.registry.extend(other.registry)\nflat = SimpleRouter(trailing_slash=False)\nflat.register('notes', views.Notes)\nurlpatterns = [path('api/', include(router.urls)), path('', include((flat.urls, 'n')))]\nlost = SimpleRouter()\nlost.register('tags', views.Tags)\n",
        ),
        (
            "shop/views.py",
            "from rest_framework import mixins, viewsets\nfrom .base import Base\nclass Orders(viewsets.ModelViewSet):\n    http_method_names = ['get', 'post']\n    lookup_field = 'code'\n    def list(self): pass\n    @action(detail=True, methods=['post'], url_path='shut')\n    def close(self): pass\n    @action(detail=False)\n    def late(self): pass\n    @close.mapping.get\n    def closed(self): pass\nclass Root(viewsets.ViewSet):\n    def list(self): pass\nclass Tags(Base): pass\nclass Notes(viewsets.ReadOnlyModelViewSet):\n    lookup_url_kwarg = 'note'\n",
        ),
        (
            "shop/base.py",
            "class Base(mixins.UpdateModelMixin, GenericViewSet):\n    @action(detail=True)\n    def more(self): pass\n",
        ),
    ]);
    assert_eq!(
        found,
        [
            "GET /api/ shop/views.py:14",
            "GET /api/orders/ shop/views.py:6",
            "GET /api/orders/late/ shop/views.py:10",
            "GET /api/orders/{code}/ shop/views.py:3",
            "GET /api/orders/{code}/shut/ shop/views.py:12",
            "GET /api/tags/{pk}/more/ shop/views.py:15",
            "GET /notes shop/views.py:16",
            "GET /notes/{note} shop/views.py:16",
            "GET /…/tags/{pk}/more/ shop/views.py:15",
            "PATCH /api/tags/{pk}/ shop/views.py:15",
            "PATCH /…/tags/{pk}/ shop/views.py:15",
            "POST /api/orders/ shop/views.py:3",
            "POST /api/orders/{code}/shut/ shop/views.py:8",
            "PUT /api/tags/{pk}/ shop/views.py:15",
            "PUT /…/tags/{pk}/ shop/views.py:15",
            "? routes whose controller is not on the map site/urls.py:9",
            "? routes whose path is not a fixed text site/urls.py:14",
        ]
    );
}

#[test]
fn a_start_from_a_setting_ends_with_a_slash() {
    let found = items(&[
        SETTINGS,
        ("site/settings/__init__.py", ""),
        ("site/__init__.py", ""),
        (
            "site/urls.py",
            "from django.urls import include, path, re_path\nfrom django.conf import settings\nimport about\ninner = [path('in/', about.info), re_path(r'^logo(?:/(?P<name>.+))?/?$', about.info)]\nurlpatterns = [path(settings.BASE_PATH, include(inner)), path(settings.BASE_PATH + 'out', about.info), re_path('.*', about.info)]\n",
        ),
        ("about.py", "def info(request): pass\n"),
    ]);
    assert_eq!(
        found,
        [
            "ANY /* about.py:1",
            "ANY /…/in/ about.py:1",
            "ANY /…/logo… about.py:1",
            "ANY /…out about.py:1",
            "? routes whose path is not a fixed text site/urls.py:4",
            "? routes whose path is not a fixed text site/urls.py:5",
        ]
    );
}
