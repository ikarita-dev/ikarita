use super::draw;
use crate::child::PhpFiles;
use crate::routes::{Drawn, Target};
use crate::run;

mod forms;

fn app(files: &[(&str, &str)]) -> Drawn {
    app_of("^5.0", files)
}

fn app_of(version: &str, files: &[(&str, &str)]) -> Drawn {
    let composer = r#"{ "type": "project", "require": { "cakephp/cakephp": "VERSION" }, "autoload": { "psr-4": { "App\\": "src/", "Shop\\": "plugins/Shop/src/" } } }"#;
    let composer = &composer.replace("VERSION", version);
    let mut all = vec![
        ("composer.json", composer.as_str()),
        ("webroot/index.php", "<?php\n"),
        (
            "src/Application.php",
            "<?php\nnamespace App;\nclass Application {}\n",
        ),
    ];
    all.extend(
        files
            .iter()
            .filter(|(path, _)| *path != "src/Application.php"),
    );
    let mut repo: Vec<String> = all.iter().map(|(path, _)| (*path).to_owned()).collect();
    repo.sort();
    let mut memory = PhpFiles::in_memory(&all);
    let found = run::run(&repo, &mut memory).expect("a run");
    let kept: Vec<&str> = found.kept.iter().map(String::as_str).collect();
    draw(&repo, &found, 0, &kept, &mut memory).expect("the routes")
}

fn lines(drawn: &Drawn) -> Vec<String> {
    drawn
        .routes
        .iter()
        .map(|route| {
            let target = match &route.target {
                Target::Class(class, method) => {
                    format!("{class}::{}", method.as_deref().unwrap_or(""))
                }
                Target::App | Target::Component(_) | Target::Unknown => "?".to_owned(),
            };
            format!("{} {} {target}", route.method, route.path)
        })
        .collect()
}

fn routes(code: &str) -> Drawn {
    app(&[(
        "config/routes.php",
        &format!(
            "<?php\nuse Cake\\Routing\\Route\\DashedRoute;\nreturn function (RouteBuilder $routes): void {{\n{code}\n}};\n"
        ),
    )])
}

#[test]
fn the_calls_of_the_route_builder() {
    let drawn = routes(
        "$routes->scope('/', function (RouteBuilder $builder): void {
    $builder->connect('/', ['controller' => 'Pages', 'action' => 'display', 'home']);
    $builder->connect('/pages/*', 'Pages::display');
    $builder->get('/a/{id}', ['controller' => 'A']);
    $builder->redirect('/old', '/new');
});
$routes->prefix('Admin', function ($routes) {
    $routes->connect('/x/', ['controller' => 'X', 'action' => 'y'])->setMethods(['GET', 'POST']);
    $routes->prefix('MyArea', ['path' => '/area'], function ($routes) { $routes->post('/z', 'Z::z'); });
    $routes->connect('/out', ['prefix' => false, 'controller' => 'Out', '_method' => 'PUT']);
});
$routes->plugin('Shop', function ($routes) { $routes->connect('/cart', ['controller' => 'Cart', 'action' => 'show']); });
$routes->connect('/s', 'Shop.Admin/Cart::view');
$routes->connect($path . '/t', ['controller' => 'T']);
$routes->scope('/api', ['prefix' => 'Api/V1'], function ($routes) {
    $routes->resources('OrderItems', ['only' => ['index', 'update']], function ($routes) {
        $routes->resources('Notes', ['map' => ['pin' => ['method' => 'POST', 'action' => 'pinNote']], 'only' => 'pin']);
    });
});",
    );
    assert_eq!(
        lines(&drawn),
        [
            "ANY / App\\Controller\\PagesController::display",
            "ANY /pages/* App\\Controller\\PagesController::display",
            "GET /a/{id} App\\Controller\\AController::index",
            "GET /admin/x App\\Controller\\Admin\\XController::y",
            "POST /admin/x App\\Controller\\Admin\\XController::y",
            "POST /admin/area/z App\\Controller\\Admin\\MyArea\\ZController::z",
            "PUT /admin/out App\\Controller\\OutController::index",
            "ANY /shop/cart Shop\\Controller\\CartController::show",
            "ANY /s Shop\\Controller\\Admin\\CartController::view",
            "ANY /…/t App\\Controller\\TController::index",
            "GET /api/order-items App\\Controller\\Api\\V1\\OrderItemsController::index",
            "PUT /api/order-items/{id} App\\Controller\\Api\\V1\\OrderItemsController::edit",
            "PATCH /api/order-items/{id} App\\Controller\\Api\\V1\\OrderItemsController::edit",
            "POST /api/order-items/{order_item_id}/notes/pin App\\Controller\\Api\\V1\\NotesController::pinNote",
        ]
    );
    assert_eq!(drawn.entries.len(), 1);
}

#[test]
fn the_fallbacks_give_each_action_of_each_controller() {
    let class = |space: &str, name: &str, body: &str| {
        format!("<?php\nnamespace {space};\nclass {name} extends AppController {{ {body} }}\n")
    };
    let items = class(
        "App\\Controller",
        "OrderItemsController",
        "public function initialize(): void {} public function index() {} public function viewAll() {} protected function no() {} public function _no() {}",
    );
    let admin = class(
        "App\\Controller\\Admin",
        "LogsController",
        "public function show() {}",
    );
    let cart = class(
        "Shop\\Controller",
        "CartController",
        "public function index() {}",
    );
    let base = "<?php\nnamespace App\\Controller;\nclass AppController extends Controller { public function shared() {} }\n";
    let drawn = app(&[
        ("src/Controller/AppController.php", base),
        ("src/Controller/OrderItemsController.php", &items),
        ("src/Controller/Admin/LogsController.php", &admin),
        ("plugins/Shop/src/Controller/CartController.php", &cart),
        (
            "plugins/Shop/src/ShopPlugin.php",
            "<?php\nnamespace Shop;\nclass ShopPlugin extends BasePlugin { public function routes(RouteBuilder $routes): void { $routes->plugin('Shop', ['path' => '/buy'], function ($builder) { $builder->fallbacks(); }); } }\n",
        ),
        (
            "config/routes.php",
            "<?php\nuse Cake\\Routing\\Route\\DashedRoute;\nreturn function ($routes) {\n$routes->setRouteClass(DashedRoute::class);\n$routes->scope('/', fn ($b) => $b->fallbacks());\n$routes->prefix('admin', function ($b) { $b->fallbacks('InflectedRoute'); });\n};\n",
        ),
    ]);
    assert_eq!(
        lines(&drawn),
        [
            "ANY /order-items App\\Controller\\OrderItemsController::index",
            "ANY /order-items/view-all/* App\\Controller\\OrderItemsController::viewAll",
            "ANY /admin/logs/show/* App\\Controller\\Admin\\LogsController::show",
            "ANY /buy/Cart Shop\\Controller\\CartController::index",
        ]
    );
}
