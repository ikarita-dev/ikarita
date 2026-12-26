use super::draw;
use crate::apps::{App, Source};
use crate::child::PhpFiles;
use crate::routes::{Drawn, Target};

pub(crate) fn lines(drawn: &Drawn) -> Vec<String> {
    drawn
        .routes
        .iter()
        .map(|route| {
            let target = match &route.target {
                Target::Class(class, Some(method)) => format!("{class}@{method}"),
                Target::Class(class, None) => class.clone(),
                Target::App | Target::Component(_) => "-".to_owned(),
                Target::Unknown => "?".to_owned(),
            };
            format!("{} {} {target}", route.method, route.path)
        })
        .collect()
}

fn app(files: &[(&str, &str)]) -> Drawn {
    let mut repo: Vec<String> = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    repo.sort();
    let kept: Vec<&str> = files
        .iter()
        .map(|(path, _)| *path)
        .filter(|path| path.starts_with("app/"))
        .collect();
    let app = App {
        folder: ".".to_owned(),
        source: Source::Laravel,
        manifest: Some("composer.json".to_owned()),
        web: None,
        index: None,
    };
    draw(&repo, &app, &kept, false, &mut PhpFiles::in_memory(files)).expect("the routes")
}

const USE: &str = "<?php\nuse Illuminate\\Support\\Facades\\Route;\n";

fn web(code: &str) -> Drawn {
    app(&[("routes/web.php", &format!("{USE}{code}"))])
}

#[test]
fn the_verbs_and_their_targets() {
    let drawn = web("Route::get('/', fn () => view('home'));
Route::get('orders/{order:number}', [Orders::class, 'show'])->name('a');
Route::post('orders', Orders::class);
Route::match(['get', 'post'], 'x', 'Old\\X@y');
Route::any('all', ['uses' => 'Old\\X@z', 'as' => 'all']);
Route::view('/about', 'about');
Route::inertia('/team', 'Team/Index');
Route::redirect('/a', '/b');
Route::fallback([Orders::class, 'none']);
Route::get('later')->uses('Old\\X@w');
Route::get($path . '/x', [Orders::class, 'show']);
Route::get('q', $target);
Route::prefix('v1')->get('one', [Orders::class, 'one']);
Route::get('two', [Orders::class, 'two'])->prefix('v2');
");
    assert_eq!(
        lines(&drawn),
        [
            "GET / -",
            "GET /orders/{order} Orders@show",
            "POST /orders Orders",
            "GET /x Old\\X@y",
            "POST /x Old\\X@y",
            "ANY /all Old\\X@z",
            "GET /about -",
            "GET /team -",
            "GET /* Orders@none",
            "GET /later Old\\X@w",
            "GET /…/x Orders@show",
            "GET /q ?",
            "GET /v1/one Orders@one",
            "GET /v2/two Orders@two",
        ]
    );
    let views: Vec<String> = drawn.views.iter().map(|v| format!("{:?}", v.0)).collect();
    assert_eq!(
        views,
        [
            "Blade(\"home\")",
            "Blade(\"about\")",
            "Inertia(\"Team/Index\")"
        ]
    );
    assert_eq!(drawn.entries.len(), 1);
}

#[test]
fn the_groups_give_their_prefix_namespace_and_controller() {
    let drawn = web(
        "Route::prefix('admin')->middleware('auth')->group(function () {
    Route::controller(Orders::class)->prefix('orders')->group(function () {
        Route::get('/', 'index');
        Route::get('/{order}', 'show');
    });
    Route::group(['prefix' => 'old', 'namespace' => 'App\\Http'], function ($router) {
        $router->get('x', 'XController@x');
        Route::group(['namespace' => 'Deep'], fn () => Route::get('y', 'Y'));
    });
    Route::prefix('front')->get('z', [Orders::class, 'z']);
});
foreach (['a', 'b'] as $name) {
    Route::get(\"loop/$name\", [Orders::class, 'loop']);
}
Route::prefix(config('x.path'))->group(function () { Route::get('dash', [Orders::class, 'dash']); });
",
    );
    assert_eq!(
        lines(&drawn),
        [
            "GET /admin/orders Orders@index",
            "GET /admin/orders/{order} Orders@show",
            "GET /admin/old/x App\\Http\\XController@x",
            "GET /admin/old/y App\\Http\\Deep\\Y",
            "GET /front/admin/z Orders@z",
            "GET /loop/… Orders@loop",
            "GET /…/dash Orders@dash",
        ]
    );
}

#[test]
fn the_resources() {
    let drawn = web(
        "Route::resource('orders', O::class)->only(['index', 'show', 'update']);
Route::apiResource('orders.line-items', L::class)->shallow()->except('destroy');
Route::resource('admin/users', U::class, ['only' => ['edit'], 'parameters' => ['users' => 'person']]);
Route::resources(['photos' => P::class], ['only' => 'index']);
Route::singleton('profile', S::class)->destroyable();
Route::apiSingleton('photos.thumbnail', T::class)->creatable();
Route::prefix('nothing')->resource('tags', G::class)->only('index');
",
    );
    assert_eq!(
        lines(&drawn),
        [
            "GET /orders O@index",
            "GET /orders/{order} O@show",
            "PUT /orders/{order} O@update",
            "PATCH /orders/{order} O@update",
            "GET /orders/{order}/line-items L@index",
            "POST /orders/{order}/line-items L@store",
            "GET /line-items/{line_item} L@show",
            "PUT /line-items/{line_item} L@update",
            "PATCH /line-items/{line_item} L@update",
            "GET /admin/users/{person}/edit U@edit",
            "GET /photos P@index",
            "GET /profile S@show",
            "GET /profile/edit S@edit",
            "PUT /profile S@update",
            "PATCH /profile S@update",
            "DELETE /profile S@destroy",
            "POST /photos/{photo}/thumbnail T@store",
            "GET /photos/{photo}/thumbnail T@show",
            "PUT /photos/{photo}/thumbnail T@update",
            "PATCH /photos/{photo}/thumbnail T@update",
            "DELETE /photos/{photo}/thumbnail T@destroy",
            "GET /tags G@index",
        ]
    );
}

#[test]
fn the_files_that_bootstrap_and_the_providers_load() {
    let route = |path: &str| format!("{USE}Route::get('{path}', C::class);\n");
    let web = format!("{}require __DIR__.'/auth.php';\n", route("web"));
    let (api, hook) = (route("api"), route("hook"));
    let (auth, old) = (route("auth"), route("old"));
    let console = "<?php\nArtisan::command('shop:close {id}', function () {});\n";
    let files = |bootstrap: &str| {
        app(&[
            ("bootstrap/app.php", bootstrap),
            ("routes/web.php", &web),
            ("routes/api.php", &api),
            ("routes/hook.php", &hook),
            ("routes/auth.php", &auth),
            ("routes/old.php", &old),
            ("routes/console.php", console),
        ])
    };
    let drawn = files(
        "<?php\nuse Illuminate\\Support\\Facades\\Route;\nreturn Application::configure(basePath: dirname(__DIR__))\n->withRouting(web: __DIR__.'/../routes/web.php', api: [__DIR__.'/../routes/api.php'], commands: __DIR__.'/../routes/console.php', health: '/up', apiPrefix: 'api/v1', then: function () {\n    Route::prefix('in')->group(base_path('routes/hook.php'));\n})->create();\n",
    );
    assert_eq!(
        lines(&drawn),
        [
            "GET /web C",
            "GET /auth C",
            "GET /in/hook C",
            "GET /api/v1/api C",
            "GET /up -"
        ]
    );
    let old_file: Vec<&str> = drawn
        .entries
        .iter()
        .map(|entry| entry.place.as_ref().map_or("", |place| place.path.as_str()))
        .collect();
    assert_eq!(old_file, ["routes/old.php"]);
    assert_eq!(drawn.commands[0].0, "shop:close {id}");
    // With no call that says it, the two files of Laravel 10.
    let drawn = files("<?php\n$app = new Application(dirname(__DIR__));\nreturn $app;\n");
    assert_eq!(
        lines(&drawn),
        ["GET /web C", "GET /auth C", "GET /api/api C"]
    );
}

#[test]
fn a_route_service_provider_and_a_path_that_is_not_fixed() {
    let provider = "<?php\nnamespace App\\Providers;\nuse Illuminate\\Support\\Facades\\Route;\nclass RouteServiceProvider extends P {\n    protected $namespace = 'App\\Http';\n    public function boot() { $this->routes(function () { $this->mapApi(); }); }\n    protected function mapApi() {\n        Route::prefix('api')->namespace($this->namespace)->group(base_path('routes/api.php'));\n        Route::group(['prefix' => 'x'], function ($router) { require base_path('routes/x.php'); });\n        foreach (glob(base_path('routes/mods/*.php')) as $file) { Route::middleware('web')->group($file); }\n    }\n}\n";
    let drawn = app(&[
        ("app/Providers/RouteServiceProvider.php", provider),
        ("routes/api.php", &format!("{USE}Route::get('a', 'A@a');")),
        ("routes/x.php", &format!("{USE}Route::get('b', 'B@b');")),
        (
            "routes/mods/m.php",
            &format!("{USE}Route::get('m', 'M@m');"),
        ),
    ]);
    assert_eq!(
        lines(&drawn),
        ["GET /api/a App\\Http\\A@a", "GET /x/b B@b", "GET /…/m M@m"]
    );
}

#[test]
fn the_routes_of_a_package_are_an_entry() {
    let drawn =
        web("Auth::routes();\nMcp::web('mcp', S::class);\nRateLimiter::for('api', fn () => 1);\n");
    assert!(drawn.routes.is_empty());
    let entries: Vec<(&str, Option<u32>)> = drawn
        .entries
        .iter()
        .map(|entry| {
            (
                entry.text.as_str(),
                entry.place.as_ref().and_then(|p| p.line),
            )
        })
        .collect();
    let text = "routes that a package adds";
    assert_eq!(entries, [(text, Some(3)), (text, Some(4))]);
}
