<?php

namespace Acme\Loyalty;

class PointsController
{
    public function show(int $customer): array
    {
        return ['points' => 0];
    }
}
