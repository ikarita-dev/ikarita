use super::{app_of, lines};
use crate::entries::{DYNAMIC, NAME_NOT_REACHED, NO_ROUTE, NOT_HELD, NOT_ON_MAP};
use crate::routes::Drawn;

/// The class of a controller with these actions.
fn class(name: &str, actions: &[&str]) -> (String, String) {
    let full = format!("App\\Controller\\{name}Controller");
    let (space, short) = full.rsplit_once('\\').expect("a namespace");
    let body: String = actions
        .iter()
        .map(|action| format!("    public function {action}() {{}}\n"))
        .collect();
    (
        format!("src/Controller/{}Controller.php", name.replace('\\', "/")),
        format!("<?php\nnamespace {space};\nclass {short} extends AppController {{\n{body}}}\n"),
    )
}

/// The routes of an app with these controllers and this `config/routes.php`.
fn routed(version: &str, controllers: &[(&str, &[&str])], code: &str) -> Drawn {
    let classes: Vec<_> = controllers
        .iter()
        .map(|(name, actions)| class(name, actions))
        .collect();
    let code = format!("<?php\n$routes->scope('/', function ($builder) {{\n{code}\n}});\n");
    let mut files = vec![("config/routes.php", code.as_str())];
    files.extend(classes.iter().map(|(path, code)| (&**path, &**code)));
    app_of(version, &files)
}

/// The places of the entries with this text.
fn said(drawn: &Drawn, text: &str) -> Vec<String> {
    let entries = drawn.entries.iter().filter(|entry| entry.text == text);
    entries
        .filter_map(|entry| Some(entry.place.as_ref()?.path.clone()))
        .collect()
}

const COLONS: &str = "
$builder->connect('/admins/:controller/:action/*', ['prefix' => 'admins', 'controller' => ':controller', 'action' => ':action']);
$builder->connect('/admins/:controller', ['prefix' => 'admins', 'controller' => ':controller', 'action' => 'index']);
$builder->connect('/:controller/:action/*', ['prefix' => 'Market', 'controller' => ':controller', 'action' => ':action']);
$builder->fallbacks();";

#[test]
fn a_key_of_the_path_wins_over_its_option() {
    let controllers: &[(&str, &[&str])] = &[
        ("Admins\\Stalls", &["index", "open"]),
        ("Market\\Fruits", &["index", "ripe"]),
        ("Hidden", &["view"]),
        ("Plain", &["index", "view"]),
    ];
    let drawn = routed("^4.1", controllers, COLONS);
    assert_eq!(
        lines(&drawn),
        [
            "ANY /admins/Stalls/open/* App\\Controller\\Admins\\StallsController::open",
            "ANY /admins/Stalls App\\Controller\\Admins\\StallsController::index",
            // No route gives `/Fruits` to this controller.
            "ANY /Fruits/index/* App\\Controller\\Market\\FruitsController::index",
            "ANY /Fruits/ripe/* App\\Controller\\Market\\FruitsController::ripe",
            // `/Plain/view` goes to the prefix `Market`: it is connected first.
            "ANY /Plain App\\Controller\\PlainController::index",
        ]
    );
    assert_eq!(
        said(&drawn, NO_ROUTE),
        ["src/Controller/HiddenController.php"]
    );
}

#[test]
fn an_option_with_braces_is_the_key_too() {
    let code = "$builder->connect('/{controller}/{action}/*', ['controller' => '{controller}', 'action' => '{action}']);";
    for version in ["3.10.*", "^4.5", "^5.1", "*"] {
        let drawn = routed(version, &[("Beds", &["water"])], code);
        let want = "ANY /Beds/water/* App\\Controller\\BedsController::water";
        assert_eq!(lines(&drawn), [want], "{version}");
    }
}

#[test]
fn a_word_with_a_colon_is_no_key_in_cakephp_5_or_next_to_braces() {
    let beds: &[(&str, &[&str])] = &[("Beds", &["water"])];
    let code = "$builder->connect('/:controller/:action', []);";
    assert_eq!(lines(&routed("^4.0", beds, code)).len(), 1);
    assert_eq!(
        lines(&routed("^5.0", beds, code)),
        ["ANY /:controller/:action ?"]
    );
    let code =
        "$builder->connect('/{lang}/:controller', ['controller' => 'Beds', 'action' => 'water']);";
    let want = "ANY /{lang}/:controller App\\Controller\\BedsController::water";
    assert_eq!(lines(&routed("^4.0", beds, code)), [want]);
    let code = "$builder->connect('/:controllers', ['controller' => 'Beds', 'action' => 'water']);";
    let want = "ANY /:controllers App\\Controller\\BedsController::water";
    assert_eq!(lines(&routed("^4.0", beds, code)), [want]);
}

#[test]
fn a_scope_with_no_slash_is_never_reached_at_the_root() {
    let code = "$builder->scope('beds', function ($b) { $b->connect('/', 'Beds::water'); });
$builder->scope('/api', function ($b) { $b->scope('beds', function ($b) { $b->connect('/x', 'Beds::water'); }); $b->connect('y', 'Beds::water'); });";
    let drawn = routed("^4.1", &[("Beds", &["water"])], code);
    assert_eq!(
        lines(&drawn),
        [
            "ANY /apibeds/x App\\Controller\\BedsController::water",
            "ANY /apiy App\\Controller\\BedsController::water",
        ]
    );
}

#[test]
fn a_route_that_an_earlier_one_always_answers_is_left_out() {
    let controllers: &[(&str, &[&str])] = &[("Beds", &["index", "water"]), ("Pages", &["display"])];
    // The longer fixed start wins, also when it is connected later.
    let code = "$builder->fallbacks(); $builder->connect('/Pages/*', 'Pages::display');";
    let drawn = routed("^5.0", controllers, code);
    assert_eq!(
        lines(&drawn),
        [
            "ANY /Beds App\\Controller\\BedsController::index",
            "ANY /Beds/water/* App\\Controller\\BedsController::water",
            "ANY /Pages/* App\\Controller\\PagesController::display",
        ]
    );
    // A condition, a pattern, a host or a method does not win always.
    for first in [
        "if ($closed) { $builder->connect('/*', 'Pages::display'); }",
        "$builder->connect('/{a}/{b}/*', 'Pages::display', ['a' => 'x|y']);",
        "$builder->connect('/{a}/{b}/*', 'Pages::display')->setPatterns(['a' => 'x']);",
        "$builder->connect('/*', 'Pages::display')->setHost('api.*');",
        "$builder->get('/*', 'Pages::display');",
        "$builder->connect($start . '/*', 'Pages::display');",
        "$builder->connect('/{a}/{b}', 'Pages::display');",
    ] {
        let drawn = routed(
            "^5.0",
            controllers,
            &format!("{first}\n$builder->fallbacks();"),
        );
        let water = "ANY /Beds/water/* App\\Controller\\BedsController::water";
        assert!(lines(&drawn).iter().any(|line| line == water), "{first}");
    }
}

#[test]
fn the_options_of_a_route_name_its_class_and_its_controllers() {
    let controllers: &[(&str, &[&str])] = &[
        ("OrderItems", &["viewAll", "pack"]),
        ("Pages", &["display"]),
    ];
    let code = "$builder->connect('/{controller}/{action}', [], ['routeClass' => DashedRoute::class, 'controller' => 'order-items', 'action' => '[a-z-]+']);
$builder->connect('/x/{action}', ['controller' => 'Pages'])->setPatterns(['action' => 'display|gone']);
$builder->connect('/y', ['controller' => 'order-items', 'action' => 'view-all'], ['routeClass' => 'DashedRoute']);
$builder->connect('/z', ['controller' => 'order_items', 'action' => 'pack'], ['routeClass' => 'InflectedRoute']);";
    assert_eq!(
        lines(&routed("^4.4", controllers, code)),
        [
            "ANY /order-items/view-all App\\Controller\\OrderItemsController::viewAll",
            "ANY /order-items/pack App\\Controller\\OrderItemsController::pack",
            "ANY /x/display App\\Controller\\PagesController::display",
            "ANY /y App\\Controller\\OrderItemsController::viewAll",
            "ANY /z App\\Controller\\OrderItemsController::pack",
        ]
    );
}

#[test]
fn the_prefix_and_the_plugin_can_be_keys() {
    let (path, stalls) = class("MyArea\\Stalls", &["open"]);
    let cart = "<?php\nnamespace Shop\\Controller;\nclass CartController extends AppController { public function show() {} }\n";
    let code = "<?php\nRouter::connect('/:prefix/:controller/:action', []);\nRouter::connect('/of/:plugin/:controller/:action');\n";
    let files = [
        (path.as_str(), stalls.as_str()),
        ("plugins/Shop/src/Controller/CartController.php", cart),
        ("config/routes.php", code),
    ];
    assert_eq!(
        lines(&app_of("^3.8", &files)),
        [
            "ANY /my_area/Stalls/open App\\Controller\\MyArea\\StallsController::open",
            "ANY /of/Shop/Cart/show Shop\\Controller\\CartController::show",
        ]
    );
}

#[test]
fn a_target_that_the_code_does_not_name_is_said() {
    let code = "$builder->connect('/x/{action}', Urls::of(null)); $builder->connect('/{action}'); $builder->connect('/y/{action}', ['controller' => 'Gone']);";
    let drawn = routed("^5.0", &[("Beds", &["water"])], code);
    assert_eq!(
        lines(&drawn),
        ["ANY /x/{action} ?", "ANY /{action} ?", "ANY /y/{action} ?"]
    );
    assert_eq!(
        said(&drawn, NO_ROUTE),
        ["src/Controller/BedsController.php"]
    );
    assert!(said(&drawn, NOT_ON_MAP).is_empty(), "the caller adds it");
}

#[test]
fn a_controller_with_no_route_is_said_only_in_an_app_with_routes() {
    let base = "<?php\nnamespace App\\Controller;\nclass BedsController extends BaseController { public function water() {} }\nclass BaseController extends AppController { public function initialize(): void {} }\n";
    let (path, error) = class("Error", &[]);
    let files = [
        ("src/Controller/BedsController.php", base),
        (path.as_str(), error.as_str()),
    ];
    assert!(app_of("^5.0", &files).entries.is_empty());
    let mut files = files.to_vec();
    files.push((
        "config/routes.php",
        "<?php\n$routes->connect('/', 'Pages::home');\n",
    ));
    let drawn = app_of("^5.0", &files);
    assert_eq!(
        said(&drawn, NO_ROUTE),
        ["src/Controller/BedsController.php"]
    );
}

#[test]
fn the_routes_of_an_included_file_count() {
    let code = "<?php\nrequire __DIR__ . '/routes/api.php';\n$routes->scope('/admin', function ($routes) { include CONFIG . 'routes/admin.php'; });\nrequire $more;\nrequire __DIR__ . '/gone.php';\n";
    let files = [
        ("config/routes.php", code),
        (
            "config/routes/api.php",
            "<?php\n$routes->connect('/a', 'Beds::water');\nrequire __DIR__ . '/api.php';\n",
        ),
        (
            "config/routes/admin.php",
            "<?php\n$routes->connect('/b', 'Beds::water');\n",
        ),
    ];
    let drawn = app_of("^4.0", &files);
    assert_eq!(
        lines(&drawn),
        [
            "ANY /a App\\Controller\\BedsController::water",
            "ANY /admin/b App\\Controller\\BedsController::water",
        ]
    );
    assert_eq!(said(&drawn, DYNAMIC), ["config/routes.php"]);
    assert_eq!(said(&drawn, NOT_HELD), ["config/routes.php"]);
}

/// The lines of the entries with this text.
fn said_at(drawn: &Drawn, text: &str) -> Vec<Option<u32>> {
    let entries = drawn.entries.iter().filter(|entry| entry.text == text);
    let mut lines: Vec<_> = entries
        .filter_map(|entry| Some(entry.place.as_ref()?.line))
        .collect();
    lines.sort_unstable();
    lines
}

#[test]
fn a_dashed_route_reaches_no_action_with_an_underscore_in_its_name() {
    let beds: &[(&str, &[&str])] = &[("Beds", &["index", "add_plant", "waterAll", "OpenGate"])];
    let with = |class: &str| format!("$builder->setRouteClass('{class}'); $builder->fallbacks();");
    let to = "App\\Controller\\BedsController";
    let water = format!("ANY /beds/water-all/* {to}::waterAll");
    let index = format!("ANY /beds {to}::index");
    for (version, last) in [("^3.8", 1), ("^4.1", 2), ("^5.1", 2)] {
        let drawn = routed(version, beds, &with("DashedRoute"));
        let mut want = vec![index.clone(), water.clone()];
        // A name differs only by its capital letters: CakePHP 3 calls it.
        if version == "^3.8" {
            want.push(format!("ANY /beds/open-gate/* {to}::OpenGate"));
        }
        assert_eq!(lines(&drawn), want, "{version}");
        let lines = [Some(5), Some(7)];
        assert_eq!(
            said_at(&drawn, NAME_NOT_REACHED),
            lines[..last],
            "{version}"
        );
        // The other classes give the action as the address writes it.
        for class in ["InflectedRoute", "Route"] {
            let drawn = routed(version, beds, &with(class));
            assert!(
                lines_have(&drawn, "/add_plant/* ") && lines_have(&drawn, "/OpenGate/* "),
                "{version} {class}"
            );
            assert!(said(&drawn, NAME_NOT_REACHED).is_empty());
        }
    }
}

fn lines_have(drawn: &Drawn, part: &str) -> bool {
    lines(drawn).iter().any(|line| line.contains(part))
}

#[test]
fn a_named_action_with_an_underscore_needs_a_class_that_keeps_it() {
    let beds: &[(&str, &[&str])] = &[("Beds", &["add_plant"])];
    let named = "$builder->connect('/new', ['controller' => 'Beds', 'action' => 'add_plant']";
    // `DashedRoute` changes the action of the options too.
    let dashed = format!("{named}, ['routeClass' => 'DashedRoute']);");
    let drawn = routed("^4.1", beds, &dashed);
    assert!(lines(&drawn).is_empty());
    assert_eq!(said_at(&drawn, NAME_NOT_REACHED), [Some(4)]);
    // Another route reaches the action: no entry.
    let both = format!("{dashed}\n{named}, ['routeClass' => 'InflectedRoute']);");
    let drawn = routed("^4.1", beds, &both);
    let want = "ANY /new App\\Controller\\BedsController::add_plant";
    assert_eq!(lines(&drawn), [want]);
    assert!(said(&drawn, NAME_NOT_REACHED).is_empty());
}
