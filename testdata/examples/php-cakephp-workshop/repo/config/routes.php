<?php

use Cake\Routing\RouteBuilder;

return function (RouteBuilder $routes): void {
    $routes->scope('/', function (RouteBuilder $builder): void {
        $builder->connect('/', ['controller' => 'Desk', 'action' => 'index']);
        $builder->connect('/bikes', ['controller' => 'Bikes', 'action' => 'search']);
        $builder->connect('/bikes/{id}', ['controller' => 'Bikes', 'action' => 'view']);
        $builder->connect('/export/{table}', ['controller' => 'Desk', 'action' => 'export']);
        $builder->connect('/help', ['controller' => 'Desk', 'action' => 'help']);
        $builder->connect('/repairs', ['controller' => 'Repairs', 'action' => 'index']);
        $builder->connect('/repairs/add', ['controller' => 'Repairs', 'action' => 'add']);
        $builder->connect('/repairs/{id}', ['controller' => 'Repairs', 'action' => 'view']);
        $builder->connect('/repairs/{id}/close', ['controller' => 'Repairs', 'action' => 'close']);
        $builder->connect('/repairs/{id}/delete', ['controller' => 'Repairs', 'action' => 'delete']);
        $builder->connect('/reports/compare/{table}', ['controller' => 'Reports', 'action' => 'compare']);
        $builder->connect('/reports/month', ['controller' => 'Reports', 'action' => 'month']);
        $builder->connect('/reports/parts', ['controller' => 'Reports', 'action' => 'parts']);
    });
};
