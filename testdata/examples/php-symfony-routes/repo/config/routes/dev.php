<?php

use App\Info\OpeningHours;
use Symfony\Component\Routing\Loader\Configurator\RoutingConfigurator;

return static function (RoutingConfigurator $routes): void {
    $routes->add('check', '/check')
        ->controller([OpeningHours::class, 'check'])
        ->methods(['POST']);
};
