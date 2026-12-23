<?php

use Cake\Database\Driver\Mysql;

return [
    'Datasources' => [
        'default' => [
            'driver' => Mysql::class,
            'url' => env('DATABASE_URL', null),
        ],
    ],
];
