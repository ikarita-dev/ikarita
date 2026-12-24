<?php

use Cake\Routing\RouteBuilder;

return function (RouteBuilder $routes): void {
    $routes->scope('/', function (RouteBuilder $builder): void {
        $builder->connect('/', ['controller' => 'Books', 'action' => 'index']);
        $builder->connect('/books', ['controller' => 'Books', 'action' => 'index']);
        $builder->connect('/books/{id}', ['controller' => 'Books', 'action' => 'view']);
        $builder->connect('/books/{id}/lend', ['controller' => 'Books', 'action' => 'lend']);
        $builder->connect('/books/{id}/label', ['controller' => 'Books', 'action' => 'label']);
        $builder->connect('/members', ['controller' => 'Members', 'action' => 'index']);
        $builder->connect('/members/{id}', ['controller' => 'Members', 'action' => 'view']);
        $builder->connect('/notes', ['controller' => 'Notes', 'action' => 'index']);
    });
    $routes->prefix('Admin', function (RouteBuilder $builder): void {
        $builder->connect('/reports', ['controller' => 'Reports', 'action' => 'index']);
    });
};
