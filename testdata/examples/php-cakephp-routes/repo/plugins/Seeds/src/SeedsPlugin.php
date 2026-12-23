<?php
declare(strict_types=1);

namespace Seeds;

use Cake\Core\BasePlugin;
use Cake\Routing\RouteBuilder;

class SeedsPlugin extends BasePlugin
{
    public function routes(RouteBuilder $routes): void
    {
        $routes->plugin('Seeds', ['path' => '/seeds'], function (RouteBuilder $builder): void {
            $builder->fallbacks('DashedRoute');
        });
    }
}
