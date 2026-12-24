<?php
declare(strict_types=1);

use Cake\Routing\Route\DashedRoute;
use Cake\Routing\RouteBuilder;

/** @var \Cake\Routing\RouteBuilder $routes */
$routes->setRouteClass(DashedRoute::class);

$routes->scope('/', function (RouteBuilder $builder) {
    $builder->connect('/', ['controller' => 'pages', 'action' => 'display', 'home']);
    $builder->connect('/pages/*', ['controller' => 'Pages', 'action' => 'display']);

    $builder->connect('/admins/:controller/:action/*', ['prefix' => 'admins', 'controller' => ':controller', 'action' => ':action']);
    $builder->connect('/admins/:controller', ['prefix' => 'admins', 'controller' => ':controller', 'action' => 'index']);
    $builder->connect('/:controller/:action/*', ['prefix' => 'Market', 'controller' => ':controller', 'action' => ':action']);

    $builder->fallbacks();
});

// No `/` at the start: CakePHP never gets here.
$routes->scope('admins', ['prefix' => 'Admins'], function (RouteBuilder $builder) {
    $builder->connect('/stalls/open', ['controller' => 'Stalls', 'action' => 'open']);
});

require __DIR__ . '/routes/partners.php';
