<?php
declare(strict_types=1);

$routes->connect('/partners/prices', ['controller' => 'Prices', 'action' => 'today'])->setMethods(['GET']);
