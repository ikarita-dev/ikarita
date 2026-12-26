//! Routes in several places: the main file of the App stays its way in.

use super::*;

const PLUGIN: &str = "<?php\nnamespace Blog;\nclass BlogPlugin {\n public function routes(RouteBuilder $routes): void {\n  $routes->plugin('Blog', ['path' => '/blog'], function (RouteBuilder $builder): void {\n   $builder->connect('/a', ['controller' => 'Posts', 'action' => 'a']);\n   $builder->connect('/b', ['controller' => 'Posts', 'action' => 'b']);\n   $builder->connect('/c', ['controller' => 'Posts', 'action' => 'c']);\n  });\n }\n}\n";
const POSTS: &str = "<?php\nnamespace Blog\\Controller;\nclass PostsController {\n public function a() {}\n public function b() {}\n public function c() {}\n}\n";
const PETS: &str =
    "<?php\nnamespace App\\Controller;\nclass PetsController {\n public function index() {}\n}\n";

fn cake(main: &str) -> Facts {
    let composer = r#"{ "name": "shop/shop", "require": { "cakephp/cakephp": "^5.0" }, "autoload": { "psr-4": { "App\\": "src/", "Blog\\": "plugins/Blog/src/" } } }"#;
    facts_of(&[
        ("bin/cake.php", ""),
        ("composer.json", composer),
        ("config/routes.php", main),
        ("src/Controller/PetsController.php", PETS),
        ("plugins/Blog/src/BlogPlugin.php", PLUGIN),
        ("plugins/Blog/src/Controller/PostsController.php", POSTS),
    ])
}

fn way_in(facts: &Facts) -> Vec<String> {
    let all = stations(facts).into_iter();
    all.filter(|own| own.contains("WayIn")).collect()
}

/// A plugin class is a part of the map, so it can have more routes than the
/// file of the App: a request still starts at `config/routes.php`.
#[test]
fn a_plugin_with_more_routes_is_not_the_way_in_of_the_app() {
    let main = "<?php\n$routes->connect('/pets', ['controller' => 'Pets', 'action' => 'index']);\n";
    let facts = cake(main);
    assert_eq!(way_in(&facts), ["route-file:config/routes.php WayIn"]);
    assert!(stations(&facts).contains(&"php-folder:src/Controller Answer".to_owned()));
    let from = |path: &str| {
        let mut starts = facts.starts.iter();
        starts.any(|start| start.way_in == path)
    };
    assert!(from("config/routes.php") && from("plugins/Blog/src/BlogPlugin.php"));
}

#[test]
fn an_app_with_no_route_of_its_own_starts_at_the_place_with_the_most() {
    let facts = cake("<?php\n$routes->setRouteClass(DashedRoute::class);\n");
    assert_eq!(way_in(&facts).len(), 1);
    assert!(way_in(&facts)[0].starts_with("php-file:plugins/Blog/src/BlogPlugin.php"));
}
