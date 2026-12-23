<?php
declare(strict_types=1);

use Cake\Routing\Route\DashedRoute;
use Cake\Routing\RouteBuilder;

return function (RouteBuilder $routes): void {
    $routes->setRouteClass(DashedRoute::class);

    $routes->scope('/', function (RouteBuilder $builder): void {
        $builder->connect('/', ['controller' => 'Pages', 'action' => 'display', 'home']);
        $builder->connect('/pages/*', 'Pages::display');
        $builder->redirect('/beds', '/garden-beds');
        $builder->fallbacks();
    });

    $routes->prefix('Admin', function (RouteBuilder $builder): void {
        $builder->connect('/', ['controller' => 'Dashboard', 'action' => 'index'])
            ->setMethods(['GET']);
        $builder->prefix('Logs', ['path' => '/log'], function (RouteBuilder $builder): void {
            $builder->get('/{id}', ['controller' => 'Entries', 'action' => 'view']);
        });
    });

    $routes->scope('/api', ['prefix' => 'Api'], function (RouteBuilder $builder): void {
        $builder->resources('Harvests', [
            'only' => ['index', 'create', 'update'],
            'map' => ['total' => ['action' => 'total', 'method' => 'GET', 'path' => 'total']],
        ]);
        $builder->connect($this->version . '/beds', ['controller' => 'Harvests', 'action' => 'index']);
        $builder->connect('/lost', ['controller' => 'Lost', 'action' => 'index']);
    });
};
