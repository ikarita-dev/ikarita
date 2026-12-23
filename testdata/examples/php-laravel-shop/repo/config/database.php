<?php

return [
    'default' => env('DB_CONNECTION', 'mysql'),
    'connections' => [
        'sqlite' => ['driver' => 'sqlite'],
        'mysql' => ['driver' => 'mysql', 'host' => env('DB_HOST', '127.0.0.1')],
        'mariadb' => ['driver' => 'mariadb'],
        'pgsql' => ['driver' => 'pgsql'],
        'sqlsrv' => ['driver' => 'sqlsrv'],
    ],
];
