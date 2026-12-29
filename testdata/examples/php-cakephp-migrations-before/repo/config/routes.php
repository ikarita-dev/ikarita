<?php

use Cake\Routing\RouteBuilder;

return function (RouteBuilder $routes): void {
    $routes->scope('/', function (RouteBuilder $builder): void {
        $builder->connect('/', ['controller' => 'Songs', 'action' => 'index']);
        $builder->connect('/concerts/{id}', ['controller' => 'Concerts', 'action' => 'view']);
        $builder->connect('/concerts/{id}/cancel', ['controller' => 'Concerts', 'action' => 'cancel']);
    });
};
